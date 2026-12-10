#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use cadence_module_spotify::{
    Login, REDIRECT_URI, SpotifyError, base64_url, code_challenge, code_verifier,
    is_valid_verifier, sha256,
};

const RFC_BYTES: [u8; 32] = [
    116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77,
    105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
];

fn hex(digest: [u8; 32]) -> String {
    digest.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

fn params(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn sha256_matches_the_known_digests() {
    assert_eq!(
        hex(sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex(sha256(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        hex(sha256(&[b'a'; 1000])),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );
}

#[test]
fn the_code_challenge_matches_the_rfc_7636_appendix_b_vector() {
    let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    assert!(is_valid_verifier(verifier));
    assert_eq!(
        code_challenge(verifier),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn the_code_verifier_from_the_rfc_random_bytes_is_the_rfc_verifier() {
    assert_eq!(
        code_verifier(&RFC_BYTES),
        "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
    );
}

#[test]
fn base64url_leaves_out_padding_and_uses_the_url_alphabet() {
    assert_eq!(base64_url(&[0xfb]), "-w");
    assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
    assert_eq!(base64_url(&[0xfb, 0xff, 0xbf]), "-_-_");
    assert_eq!(base64_url(&[]), "");
}

#[test]
fn verifier_validation_follows_the_rfc_length_and_alphabet() {
    assert!(!is_valid_verifier(&"a".repeat(42)));
    assert!(is_valid_verifier(&"a".repeat(43)));
    assert!(is_valid_verifier(&"~".repeat(128)));
    assert!(!is_valid_verifier(&"a".repeat(129)));
    assert!(!is_valid_verifier(&"+".repeat(43)));
}

#[test]
fn a_login_needs_a_client_id() {
    assert!(matches!(
        Login::new("  ", &RFC_BYTES, &[7; 32]),
        Err(SpotifyError::NotConfigured)
    ));
}

#[test]
fn the_authorize_url_carries_the_challenge_state_scopes_and_fixed_redirect() {
    let login = Login::new(" client-1 ", &RFC_BYTES, &[7; 32]).unwrap();
    assert_eq!(login.client_id, "client-1");
    assert_eq!(
        login.verifier,
        "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
    );
    assert_eq!(login.state.len(), 43);
    assert_eq!(REDIRECT_URI, "http://127.0.0.1:43821/callback");
    let url = login.authorize_url("https://accounts.spotify.com");
    let (base, query) = url.split_once('?').unwrap();
    assert_eq!(base, "https://accounts.spotify.com/authorize");
    let fields: Vec<&str> = query.split('&').collect();
    for expected in [
        "client_id=client-1",
        "response_type=code",
        "redirect_uri=http%3A%2F%2F127.0.0.1%3A43821%2Fcallback",
        "code_challenge_method=S256",
        "code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
        "scope=user-read-private%20user-read-playback-state%20user-modify-playback-state%20user-read-currently-playing%20playlist-read-private%20playlist-read-collaborative",
    ] {
        assert!(fields.contains(&expected), "{expected} in {query}");
    }
    assert!(fields.contains(&format!("state={}", login.state).as_str()));
}

#[test]
fn the_callback_must_carry_the_same_state_and_a_code() {
    let login = Login::new("client-1", &RFC_BYTES, &[7; 32]).unwrap();
    let state = login.state.clone();
    assert_eq!(
        login
            .code(&params(&[("code", "abc"), ("state", &state)]))
            .unwrap(),
        "abc"
    );
    assert!(matches!(
        login.code(&params(&[("code", "abc"), ("state", "forged")])),
        Err(SpotifyError::StateMismatch)
    ));
    assert!(matches!(
        login.code(&params(&[("code", "abc")])),
        Err(SpotifyError::StateMismatch)
    ));
    assert!(matches!(
        login.code(&params(&[("error", "access_denied"), ("state", &state)])),
        Err(SpotifyError::Denied(reason)) if reason == "access_denied"
    ));
    assert!(matches!(
        login.code(&params(&[("state", &state)])),
        Err(SpotifyError::MissingCode)
    ));
}

#[test]
fn two_logins_get_different_secrets() {
    let first = Login::random("client-1").unwrap();
    let second = Login::random("client-1").unwrap();
    assert_ne!(first.verifier, second.verifier);
    assert_ne!(first.state, second.state);
    assert!(is_valid_verifier(&first.verifier));
}
