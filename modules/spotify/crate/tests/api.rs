#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeSet;

use cadence_module_spotify::{
    Command, Device, Outcome, PlayerState, classify, missing_scopes, parse_devices, parse_error,
    parse_player_state, parse_playlist_page, parse_profile, parse_scopes,
};

const PROFILE: &str = include_str!("fixtures/profile.json");
const PROFILE_NO_PRODUCT: &str = include_str!("fixtures/profile-no-product.json");
const DEVICES: &str = include_str!("fixtures/devices.json");
const PLAYER: &str = include_str!("fixtures/player-state.json");
const PLAYLISTS: &str = include_str!("fixtures/playlists-page.json");
const PLAYLISTS_LAST: &str = include_str!("fixtures/playlists-last-page.json");
const NO_DEVICE: &str = include_str!("fixtures/error-no-device.json");
const NOT_FOUND: &str = include_str!("fixtures/error-not-found.json");
const RESTRICTION: &str = include_str!("fixtures/error-restriction.json");
const PREMIUM: &str = include_str!("fixtures/error-premium.json");
const UNAUTHORIZED: &str = include_str!("fixtures/error-unauthorized.json");
const RATE_LIMIT: &str = include_str!("fixtures/error-rate-limit.json");

#[test]
fn the_profile_carries_the_product_when_the_scope_allows_it() {
    let premium = parse_profile(PROFILE).unwrap();
    assert_eq!(premium.id, "user-1");
    assert_eq!(premium.display_name, "Someone");
    assert_eq!(premium.product.as_deref(), Some("premium"));
    let unknown = parse_profile(PROFILE_NO_PRODUCT).unwrap();
    assert_eq!(unknown.display_name, "Someone");
    assert_eq!(unknown.product, None);
    assert!(parse_profile("[]").is_err());
    assert!(parse_profile("not json").is_err());
}

#[test]
fn devices_list_every_entry_with_its_activity_and_volume() {
    let devices = parse_devices(DEVICES).unwrap();
    assert_eq!(
        devices,
        vec![
            Device {
                id: "device-computer-1".to_owned(),
                name: "MY-PC".to_owned(),
                kind: "Computer".to_owned(),
                is_active: false,
                volume_percent: 0,
            },
            Device {
                id: "device-phone-1".to_owned(),
                name: "Phone".to_owned(),
                kind: "Smartphone".to_owned(),
                is_active: true,
                volume_percent: 65,
            },
        ]
    );
}

#[test]
fn the_player_state_carries_track_artists_cover_device_and_context() {
    let state = parse_player_state(PLAYER).unwrap();
    assert!(state.active);
    assert!(state.is_playing);
    assert_eq!(state.progress_ms, 2205);
    let device = state.device.unwrap();
    assert_eq!(device.name, "MY-PC");
    assert_eq!(device.volume_percent, 50);
    let track = state.track.unwrap();
    assert_eq!(track.name, "Track A");
    assert_eq!(track.artists, "Artist A, Artist B");
    assert_eq!(track.album_name, "Album A");
    assert_eq!(track.duration_ms, 180_000);
    assert_eq!(track.image_url, "https://i.example/album-300.jpg");
    assert_eq!(state.context_uri, "spotify:playlist:playlist-1");
}

#[test]
fn an_empty_player_body_is_the_inactive_state() {
    let state = parse_player_state("").unwrap();
    assert!(!state.active);
    assert_eq!(state.track, None);
    assert_eq!(parse_player_state("  \n").unwrap(), PlayerState::default());
}

#[test]
fn the_player_state_serializes_for_the_view_in_camel_case() {
    let json = serde_json::to_value(parse_player_state(PLAYER).unwrap()).unwrap();
    assert_eq!(json["isPlaying"], true);
    assert_eq!(json["progressMs"], 2205);
    assert_eq!(json["track"]["imageUrl"], "https://i.example/album-300.jpg");
    assert_eq!(json["device"]["kind"], "Computer");
    assert_eq!(json["contextUri"], "spotify:playlist:playlist-1");
}

