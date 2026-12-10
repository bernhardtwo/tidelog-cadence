use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest as _, Sha256};

use crate::error::SpotifyError;

const MIN_VERIFIER: usize = 43;
const MAX_VERIFIER: usize = 128;

#[must_use]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

#[must_use]
pub fn base64_url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

#[must_use]
pub fn code_verifier(random: &[u8; 32]) -> String {
    base64_url(random)
}

#[must_use]
pub fn code_challenge(verifier: &str) -> String {
    base64_url(&sha256(verifier.as_bytes()))
}

#[must_use]
pub fn is_valid_verifier(verifier: &str) -> bool {
    (MIN_VERIFIER..=MAX_VERIFIER).contains(&verifier.len())
        && verifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~'))
}

pub fn random_bytes() -> Result<[u8; 32], SpotifyError> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| SpotifyError::Random(error.to_string()))?;
    Ok(bytes)
}
