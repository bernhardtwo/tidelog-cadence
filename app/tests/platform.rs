#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod support;

use serde_json::json;
use support::{Fakes, app_with, invoke, window};

#[test]
fn launch_at_login_goes_through_the_platform_login_item() {
    let profile = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);
    assert_eq!(
        invoke(&window, "autostart_get", json!({})).unwrap(),
        json!(false)
    );
    invoke(&window, "autostart_set", json!({ "enabled": true })).unwrap();
    assert!(*fakes.login.enabled.lock().unwrap());
    assert_eq!(
        invoke(&window, "autostart_get", json!({})).unwrap(),
        json!(true)
    );
}
