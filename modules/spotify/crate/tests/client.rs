#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use cadence_host::{MockResponse, MockServer, ScopedHttp, SecretStore};
use cadence_manifest::SettingValue;
use cadence_module_spotify::{
    Connection, Endpoints, Login, Outcome, Spotify, SpotifyError, Tokens, status_for,
};
use serde_json::json;

const NOW: i64 = 1_000_000;
const PLAYER: &str = include_str!("fixtures/player-state.json");
const DEVICES: &str = include_str!("fixtures/devices.json");
const PLAYLISTS: &str = include_str!("fixtures/playlists-page.json");
const PROFILE: &str = include_str!("fixtures/profile.json");
const NO_DEVICE: &str = include_str!("fixtures/error-no-device.json");
const PREMIUM: &str = include_str!("fixtures/error-premium.json");
const RESTRICTION: &str = include_str!("fixtures/error-restriction.json");
const UNAUTHORIZED: &str = include_str!("fixtures/error-unauthorized.json");
const ALL_SCOPES: &str = "user-read-private user-read-playback-state user-modify-playback-state user-read-currently-playing playlist-read-private playlist-read-collaborative";

struct Fixture {
    server: MockServer,
    secrets: SecretStore,
    spotify: Spotify,
}

fn spotify_for(server: &MockServer, secrets: &SecretStore) -> Spotify {
    let http = ScopedHttp::allowing_plain_http("spotify", &["127.0.0.1".to_owned()]).unwrap();
    Spotify::new(
        http,
        secrets.clone(),
        Endpoints {
            accounts: server.url(),
            api: format!("{}/v1", server.url()),
        },
        Arc::new(|| NOW),
    )
}

fn fixture() -> Fixture {
    let server = MockServer::start().unwrap();
    let secrets = SecretStore::in_memory("spotify");
    let spotify = spotify_for(&server, &secrets);
    Fixture {
        server,
        secrets,
        spotify,
    }
}

fn tokens(expires_at: i64, scope: &str) -> Tokens {
    Tokens {
        client_id: "client-1".to_owned(),
        access_token: "access-1".to_owned(),
        refresh_token: "refresh-1".to_owned(),
        expires_at,
        scope: scope.to_owned(),
    }
}

fn connected() -> Fixture {
    let fixture = fixture();
    fixture
        .secrets
        .set(
            "tokens",
            &serde_json::to_string(&tokens(NOW + 3600, ALL_SCOPES)).unwrap(),
        )
        .unwrap();
    fixture
}

fn stored(secrets: &SecretStore) -> Option<Tokens> {
    secrets
        .get("tokens")
        .unwrap()
        .map(|text| serde_json::from_str(&text).unwrap())
}

fn form(body: &str) -> BTreeMap<String, String> {
    body.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| {
            (
                key.to_owned(),
                value.replace("%3A", ":").replace("%2F", "/"),
            )
        })
        .collect()
}

fn api_code(error: &SpotifyError) -> Option<Outcome> {
    match error {
        SpotifyError::Api { outcome, .. } => Some(*outcome),
        _ => None,
    }
}

#[tokio::test]
async fn finishing_a_login_exchanges_the_code_and_keeps_the_tokens_in_the_keychain() {
    let fixture = fixture();
    fixture.server.on(
        "POST",
        "/api/token",
        MockResponse::new(
            200,
            &json!({
                "access_token": "access-new",
                "token_type": "Bearer",
                "scope": ALL_SCOPES,
                "expires_in": 3600,
                "refresh_token": "refresh-new"
            })
            .to_string(),
        ),
    );
    let login = Login::random("client-1").unwrap();
    let params = BTreeMap::from([
        ("code".to_owned(), "the-code".to_owned()),
        ("state".to_owned(), login.state.clone()),
    ]);
    fixture.spotify.finish_login(&login, &params).await.unwrap();
    let request = &fixture.server.requests()[0];
    let sent = form(&request.body);
    assert_eq!(sent["grant_type"], "authorization_code");
    assert_eq!(sent["code"], "the-code");
    assert_eq!(sent["client_id"], "client-1");
    assert_eq!(sent["code_verifier"], login.verifier);
    assert_eq!(sent["redirect_uri"], "http://127.0.0.1:43821/callback");
    assert_eq!(
        stored(&fixture.secrets),
        Some(Tokens {
            client_id: "client-1".to_owned(),
            access_token: "access-new".to_owned(),
            refresh_token: "refresh-new".to_owned(),
            expires_at: NOW + 3600,
            scope: ALL_SCOPES.to_owned(),
        })
    );
    assert!(fixture.spotify.connected().unwrap());
    assert!(!fixture.spotify.needs_reconsent().unwrap());
}

