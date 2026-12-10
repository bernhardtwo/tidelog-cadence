use cadence_host::{HostError, HttpError, LoopbackError, SecretError, StoreError};
use serde::Serialize;
use serde::ser::SerializeStruct;

use crate::api::Outcome;

#[derive(Debug, thiserror::Error)]
pub enum SpotifyError {
    #[error("paste the Client ID of your Spotify app first")]
    NotConfigured,
    #[error("Spotify is not connected")]
    NotConnected,
    #[error("the answer from Spotify did not match this login")]
    StateMismatch,
    #[error("Spotify did not allow the login: {0}")]
    Denied(String),
    #[error("Spotify sent no authorization code")]
    MissingCode,
    #[error("Spotify refused the token request: {0}")]
    TokenRefused(String),
    #[error("Spotify answered {outcome:?}: {message}")]
    Api {
        outcome: Outcome,
        message: String,
        retry_after_seconds: u32,
    },
    #[error("{0} is not a Spotify playlist")]
    InvalidPlaylist(String),
    #[error("an activity needs a name")]
    InvalidActivity,
    #[error("unexpected answer from Spotify: {0}")]
    Parse(String),
    #[error("the playlist choices were saved by a newer version ({0})")]
    Version(u32),
    #[error("no randomness available: {0}")]
    Random(String),
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Loopback(#[from] LoopbackError),
}

impl SpotifyError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::NotConnected => "not_connected",
            Self::StateMismatch => "state_mismatch",
            Self::Denied(_) => "denied",
            Self::MissingCode | Self::TokenRefused(_) => "token_refused",
            Self::Api { outcome, .. } => outcome.code(),
            Self::InvalidPlaylist(_) => "invalid_playlist",
            Self::InvalidActivity => "invalid_activity",
            Self::Http(_) => "unreachable",
            Self::Loopback(LoopbackError::Busy { .. }) => "port_busy",
            Self::Loopback(LoopbackError::Timeout) => "login_timeout",
            Self::Secret(_) => "keychain",
            Self::Parse(_)
            | Self::Version(_)
            | Self::Random(_)
            | Self::Store(_)
            | Self::Host(_)
            | Self::Loopback(_) => "internal",
        }
    }
}

impl Serialize for SpotifyError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut error = serializer.serialize_struct("SpotifyError", 2)?;
        error.serialize_field("code", self.code())?;
        error.serialize_field("message", &self.to_string())?;
        error.end()
    }
}
