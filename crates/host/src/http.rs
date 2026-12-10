use std::sync::Arc;

use reqwest::redirect::Policy;
use serde::de::DeserializeOwned;
use url::Url;

const MAX_REDIRECTS: usize = 5;

#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("invalid url {0}")]
    InvalidUrl(String),
    #[error("module {module} may not reach {host}")]
    HostNotAllowed { module: String, host: String },
    #[error("module {module} may only use https, got {scheme}")]
    SchemeNotAllowed { module: String, scheme: String },
    #[error("module {module} was redirected to a host it may not reach")]
    RedirectBlocked { module: String },
    #[error("invalid json in the response: {0}")]
    Json(#[from] serde_json::Error),
    #[error("request failed: {0}")]
    Transport(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Body {
    Empty,
    Form(Vec<(String, String)>),
    Json(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    method: Method,
    url: String,
    headers: Vec<(String, String)>,
    body: Body,
}

impl HttpRequest {
    #[must_use]
    pub fn new(method: Method, url: &str) -> Self {
        Self {
            method,
            url: url.to_owned(),
            headers: Vec::new(),
            body: Body::Empty,
        }
    }

    #[must_use]
    pub fn get(url: &str) -> Self {
        Self::new(Method::Get, url)
    }

    #[must_use]
    pub fn post(url: &str) -> Self {
        Self::new(Method::Post, url)
    }

    #[must_use]
    pub fn put(url: &str) -> Self {
        Self::new(Method::Put, url)
    }

    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    #[must_use]
    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", &format!("Bearer {token}"))
    }

    #[must_use]
    pub fn form(mut self, fields: &[(&str, &str)]) -> Self {
        self.body = Body::Form(
            fields
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect(),
        );
        self
    }

    pub fn json<T: serde::Serialize>(mut self, value: &T) -> Result<Self, HttpError> {
        self.body = Body::Json(serde_json::to_string(value)?);
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    #[must_use]
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, HttpError> {
        Ok(serde_json::from_slice(&self.body)?)
    }

    #[must_use]
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

#[derive(Debug, Clone)]
struct Rules {
    module: String,
    hosts: Arc<[String]>,
    require_https: bool,
}

impl Rules {
    fn check(&self, url: &Url) -> Result<(), HttpError> {
        if self.require_https && url.scheme() != "https" {
            return Err(HttpError::SchemeNotAllowed {
                module: self.module.clone(),
                scheme: url.scheme().to_owned(),
            });
        }
        let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
        if self.hosts.contains(&host) {
            Ok(())
        } else {
            Err(HttpError::HostNotAllowed {
                module: self.module.clone(),
                host,
            })
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScopedHttp {
    rules: Rules,
    client: reqwest::Client,
}

impl ScopedHttp {
    pub fn new(module: &str, hosts: &[String]) -> Result<Self, HttpError> {
        Self::build(module, hosts, true)
    }

    #[cfg(feature = "test-support")]
    pub fn allowing_plain_http(module: &str, hosts: &[String]) -> Result<Self, HttpError> {
        Self::build(module, hosts, false)
    }

    fn build(module: &str, hosts: &[String], require_https: bool) -> Result<Self, HttpError> {
        let rules = Rules {
            module: module.to_owned(),
            hosts: hosts.iter().map(|host| host.to_ascii_lowercase()).collect(),
            require_https,
        };
        let policy_rules = rules.clone();
        let policy = Policy::custom(move |attempt| {
            if attempt.previous().len() >= MAX_REDIRECTS
                || policy_rules.check(attempt.url()).is_err()
            {
                attempt.stop()
            } else {
                attempt.follow()
            }
        });
        let client = reqwest::Client::builder()
            .redirect(policy)
            .no_proxy()
            .build()?;
        Ok(Self { rules, client })
    }

    pub fn check(&self, raw: &str) -> Result<Url, HttpError> {
        let url = Url::parse(raw).map_err(|_| HttpError::InvalidUrl(raw.to_owned()))?;
        self.rules.check(&url)?;
        Ok(url)
    }

    pub async fn send(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let url = self.check(&request.url)?;
        let method = match request.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut builder = self.client.request(method, url);
        for (name, value) in &request.headers {
            builder = builder.header(name, value);
        }
        builder = match request.body {
            Body::Empty => builder,
            Body::Form(fields) => builder.form(&fields),
            Body::Json(text) => builder
                .header("Content-Type", "application/json")
                .body(text),
        };
        let response = builder.send().await?;
        if response.status().is_redirection() {
            return Err(HttpError::RedirectBlocked {
                module: self.rules.module.clone(),
            });
        }
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| {
                value
                    .to_str()
                    .ok()
                    .map(|value| (name.as_str().to_owned(), value.to_owned()))
            })
            .collect();
        let body = response.bytes().await?.to_vec();
        Ok(HttpResponse {
            status,
            headers,
            body,
        })
    }

    pub async fn get_text(&self, raw: &str) -> Result<(u16, String), HttpError> {
        let response = self.send(HttpRequest::get(raw)).await?;
        Ok((response.status, response.text()))
    }
}