#[test]
fn a_playlist_page_pages_through_next_and_skips_null_entries() {
    let page = parse_playlist_page(PLAYLISTS).unwrap();
    assert_eq!((page.total, page.offset, page.limit), (30, 0, 2));
    assert!(page.has_next);
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.items[0].name, "French with music");
    assert_eq!(page.items[0].uri, "spotify:playlist:playlist-1");
    assert_eq!(page.items[0].owner_name, "Someone");
    assert_eq!(page.items[0].image_url, "https://i.example/playlist-1.jpg");
    assert_eq!(page.items[1].name, "Cosmic");
    let last = parse_playlist_page(PLAYLISTS_LAST).unwrap();
    assert!(!last.has_next);
    assert_eq!(last.items.len(), 1);
}

#[test]
fn error_bodies_expose_status_message_and_reason() {
    let error = parse_error(NO_DEVICE).unwrap();
    assert_eq!(error.status, 404);
    assert_eq!(error.reason, "NO_ACTIVE_DEVICE");
    assert!(error.message.contains("No active device"));
    assert_eq!(parse_error(""), None);
    assert_eq!(parse_error("{}"), None);
    assert_eq!(parse_error("not json"), None);
}

#[test]
fn any_2xx_is_a_success_whatever_the_documentation_promised() {
    assert_eq!(classify(Command::Play, 204, "", None).outcome, Outcome::Ok);
    assert_eq!(classify(Command::Play, 200, "", None).outcome, Outcome::Ok);
    assert_eq!(classify(Command::Next, 200, "", None).outcome, Outcome::Ok);
    assert_eq!(
        classify(Command::Read, 200, "{}", None).outcome,
        Outcome::Ok
    );
}

#[test]
fn no_active_device_is_its_own_outcome_and_other_404s_stay_not_found() {
    assert_eq!(
        classify(Command::Play, 404, NO_DEVICE, None).outcome,
        Outcome::NoActiveDevice
    );
    assert_eq!(
        classify(Command::Read, 404, NOT_FOUND, None).outcome,
        Outcome::NotFound
    );
}

#[test]
fn pausing_while_nothing_plays_is_a_no_op_not_an_error() {
    assert_eq!(
        classify(Command::Pause, 403, RESTRICTION, None).outcome,
        Outcome::NothingToPause
    );
    assert_eq!(
        classify(Command::Next, 403, RESTRICTION, None).outcome,
        Outcome::Forbidden
    );
}

#[test]
fn premium_required_is_its_own_outcome() {
    let result = classify(Command::Play, 403, PREMIUM, None);
    assert_eq!(result.outcome, Outcome::PremiumRequired);
    assert!(result.message.contains("Premium"));
}

#[test]
fn unauthorized_asks_for_a_refresh_and_429_carries_the_retry_delay() {
    assert_eq!(
        classify(Command::Read, 401, UNAUTHORIZED, None).outcome,
        Outcome::Unauthorized
    );
    let limited = classify(Command::Read, 429, RATE_LIMIT, Some("7"));
    assert_eq!(limited.outcome, Outcome::RateLimited);
    assert_eq!(limited.retry_after_seconds, 7);
    assert_eq!(
        classify(Command::Read, 429, "", None).retry_after_seconds,
        1
    );
    assert_eq!(
        classify(Command::Read, 429, "", Some("soon")).retry_after_seconds,
        1
    );
    assert_eq!(
        classify(Command::Read, 503, "", None).outcome,
        Outcome::ServerError
    );
    assert_eq!(
        classify(Command::Read, 418, "", None).outcome,
        Outcome::Other
    );
}

#[test]
fn a_token_granted_without_the_profile_scope_needs_a_re_consent() {
    let granted = parse_scopes(
        "user-read-playback-state user-modify-playback-state user-read-currently-playing \
         playlist-read-private playlist-read-collaborative",
    );
    assert_eq!(missing_scopes(&granted), vec!["user-read-private"]);
    let mut full = granted;
    full.insert("user-read-private".to_owned());
    assert_eq!(missing_scopes(&full).len(), 0);
    assert_eq!(parse_scopes("  "), BTreeSet::new());
}
