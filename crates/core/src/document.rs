use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

const VERSION_KEY: &str = "version";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocumentError {
    #[error("not valid JSON: {message}")]
    Syntax { message: String },
    #[error("expected a JSON object")]
    NotAnObject,
    #[error("missing \"version\"")]
    MissingVersion,
    #[error("unsupported version {found}, expected {expected}")]
    UnsupportedVersion { found: i64, expected: u32 },
    #[error("{path}: {message}")]
    Schema { path: String, message: String },
    #[error("{path}: {message}")]
    Invalid { path: String, message: String },
    #[error("could not write the document: {message}")]
    Serialize { message: String },
}

impl DocumentError {
    pub(crate) fn invalid(path: &str, message: impl Into<String>) -> Self {
        Self::Invalid {
            path: path.to_owned(),
            message: message.into(),
        }
    }
}

#[derive(Serialize)]
struct Versioned<'a, T> {
    version: u32,
    #[serde(flatten)]
    body: &'a T,
}

pub(crate) fn parse<T: DeserializeOwned>(text: &str, expected: u32) -> Result<T, DocumentError> {
    let value: Value = serde_json::from_str(text).map_err(|error| DocumentError::Syntax {
        message: error.to_string(),
    })?;
    let Value::Object(mut object) = value else {
        return Err(DocumentError::NotAnObject);
    };
    check_version(&mut object, expected)?;
    serde_path_to_error::deserialize(Value::Object(object)).map_err(|error| DocumentError::Schema {
        path: error.path().to_string(),
        message: error.into_inner().to_string(),
    })
}

fn check_version(object: &mut Map<String, Value>, expected: u32) -> Result<(), DocumentError> {
    let version = object
        .remove(VERSION_KEY)
        .ok_or(DocumentError::MissingVersion)?;
    let found = version.as_i64().ok_or_else(|| DocumentError::Schema {
        path: VERSION_KEY.to_owned(),
        message: format!("expected an integer, got {version}"),
    })?;
    if found == i64::from(expected) {
        Ok(())
    } else {
        Err(DocumentError::UnsupportedVersion { found, expected })
    }
}

pub(crate) fn serialize<T: Serialize>(body: &T, version: u32) -> Result<String, DocumentError> {
    let mut text = serde_json::to_string_pretty(&Versioned { version, body }).map_err(|error| {
        DocumentError::Serialize {
            message: error.to_string(),
        }
    })?;
    text.push('\n');
    Ok(text)
}

pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

pub(crate) fn is_true<T: Copy + Into<bool>>(value: &T) -> bool {
    (*value).into()
}