#[tokio::test]
async fn a_forged_state_never_reaches_the_token_endpoint() {
    let fixture = fixture();
    let login = Login::random("client-1").unwrap();
    let params = BTreeMap::from([
        ("code".to_owned(), "the-code".to_owned()),
        ("state".to_owned(), "forged".to_owned()),
    ]);
    assert!(matches!(
        fixture.spotify.finish_login(&login, &params).await,
        Err(SpotifyError::StateMismatch)
    ));
    assert_eq!(fixture.server.requests().len(), 0);
    assert_eq!(stored(&fixture.secrets), None);
}

#[tokio::test]
async fn a_refused_code_stores_nothing() {
    let fixture = fixture();
    fixture.server.on(
        "POST",
        "/api/token",
        MockResponse::new(
            400,
            r#"{"error":"invalid_grant","error_description":"Invalid authorization code"}"#,
        ),
    );
    let login = Login::random("client-1").unwrap();
    let params = BTreeMap::from([
        ("code".to_owned(), "old".to_owned()),
        ("state".to_owned(), login.state.clone()),
    ]);
    assert!(matches!(
        fixture.spotify.finish_login(&login, &params).await,
        Err(SpotifyError::TokenRefused(reason)) if reason == "Invalid authorization code"
    ));
    assert_eq!(stored(&fixture.secrets), None);
    assert!(!fixture.spotify.connected().unwrap());
}

#[tokio::test]
async fn without_tokens_nothing_is_sent() {
    let fixture = fixture();
    assert!(matches!(
        fixture.spotify.player().await,
        Err(SpotifyError::NotConnected)
    ));
    assert_eq!(fixture.server.requests().len(), 0);
}

#[tokio::test]
async fn the_player_state_is_read_with_the_stored_token() {
    let fixture = connected();
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(200, PLAYER));
    let state = fixture.spotify.player().await.unwrap();
    assert_eq!(state.track.unwrap().name, "Track A");
    let request = &fixture.server.requests()[0];
    assert_eq!(request.header("authorization"), Some("Bearer access-1"));
}

#[tokio::test]
async fn a_204_from_the_player_is_the_inactive_state() {
    let fixture = connected();
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(204, ""));
    assert!(!fixture.spotify.player().await.unwrap().active);
}

#[tokio::test]
async fn a_token_about_to_expire_is_refreshed_first_and_the_refresh_token_is_kept() {
    let fixture = fixture();
    fixture
        .secrets
        .set(
            "tokens",
            &serde_json::to_string(&tokens(NOW + 30, ALL_SCOPES)).unwrap(),
        )
        .unwrap();
    fixture.server.on(
        "POST",
        "/api/token",
        MockResponse::new(
            200,
            &json!({ "access_token": "access-2", "expires_in": 3600, "scope": ALL_SCOPES })
                .to_string(),
        ),
    );
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(200, PLAYER));
    fixture.spotify.player().await.unwrap();
    let requests = fixture.server.requests();
    let sent = form(&requests[0].body);
    assert_eq!(sent["grant_type"], "refresh_token");
    assert_eq!(sent["refresh_token"], "refresh-1");
    assert_eq!(sent["client_id"], "client-1");
    assert_eq!(requests[1].header("authorization"), Some("Bearer access-2"));
    let kept = stored(&fixture.secrets).unwrap();
    assert_eq!(
        (kept.access_token.as_str(), kept.refresh_token.as_str()),
        ("access-2", "refresh-1")
    );
    assert_eq!(kept.expires_at, NOW + 3600);
}

