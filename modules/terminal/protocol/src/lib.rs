use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("invalid terminal message: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid base64 data: {0}")]
    Base64(#[from] base64::DecodeError),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Encoding {
    #[default]
    Utf8,
    Base64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Open {
        cols: u16,
        rows: u16,
    },
    Input {
        data: String,
        #[serde(default)]
        encoding: Encoding,
    },
    Resize {
        cols: u16,
        rows: u16,
    },
    Close,
}

impl Request {
    pub fn input_bytes(&self) -> Result<Vec<u8>, ProtocolError> {
        match self {
            Self::Input {
                data,
                encoding: Encoding::Utf8,
            } => Ok(data.as_bytes().to_vec()),
            Self::Input {
                data,
                encoding: Encoding::Base64,
            } => Ok(STANDARD.decode(data)?),
            _ => Ok(Vec::new()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Event {
    Output { data: String },
    Exit { code: Option<i32> },
    Error { message: String },
}

impl Event {
    #[must_use]
    pub fn output(bytes: &[u8]) -> Self {
        Self::Output {
            data: STANDARD.encode(bytes),
        }
    }

    pub fn output_bytes(&self) -> Result<Vec<u8>, ProtocolError> {
        match self {
            Self::Output { data } => Ok(STANDARD.decode(data)?),
            _ => Ok(Vec::new()),
        }
    }
}

pub fn encode<T: Serialize>(message: &T) -> Result<String, ProtocolError> {
    let mut line = serde_json::to_string(message)?;
    line.push('\n');
    Ok(line)
}

pub fn decode_request(line: &str) -> Result<Request, ProtocolError> {
    Ok(serde_json::from_str(line)?)
}

pub fn decode_event(line: &str) -> Result<Event, ProtocolError> {
    Ok(serde_json::from_str(line)?)
}
