#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod support;

use std::path::PathBuf;
use std::time::Duration;

use cadence_host::{CoreEvent, ModuleHost, Phase, PomodoroEvent};
use serde_json::json;
use support::{app, files_under, invoke, invoke_from, set_enabled, wait_for, window};
use tauri::Manager;
use tauri::ipc::CapabilityBuilder;

#[test]
fn a_disabled_module_is_rejected_by_the_acl() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let err = invoke(
        &window(&app),
        "plugin:example|greet",
        json!({ "name": "x" }),
    )
    .unwrap_err();
    assert!(err.contains("not allowed"), "{err}");
}

#[test]
fn enabling_grants_the_module_at_runtime() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "example", true);
    assert_eq!(
        invoke(&w, "plugin:example|greet", json!({ "name": "Ada" })).unwrap(),
        json!("Hello, Ada")
    );
}

#[test]
fn a_remote_origin_is_rejected_even_when_enabled() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "example", true);
    let err = invoke_from(
        &w,
        "https://evil.example/",
        "plugin:example|greet",
        json!({ "name": "x" }),
    )
    .unwrap_err();
    assert!(err.contains("not allowed"), "{err}");
}

#[test]
fn disabling_without_restart_is_enforced_by_the_gate() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "example", true);
    set_enabled(&w, "example", false);
    let err = invoke(&w, "plugin:example|greet", json!({ "name": "x" })).unwrap_err();
    assert!(err.contains("module example is disabled"), "{err}");
    set_enabled(&w, "example", true);
    assert_eq!(
        invoke(&w, "plugin:example|greet", json!({ "name": "y" })).unwrap(),
        json!("Hello, y")
    );
}

#[test]
fn a_deny_capability_cannot_be_undone_until_restart() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "example", true);
    app.add_capability(
        CapabilityBuilder::new("module-example-revoked")
            .window("main")
            .permission("example:deny-greet"),
    )
    .unwrap();
    set_enabled(&w, "example", true);
    let err = invoke(&w, "plugin:example|greet", json!({ "name": "x" })).unwrap_err();
    assert!(err.contains("explicitly denied"), "{err}");
}

#[test]
fn the_enabled_set_survives_a_restart_of_the_same_profile() {
    let profile = tempfile::tempdir().unwrap();
    {
        let app = app(profile.path());
        set_enabled(&window(&app), "example", true);
    }
    let app = app(profile.path());
    let w = window(&app);
    assert_eq!(
        invoke(&w, "plugin:example|greet", json!({ "name": "z" })).unwrap(),
        json!("Hello, z")
    );
    let listed = invoke(&w, "list_modules", json!({})).unwrap();
    assert_eq!(listed[0]["id"], "example");
    assert_eq!(listed[0]["enabled"], true);
    assert_eq!(listed[0]["route"], "/example");
    assert_eq!(listed[0]["settings"][0]["key"], "greeting");
    assert_eq!(listed[0]["values"]["greeting"], "Hello");
}

#[test]
fn settings_are_validated_against_the_manifest() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    set_enabled(&w, "example", true);
    invoke(
        &w,
        "set_module_setting",
        json!({ "id": "example", "key": "shout", "value": true }),
    )
    .unwrap();
    assert_eq!(
        invoke(&w, "plugin:example|greet", json!({ "name": "ada" })).unwrap(),
        json!("HELLO, ADA")
    );
    let err = invoke(
        &w,
        "set_module_setting",
        json!({ "id": "example", "key": "shout", "value": "yes" }),
    )
    .unwrap_err();
    assert!(err.contains("no setting shout"), "{err}");
}

#[test]
fn unknown_modules_are_refused_without_touching_the_acl() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    let err = invoke(
        &w,
        "set_module_enabled",
        json!({ "id": "gamma", "enabled": true }),
    )
    .unwrap_err();
    assert!(err.contains("unknown module gamma"), "{err}");
    assert!(invoke(&w, "list_modules", json!({})).is_ok());
    let host = app.state::<ModuleHost>();
    assert!(host.activate(app.handle(), "gamma").is_err());
}

#[test]
fn bus_events_reach_an_enabled_module_and_its_data_stays_in_the_profile() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let w = window(&app);
    let log = profile.path().join("modules/example/pomodoro.log");
    let host = app.state::<ModuleHost>();

    host.publish(CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::Focus,
        at: 1,
    }));
    std::thread::sleep(Duration::from_millis(200));
    assert!(!log.exists(), "a disabled module receives nothing");

    set_enabled(&w, "example", true);
    host.publish(CoreEvent::Pomodoro(PomodoroEvent::PhaseChanged {
        from: Phase::Focus,
        to: Phase::ShortBreak,
        at: 2,
    }));
    host.publish(CoreEvent::Pomodoro(PomodoroEvent::Finished {
        phase: Phase::ShortBreak,
        at: 3,
    }));
    let text = wait_for(&log, "finished");
    assert!(
        text.contains(r#""kind":"phase_changed","from":"focus","to":"short_break""#),
        "{text}"
    );
    assert!(!text.contains(r#""at":1"#), "{text}");
    let via_ipc = invoke(&w, "plugin:example|pomodoro_log", json!({})).unwrap();
    assert_eq!(via_ipc.as_str().unwrap(), text);
    assert_eq!(
        files_under(profile.path()),
        vec![
            PathBuf::from("core/modules.json"),
            PathBuf::from("modules/example/pomodoro.log")
        ]
    );
}