#[tokio::test]
async fn an_unexpected_401_refreshes_once_and_retries() {
    let fixture = connected();
    fixture.server.on(
        "POST",
        "/api/token",
        MockResponse::new(
            200,
            &json!({ "access_token": "access-2", "expires_in": 3600, "refresh_token": "refresh-2" })
                .to_string(),
        ),
    );
    fixture
        .server
        .on("GET", "/v1/me", MockResponse::new(401, UNAUTHORIZED));
    fixture
        .server
        .on("GET", "/v1/me", MockResponse::new(200, PROFILE));
    let profile = fixture.spotify.profile().await.unwrap();
    assert_eq!(profile.product.as_deref(), Some("premium"));
    let paths: Vec<String> = fixture
        .server
        .requests()
        .iter()
        .map(|request| format!("{} {}", request.method, request.path))
        .collect();
    assert_eq!(paths, vec!["GET /v1/me", "POST /api/token", "GET /v1/me"]);
    assert_eq!(stored(&fixture.secrets).unwrap().refresh_token, "refresh-2");
}

#[tokio::test]
async fn a_second_401_is_reported_as_unauthorized() {
    let fixture = connected();
    fixture.server.on(
        "POST",
        "/api/token",
        MockResponse::new(
            200,
            &json!({ "access_token": "access-2", "expires_in": 3600 }).to_string(),
        ),
    );
    fixture
        .server
        .on("GET", "/v1/me", MockResponse::new(401, UNAUTHORIZED));
    let error = fixture.spotify.profile().await.unwrap_err();
    assert_eq!(api_code(&error), Some(Outcome::Unauthorized));
    assert_eq!(fixture.server.requests().len(), 3);
}

#[tokio::test]
async fn pausing_while_nothing_plays_is_fine() {
    let fixture = connected();
    fixture.server.on(
        "PUT",
        "/v1/me/player/pause",
        MockResponse::new(403, RESTRICTION),
    );
    fixture.spotify.pause().await.unwrap();
}

#[tokio::test]
async fn next_and_previous_are_posts() {
    let fixture = connected();
    fixture
        .server
        .on("POST", "/v1/me/player/next", MockResponse::new(204, ""));
    fixture
        .server
        .on("POST", "/v1/me/player/previous", MockResponse::new(200, ""));
    fixture.spotify.next().await.unwrap();
    fixture.spotify.previous().await.unwrap();
    assert_eq!(fixture.server.requests().len(), 2);
}

#[tokio::test]
async fn premium_required_comes_back_as_its_own_outcome() {
    let fixture = connected();
    fixture
        .server
        .on("PUT", "/v1/me/player/play", MockResponse::new(403, PREMIUM));
    let error = fixture.spotify.play().await.unwrap_err();
    assert_eq!(api_code(&error), Some(Outcome::PremiumRequired));
}

#[tokio::test]
async fn play_without_an_active_device_retries_on_this_computer() {
    let fixture = connected();
    fixture.server.on(
        "PUT",
        "/v1/me/player/play",
        MockResponse::new(404, NO_DEVICE),
    );
    fixture
        .server
        .on("PUT", "/v1/me/player/play", MockResponse::new(204, ""));
    fixture.server.on(
        "GET",
        "/v1/me/player/devices",
        MockResponse::new(200, DEVICES),
    );
    fixture.spotify.play().await.unwrap();
    let requests = fixture.server.requests();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].query, "");
    assert_eq!(requests[1].path, "/v1/me/player/devices");
    assert_eq!(requests[2].query, "device_id=device-computer-1");
}

#[tokio::test]
async fn play_here_transfers_playback_to_the_first_computer() {
    let fixture = connected();
    fixture.server.on(
        "GET",
        "/v1/me/player/devices",
        MockResponse::new(200, DEVICES),
    );
    fixture
        .server
        .on("PUT", "/v1/me/player", MockResponse::new(204, ""));
    fixture.spotify.play_here().await.unwrap();
    let transfer = &fixture.server.requests()[1];
    let body: serde_json::Value = serde_json::from_str(&transfer.body).unwrap();
    assert_eq!(
        body,
        json!({ "device_ids": ["device-computer-1"], "play": true })
    );
}

