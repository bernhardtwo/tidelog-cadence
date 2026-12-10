use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cadence_host::{HttpRequest, HttpResponse, Method, ScopedHttp, SecretStore};
use serde_json::{Value, json};

use crate::api::{
    Command, Device, Outcome, PlayerState, PlaylistPage, Profile, classify, missing_scopes,
    parse_devices, parse_player_state, parse_playlist_page, parse_profile, parse_scopes,
};
use crate::auth::{Login, REDIRECT_URI, TokenReply, Tokens, encode};
use crate::error::SpotifyError;

const TOKENS_KEY: &str = "tokens";
const REFRESH_LEAD_SECONDS: i64 = 60;
const PLAYLIST_PAGE: u32 = 20;
const PLAYLIST_PREFIX: &str = "spotify:playlist:";
const COMPUTER: &str = "Computer";
const RATE_LIMIT_RETRIES: u32 = 2;
const LONGEST_RATE_LIMIT_WAIT: u32 = 30;

pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;
pub type Sleep = Arc<dyn Fn(Duration) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

#[must_use]
pub fn system_sleep() -> Sleep {
    Arc::new(|duration| {
        Box::pin(async move {
            let _ =
                tauri::async_runtime::spawn_blocking(move || std::thread::sleep(duration)).await;
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    pub accounts: String,
    pub api: String,
}

impl Endpoints {
    #[must_use]
    pub fn spotify() -> Self {
        Self {
            accounts: "https://accounts.spotify.com".to_owned(),
            api: "https://api.spotify.com/v1".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default)]
enum Cached {
    #[default]
    Unknown,
    Known(Option<Tokens>),
}

pub struct Spotify {
    http: ScopedHttp,
    secrets: SecretStore,
    endpoints: Endpoints,
    clock: Clock,
    sleep: Sleep,
    cache: Mutex<Cached>,
}

#[must_use]
pub fn is_playlist_uri(uri: &str) -> bool {
    uri.strip_prefix(PLAYLIST_PREFIX).is_some_and(|id| {
        !id.is_empty()
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
}

fn api_error(outcome: Outcome, message: String, retry_after_seconds: u32) -> SpotifyError {
    SpotifyError::Api {
        outcome,
        message,
        retry_after_seconds,
    }
}

fn this_computer(devices: &[Device]) -> Option<&Device> {
    devices.iter().find(|device| device.kind == COMPUTER)
}

impl Spotify {
    #[must_use]
    pub fn new(http: ScopedHttp, secrets: SecretStore, endpoints: Endpoints, clock: Clock) -> Self {
        Self {
            http,
            secrets,
            endpoints,
            clock,
            sleep: system_sleep(),
            cache: Mutex::new(Cached::Unknown),
        }
    }

    #[must_use]
    pub fn with_sleep(mut self, sleep: Sleep) -> Self {
        self.sleep = sleep;
        self
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, Cached> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn tokens(&self) -> Result<Option<Tokens>, SpotifyError> {
        if let Cached::Known(tokens) = &*self.cache() {
            return Ok(tokens.clone());
        }
        let tokens = self
            .secrets
            .get(TOKENS_KEY)?
            .map(|text| serde_json::from_str::<Tokens>(&text))
            .transpose()
            .map_err(|error| SpotifyError::Parse(format!("stored tokens: {error}")))?;
        *self.cache() = Cached::Known(tokens.clone());
        Ok(tokens)
    }

    fn save(&self, tokens: &Tokens) -> Result<(), SpotifyError> {
        let text = serde_json::to_string(tokens)
            .map_err(|error| SpotifyError::Parse(format!("tokens: {error}")))?;
        self.secrets.set(TOKENS_KEY, &text)?;
        *self.cache() = Cached::Known(Some(tokens.clone()));
        Ok(())
    }

    pub fn connected(&self) -> Result<bool, SpotifyError> {
        Ok(self.tokens()?.is_some())
    }

    pub fn needs_reconsent(&self) -> Result<bool, SpotifyError> {
        Ok(self
            .tokens()?
            .is_some_and(|tokens| !missing_scopes(&parse_scopes(&tokens.scope)).is_empty()))
    }

    #[must_use]
    pub fn authorize_url(&self, login: &Login) -> String {
        login.authorize_url(&self.endpoints.accounts)
    }

    pub fn disconnect(&self) -> Result<(), SpotifyError> {
        self.secrets.delete(TOKENS_KEY)?;
        *self.cache() = Cached::Known(None);
        Ok(())
    }

    async fn token_request(&self, fields: &[(&str, &str)]) -> Result<TokenReply, SpotifyError> {
        let response = self
            .http
            .send(HttpRequest::post(&format!("{}/api/token", self.endpoints.accounts)).form(fields))
            .await?;
        TokenReply::parse(response.status, &response.text())
    }

    pub async fn finish_login(
        &self,
        login: &Login,
        params: &BTreeMap<String, String>,
    ) -> Result<(), SpotifyError> {
        let code = login.code(params)?;
        let reply = self
            .token_request(&[
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("redirect_uri", REDIRECT_URI),
                ("client_id", &login.client_id),
                ("code_verifier", &login.verifier),
            ])
            .await?;
        self.save(&reply.into_tokens(&login.client_id, None, (self.clock)()))
    }

    async fn refresh(&self, tokens: &Tokens) -> Result<Tokens, SpotifyError> {
        let reply = self
            .token_request(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &tokens.refresh_token),
                ("client_id", &tokens.client_id),
            ])
            .await?;
        let fresh = reply.into_tokens(&tokens.client_id, Some(tokens), (self.clock)());
        self.save(&fresh)?;
        Ok(fresh)
    }

    async fn access_token(&self) -> Result<Tokens, SpotifyError> {
        let tokens = self.tokens()?.ok_or(SpotifyError::NotConnected)?;
        if tokens.expires_at - (self.clock)() > REFRESH_LEAD_SECONDS {
            Ok(tokens)
        } else {
            self.refresh(&tokens).await
        }
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        token: &str,
    ) -> Result<HttpResponse, SpotifyError> {
        let mut request =
            HttpRequest::new(method, &format!("{}{path}", self.endpoints.api)).bearer(token);
        if let Some(body) = body {
            request = request.json(body)?;
        }
        Ok(self.http.send(request).await?)
    }

    async fn call(
        &self,
        command: Command,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<String, SpotifyError> {
        let mut retries = 0;
        loop {
            let tokens = self.access_token().await?;
            let mut response = self.send(method, path, body, &tokens.access_token).await?;
            if response.status == 401 {
                let fresh = self.refresh(&tokens).await?;
                response = self.send(method, path, body, &fresh.access_token).await?;
            }
            let text = response.text();
            let result = classify(
                command,
                response.status,
                &text,
                response.header("retry-after"),
            );
            if result.outcome.is_success() {
                return Ok(text);
            }
            let wait = result.retry_after_seconds;
            if result.outcome == Outcome::RateLimited
                && retries < RATE_LIMIT_RETRIES
                && wait <= LONGEST_RATE_LIMIT_WAIT
            {
                retries += 1;
                (self.sleep)(Duration::from_secs(u64::from(wait))).await;
                continue;
            }
            return Err(api_error(result.outcome, result.message, wait));
        }
    }

    pub async fn profile(&self) -> Result<Profile, SpotifyError> {
        parse_profile(&self.call(Command::Read, Method::Get, "/me", None).await?)
    }

    pub async fn player(&self) -> Result<PlayerState, SpotifyError> {
        parse_player_state(
            &self
                .call(Command::Read, Method::Get, "/me/player", None)
                .await?,
        )
    }

    pub async fn devices(&self) -> Result<Vec<Device>, SpotifyError> {
        parse_devices(
            &self
                .call(Command::Read, Method::Get, "/me/player/devices", None)
                .await?,
        )
    }

    async fn computer_id(&self) -> Result<String, SpotifyError> {
        this_computer(&self.devices().await?)
            .map(|device| device.id.clone())
            .ok_or_else(|| {
                api_error(
                    Outcome::NoActiveDevice,
                    "Spotify is not open on this computer".to_owned(),
                    0,
                )
            })
    }

    pub async fn play(&self) -> Result<(), SpotifyError> {
        match self
            .call(Command::Play, Method::Put, "/me/player/play", None)
            .await
        {
            Err(SpotifyError::Api {
                outcome: Outcome::NoActiveDevice,
                ..
            }) => {
                let device = self.computer_id().await?;
                self.call(
                    Command::Play,
                    Method::Put,
                    &format!("/me/player/play?device_id={}", encode(&device)),
                    None,
                )
                .await
                .map(drop)
            }
            other => other.map(drop),
        }
    }

    pub async fn pause(&self) -> Result<(), SpotifyError> {
        self.call(Command::Pause, Method::Put, "/me/player/pause", None)
            .await
            .map(drop)
    }

    pub async fn next(&self) -> Result<(), SpotifyError> {
        self.call(Command::Next, Method::Post, "/me/player/next", None)
            .await
            .map(drop)
    }

    pub async fn previous(&self) -> Result<(), SpotifyError> {
        self.call(Command::Previous, Method::Post, "/me/player/previous", None)
            .await
            .map(drop)
    }

    pub async fn play_here(&self) -> Result<(), SpotifyError> {
        let device = self.computer_id().await?;
        let body = json!({ "device_ids": [device], "play": true });
        self.call(Command::Transfer, Method::Put, "/me/player", Some(&body))
            .await
            .map(drop)
    }

    pub async fn play_playlist(&self, uri: &str) -> Result<(), SpotifyError> {
        if !is_playlist_uri(uri) {
            return Err(SpotifyError::InvalidPlaylist(uri.to_owned()));
        }
        let device = match self.player().await?.device {
            Some(device) => device.id,
            None => self.computer_id().await?,
        };
        let body = json!({ "context_uri": uri });
        self.call(
            Command::Play,
            Method::Put,
            &format!("/me/player/play?device_id={}", encode(&device)),
            Some(&body),
        )
        .await
        .map(drop)
    }

    pub async fn playlists(&self, offset: u32) -> Result<PlaylistPage, SpotifyError> {
        parse_playlist_page(
            &self
                .call(
                    Command::Read,
                    Method::Get,
                    &format!("/me/playlists?offset={offset}&limit={PLAYLIST_PAGE}"),
                    None,
                )
                .await?,
        )
    }
}
