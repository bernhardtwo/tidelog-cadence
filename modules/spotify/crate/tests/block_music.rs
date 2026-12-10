#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::sync::Arc;

use cadence_host::{BlockEvent, CoreEvent, MockResponse, MockServer, ScopedHttp, SecretStore};
use cadence_module_spotify::{BlockMusic, Endpoints, Spotify, Tokens};

const NOW: i64 = 1_000_000;
const PLAYER: &str = include_str!("fixtures/player-state.json");
const SCOPES: &str = "user-read-private user-read-playback-state user-modify-playback-state user-read-currently-playing playlist-read-private playlist-read-collaborative";

fn spotify(server: &MockServer, connected: bool) -> Spotify {
    let secrets = SecretStore::in_memory("spotify");
    if connected {
        let tokens = Tokens {
            client_id: "client-1".to_owned(),
            access_token: "access-1".to_owned(),
            refresh_token: "refresh-1".to_owned(),
            expires_at: NOW + 3600,
            scope: SCOPES.to_owned(),
        };
        secrets
            .set("tokens", &serde_json::to_string(&tokens).unwrap())
            .unwrap();
    }
    let http = ScopedHttp::allowing_plain_http("spotify", &["127.0.0.1".to_owned()]).unwrap();
    Spotify::new(
        http,
        secrets,
        Endpoints {
            accounts: server.url(),
            api: format!("{}/v1", server.url()),
        },
        Arc::new(|| NOW),
    )
}

fn block(kind: &str) -> CoreEvent {
    let name = "Work".to_owned();
    CoreEvent::Block(match kind {
        "started" => BlockEvent::Started { name, at: 1 },
        "paused" => BlockEvent::Paused { name, at: 2 },
        "resumed" => BlockEvent::Resumed { name, at: 3 },
        _ => BlockEvent::Ended { name, at: 4 },
    })
}

fn calls(server: &MockServer) -> Vec<String> {
    server
        .requests()
        .iter()
        .map(|request| format!("{} {}", request.method, request.path))
        .collect()
}

fn playing(server: &MockServer, is_playing: bool) {
    let body = PLAYER.replace(
        "\"is_playing\": true",
        &format!("\"is_playing\": {is_playing}"),
    );
    server.on("GET", "/v1/me/player", MockResponse::new(200, &body));
    server.on("PUT", "/v1/me/player/pause", MockResponse::new(204, ""));
    server.on("PUT", "/v1/me/player/play", MockResponse::new(204, ""));
}

#[tokio::test]
async fn pausing_the_block_pauses_the_music_and_resuming_plays_it_again() {
    let server = MockServer::start().unwrap();
    playing(&server, true);
    let spotify = spotify(&server, true);
    let music = BlockMusic::default();
    music.follow(&block("paused"), &spotify).await.unwrap();
    music.follow(&block("resumed"), &spotify).await.unwrap();
    assert_eq!(
        calls(&server),
        [
            "GET /v1/me/player",
            "PUT /v1/me/player/pause",
            "PUT /v1/me/player/play"
        ]
    );
}

#[tokio::test]
async fn music_that_was_not_playing_stays_quiet_on_resume() {
    let server = MockServer::start().unwrap();
    playing(&server, false);
    let spotify = spotify(&server, true);
    let music = BlockMusic::default();
    music.follow(&block("paused"), &spotify).await.unwrap();
    music.follow(&block("resumed"), &spotify).await.unwrap();
    assert_eq!(calls(&server), ["GET /v1/me/player"]);
}

#[tokio::test]
async fn a_new_or_ended_block_forgets_the_music_paused_with_the_last_one() {
    for between in ["started", "ended"] {
        let server = MockServer::start().unwrap();
        playing(&server, true);
        let spotify = spotify(&server, true);
        let music = BlockMusic::default();
        music.follow(&block("paused"), &spotify).await.unwrap();
        music.follow(&block(between), &spotify).await.unwrap();
        music.follow(&block("resumed"), &spotify).await.unwrap();
        assert_eq!(
            calls(&server),
            ["GET /v1/me/player", "PUT /v1/me/player/pause"],
            "{between}"
        );
    }
}

#[tokio::test]
async fn without_a_connection_the_block_never_reaches_spotify() {
    let server = MockServer::start().unwrap();
    playing(&server, true);
    let spotify = spotify(&server, false);
    let music = BlockMusic::default();
    music.follow(&block("paused"), &spotify).await.unwrap();
    music.follow(&block("resumed"), &spotify).await.unwrap();
    assert_eq!(calls(&server), Vec::<String>::new());
}