#[tokio::test]
async fn play_here_without_spotify_open_on_a_computer_says_so() {
    let fixture = connected();
    fixture.server.on(
        "GET",
        "/v1/me/player/devices",
        MockResponse::new(200, r#"{"devices":[]}"#),
    );
    let error = fixture.spotify.play_here().await.unwrap_err();
    assert_eq!(api_code(&error), Some(Outcome::NoActiveDevice));
}

#[tokio::test]
async fn a_playlist_starts_on_the_active_device() {
    let fixture = connected();
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(200, PLAYER));
    fixture
        .server
        .on("PUT", "/v1/me/player/play", MockResponse::new(204, ""));
    fixture
        .spotify
        .play_playlist("spotify:playlist:playlist-2")
        .await
        .unwrap();
    let play = &fixture.server.requests()[1];
    assert_eq!(play.query, "device_id=device-computer-1");
    let body: serde_json::Value = serde_json::from_str(&play.body).unwrap();
    assert_eq!(
        body,
        json!({ "context_uri": "spotify:playlist:playlist-2" })
    );
}

#[tokio::test]
async fn a_playlist_without_any_active_device_falls_back_to_this_computer() {
    let fixture = connected();
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(204, ""));
    fixture.server.on(
        "GET",
        "/v1/me/player/devices",
        MockResponse::new(200, DEVICES),
    );
    fixture
        .server
        .on("PUT", "/v1/me/player/play", MockResponse::new(204, ""));
    fixture
        .spotify
        .play_playlist("spotify:playlist:playlist-2")
        .await
        .unwrap();
    assert_eq!(
        fixture.server.requests()[2].query,
        "device_id=device-computer-1"
    );
}

#[tokio::test]
async fn only_playlist_uris_can_be_started() {
    let fixture = connected();
    assert!(matches!(
        fixture.spotify.play_playlist("https://evil.example/").await,
        Err(SpotifyError::InvalidPlaylist(_))
    ));
    assert_eq!(fixture.server.requests().len(), 0);
}

#[tokio::test]
async fn playlists_are_read_a_page_at_a_time() {
    let fixture = connected();
    fixture
        .server
        .on("GET", "/v1/me/playlists", MockResponse::new(200, PLAYLISTS));
    let page = fixture.spotify.playlists(40).await.unwrap();
    assert_eq!(page.items.len(), 2);
    assert_eq!(fixture.server.requests()[0].query, "offset=40&limit=20");
}

