use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::api::SCOPES;
use crate::error::SpotifyError;
use crate::pkce::{base64_url, code_challenge, code_verifier, random_bytes};

pub const REDIRECT_PORT: u16 = 43821;
pub const REDIRECT_PATH: &str = "/callback";
pub const REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Login {
    pub client_id: String,
    pub verifier: String,
    pub state: String,
}

pub(crate) fn encode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

impl Login {
    pub fn new(
        client_id: &str,
        verifier_bytes: &[u8; 32],
        state_bytes: &[u8; 32],
    ) -> Result<Self, SpotifyError> {
        let client_id = client_id.trim();
        if client_id.is_empty() {
            return Err(SpotifyError::NotConfigured);
        }
        Ok(Self {
            client_id: client_id.to_owned(),
            verifier: code_verifier(verifier_bytes),
            state: base64_url(state_bytes),
        })
    }

    pub fn random(client_id: &str) -> Result<Self, SpotifyError> {
        Self::new(client_id, &random_bytes()?, &random_bytes()?)
    }

    #[must_use]
    pub fn authorize_url(&self, accounts: &str) -> String {
        let challenge = code_challenge(&self.verifier);
        let scope = SCOPES.join(" ");
        let fields = [
            ("client_id", self.client_id.as_str()),
            ("response_type", "code"),
            ("redirect_uri", REDIRECT_URI),
            ("code_challenge_method", "S256"),
            ("code_challenge", challenge.as_str()),
            ("state", self.state.as_str()),
            ("scope", scope.as_str()),
        ];
        let query = fields
            .iter()
            .map(|(key, value)| format!("{key}={}", encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        format!("{accounts}/authorize?{query}")
    }

    pub fn code(&self, params: &BTreeMap<String, String>) -> Result<String, SpotifyError> {
        if params.get("state") != Some(&self.state) {
            return Err(SpotifyError::StateMismatch);
        }
        if let Some(error) = params.get("error") {
            return Err(SpotifyError::Denied(error.clone()));
        }
        params
            .get("code")
            .filter(|code| !code.is_empty())
            .cloned()
            .ok_or(SpotifyError::MissingCode)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub client_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub scope: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TokenReply {
    access_token: String,
    expires_in: i64,
    refresh_token: Option<String>,
    scope: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenFailure {
    error: String,
    error_description: Option<String>,
}

impl TokenReply {
    pub(crate) fn parse(status: u16, body: &str) -> Result<Self, SpotifyError> {
        if (200..300).contains(&status) {
            return serde_json::from_str(body)
                .map_err(|error| SpotifyError::Parse(format!("token: {error}")));
        }
        let reason = serde_json::from_str::<TokenFailure>(body).map_or_else(
            |_| format!("status {status}"),
            |failure| failure.error_description.unwrap_or(failure.error),
        );
        Err(SpotifyError::TokenRefused(reason))
    }

    pub(crate) fn into_tokens(
        self,
        client_id: &str,
        previous: Option<&Tokens>,
        now: i64,
    ) -> Tokens {
        Tokens {
            client_id: client_id.to_owned(),
            access_token: self.access_token,
            refresh_token: self
                .refresh_token
                .or_else(|| previous.map(|tokens| tokens.refresh_token.clone()))
                .unwrap_or_default(),
            expires_at: now.saturating_add(self.expires_in),
            scope: self
                .scope
                .or_else(|| previous.map(|tokens| tokens.scope.clone()))
                .unwrap_or_default(),
        }
    }
}
