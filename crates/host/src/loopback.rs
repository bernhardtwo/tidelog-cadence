use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub const LOOPBACK_TIMEOUT: Duration = Duration::from_mins(5);
const MAX_HEAD: usize = 8192;
const MIN_PORT: u16 = 1024;
const PAGE: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Tidelog Cadence</title></head><body><p>Tidelog Cadence got the answer. You can close this tab.</p></body></html>";

#[derive(Debug, thiserror::Error)]
pub enum LoopbackError {
    #[error("port {0} cannot receive a redirect, use {MIN_PORT} or above")]
    Port(u16),
    #[error("the callback path {0:?} must start with / and carry no query")]
    Path(String),
    #[error("port {port} is in use by another program")]
    Busy { port: u16, source: std::io::Error },
    #[error("no answer came back from the browser in time")]
    Timeout,
    #[error("loopback io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug)]
pub struct OAuthRedirect {
    listener: TcpListener,
    path: String,
    timeout: Duration,
}

impl OAuthRedirect {
    pub(crate) async fn bind(port: u16, path: &str) -> Result<Self, LoopbackError> {
        if port < MIN_PORT {
            return Err(LoopbackError::Port(port));
        }
        if !path.starts_with('/') || path.contains('?') || path.contains('#') {
            return Err(LoopbackError::Path(path.to_owned()));
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|source| LoopbackError::Busy { port, source })?;
        Ok(Self {
            listener,
            path: path.to_owned(),
            timeout: LOOPBACK_TIMEOUT,
        })
    }

    #[must_use]
    pub fn within(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub async fn wait(self) -> Result<BTreeMap<String, String>, LoopbackError> {
        tokio::time::timeout(self.timeout, self.serve())
            .await
            .map_err(|_| LoopbackError::Timeout)?
    }

    async fn serve(&self) -> Result<BTreeMap<String, String>, LoopbackError> {
        loop {
            let (mut stream, _) = self.listener.accept().await?;
            let params = read_target(&mut stream)
                .await
                .and_then(|target| query_for(&target, &self.path));
            match params {
                Some(params) => {
                    let _ = respond(&mut stream, "200 OK", PAGE).await;
                    return Ok(params);
                }
                None => {
                    let _ = respond(&mut stream, "404 Not Found", "Not found").await;
                }
            }
        }
    }
}

async fn read_target(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut buffer = [0_u8; 1024];
    while !head.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut buffer).await.ok()?;
        if read == 0 || head.len() + read > MAX_HEAD {
            return None;
        }
        head.extend_from_slice(&buffer[..read]);
    }
    let text = String::from_utf8(head).ok()?;
    let mut parts = text.lines().next()?.split(' ');
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(target)) => Some(target.to_owned()),
        _ => None,
    }
}

fn query_for(target: &str, path: &str) -> Option<BTreeMap<String, String>> {
    let (found, query) = target.split_once('?').unwrap_or((target, ""));
    (found == path).then(|| {
        url::form_urlencoded::parse(query.as_bytes())
            .into_owned()
            .collect()
    })
}

async fn respond(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body.as_bytes()).await?;
    stream.shutdown().await
}