#[tokio::test]
async fn devices_are_listed() {
    let fixture = connected();
    fixture.server.on(
        "GET",
        "/v1/me/player/devices",
        MockResponse::new(200, DEVICES),
    );
    assert_eq!(fixture.spotify.devices().await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_new_session_restores_the_tokens_from_the_keychain_and_disconnect_forgets_them() {
    let fixture = connected();
    let restored = spotify_for(&fixture.server, &fixture.secrets);
    assert!(restored.connected().unwrap());
    restored.disconnect().unwrap();
    assert!(!restored.connected().unwrap());
    assert_eq!(stored(&fixture.secrets), None);
}

#[tokio::test]
async fn a_grant_missing_a_scope_asks_for_a_re_consent() {
    let fixture = fixture();
    fixture
        .secrets
        .set(
            "tokens",
            &serde_json::to_string(&tokens(NOW + 3600, "user-read-playback-state")).unwrap(),
        )
        .unwrap();
    assert!(fixture.spotify.needs_reconsent().unwrap());
}

#[test]
fn the_status_follows_the_settings_and_the_keychain() {
    let fixture = connected();
    let settings = BTreeMap::from([
        (
            "client_id".to_owned(),
            SettingValue::Text(" client-1 ".to_owned()),
        ),
        ("autoplay".to_owned(), SettingValue::Toggle(true)),
    ]);
    let status = status_for(&settings, &fixture.spotify).unwrap();
    assert!(status.configured && status.autoplay);
    assert_eq!(status.connection, Connection::Connected);
    assert_eq!(status.redirect_uri, "http://127.0.0.1:43821/callback");
    let json = serde_json::to_value(&status).unwrap();
    assert_eq!(json["connection"], "connected");
    assert_eq!(json["redirectUri"], "http://127.0.0.1:43821/callback");
    let fresh = spotify_for(&fixture.server, &SecretStore::in_memory("spotify"));
    let empty = status_for(&BTreeMap::new(), &fresh).unwrap();
    assert!(!empty.configured && !empty.autoplay);
    assert_eq!(empty.connection, Connection::Disconnected);
    fixture
        .secrets
        .set(
            "tokens",
            &serde_json::to_string(&tokens(NOW + 3600, "user-read-playback-state")).unwrap(),
        )
        .unwrap();
    let narrow = spotify_for(&fixture.server, &fixture.secrets);
    assert_eq!(
        status_for(&settings, &narrow).unwrap().connection,
        Connection::NeedsReconsent
    );
}

#[test]
fn errors_reach_the_view_as_a_code_and_a_message() {
    let json = serde_json::to_value(SpotifyError::Api {
        outcome: Outcome::NoActiveDevice,
        message: "Player command failed: No active device found".to_owned(),
        retry_after_seconds: 0,
    })
    .unwrap();
    assert_eq!(json["code"], "no_active_device");
    assert_eq!(
        serde_json::to_value(SpotifyError::NotConfigured).unwrap()["code"],
        "not_configured"
    );
}

fn recording_sleep() -> (
    Arc<std::sync::Mutex<Vec<u64>>>,
    cadence_module_spotify::Sleep,
) {
    let slept = Arc::new(std::sync::Mutex::new(Vec::new()));
    let record = Arc::clone(&slept);
    let sleep: cadence_module_spotify::Sleep = Arc::new(move |duration: std::time::Duration| {
        record.lock().unwrap().push(duration.as_secs());
        Box::pin(async {})
    });
    (slept, sleep)
}

#[tokio::test]
async fn a_429_waits_what_retry_after_says_and_then_retries() {
    let fixture = connected();
    let (slept, sleep) = recording_sleep();
    let spotify = spotify_for(&fixture.server, &fixture.secrets).with_sleep(sleep);
    fixture.server.on(
        "GET",
        "/v1/me/player",
        MockResponse::new(429, "").header("Retry-After", "3"),
    );
    fixture
        .server
        .on("GET", "/v1/me/player", MockResponse::new(200, PLAYER));
    let state = spotify.player().await.unwrap();
    assert!(state.is_playing);
    assert_eq!(*slept.lock().unwrap(), [3]);
    assert_eq!(fixture.server.requests().len(), 2);
}

#[tokio::test]
async fn a_retry_after_longer_than_the_limit_is_reported_without_waiting() {
    let fixture = connected();
    let (slept, sleep) = recording_sleep();
    let spotify = spotify_for(&fixture.server, &fixture.secrets).with_sleep(sleep);
    fixture.server.on(
        "PUT",
        "/v1/me/player/play",
        MockResponse::new(429, "").header("Retry-After", "120"),
    );
    let error = spotify.play().await.unwrap_err();
    assert!(matches!(
        error,
        SpotifyError::Api {
            outcome: Outcome::RateLimited,
            retry_after_seconds: 120,
            ..
        }
    ));
    assert_eq!(*slept.lock().unwrap(), Vec::<u64>::new());
    assert_eq!(fixture.server.requests().len(), 1);
}

#[tokio::test]
async fn a_server_that_keeps_limiting_is_retried_twice_and_then_reported() {
    let fixture = connected();
    let (slept, sleep) = recording_sleep();
    let spotify = spotify_for(&fixture.server, &fixture.secrets).with_sleep(sleep);
    fixture.server.on(
        "POST",
        "/v1/me/player/next",
        MockResponse::new(429, "").header("Retry-After", "1"),
    );
    let error = spotify.next().await.unwrap_err();
    assert_eq!(api_code(&error), Some(Outcome::RateLimited));
    assert_eq!(*slept.lock().unwrap(), [1, 1]);
    assert_eq!(fixture.server.requests().len(), 3);
}
