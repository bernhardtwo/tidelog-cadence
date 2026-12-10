#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod support;

use serde_json::json;
use support::{app, invoke, set_enabled, window};

#[test]
fn the_spotify_module_starts_disconnected_and_unconfigured() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "spotify", true);
    assert_eq!(
        invoke(&w, "plugin:spotify|status", json!({})).unwrap(),
        json!({
            "configured": false,
            "connection": "disconnected",
            "redirectUri": "http://127.0.0.1:43821/callback",
            "autoplay": false
        })
    );
    assert_eq!(
        invoke(&w, "plugin:spotify|activity_playlists", json!({})).unwrap(),
        json!([])
    );
}

#[test]
fn connecting_without_a_client_id_is_refused_before_any_browser_opens() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "spotify", true);
    let error = invoke(&w, "plugin:spotify|connect", json!({})).unwrap_err();
    assert!(error.contains("not_configured"), "{error}");
    let error = invoke(&w, "plugin:spotify|player", json!({})).unwrap_err();
    assert!(error.contains("not_connected"), "{error}");
}
