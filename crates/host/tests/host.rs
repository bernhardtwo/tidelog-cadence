#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::path::Path;

use cadence_host::{HostBackends, HostError, ModuleHost, Profile};
use cadence_manifest::{ModuleManifest, SettingValue, parse};

fn manifest(id: &str) -> ModuleManifest {
    let text = format!(
        r#"
id = "{id}"
title = "T"
version = "0.1.0"
author = "A"
license = "MPL-2.0"
crate = "cadence-module-{id}"
route = "/{id}"
platforms = ["macos", "linux"]
network = ["api.example.com"]

[[settings]]
key = "count"
label = "Count"
kind = "number"
min = 1
max = 3
default = 2
"#
    );
    parse(Path::new("module.toml"), &text).unwrap()
}

fn host(dir: &Path) -> ModuleHost {
    ModuleHost::new(
        Profile::new(dir),
        vec![manifest("alpha"), manifest("beta")],
        HostBackends::fake(),
    )
}

#[test]
fn unknown_modules_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let host = host(dir.path());
    assert!(matches!(
        host.context("gamma"),
        Err(HostError::UnknownModule(_))
    ));
    assert!(matches!(
        host.enable("gamma"),
        Err(HostError::UnknownModule(_))
    ));
    assert!(matches!(
        host.disable("gamma"),
        Err(HostError::UnknownModule(_))
    ));
}

#[test]
fn enabling_persists_in_the_profile_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let first = host(dir.path());
    assert!(!first.is_enabled("alpha"));
    first.enable("alpha").unwrap();
    assert!(first.is_enabled("alpha"));
    let state = std::fs::read_to_string(dir.path().join("core/modules.json")).unwrap();
    assert_eq!(state, r#"{"version":1,"enabled":["alpha"]}"#);
    let second = host(dir.path());
    assert_eq!(second.persisted().unwrap(), vec!["alpha"]);
    second.disable("alpha").unwrap();
    assert_eq!(host(dir.path()).persisted().unwrap(), Vec::<String>::new());
}

#[test]
fn a_persisted_id_that_is_no_longer_compiled_in_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("core")).unwrap();
    std::fs::write(
        dir.path().join("core/modules.json"),
        r#"{"version":1,"enabled":["alpha","gone"]}"#,
    )
    .unwrap();
    assert_eq!(host(dir.path()).restorable().unwrap(), vec!["alpha"]);
}

#[test]
fn a_corrupt_or_newer_state_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("core")).unwrap();
    std::fs::write(dir.path().join("core/modules.json"), "[").unwrap();
    assert!(matches!(
        host(dir.path()).persisted(),
        Err(HostError::Corrupt(_))
    ));
    std::fs::write(
        dir.path().join("core/modules.json"),
        r#"{"version":9,"enabled":[]}"#,
    )
    .unwrap();
    assert!(matches!(
        host(dir.path()).persisted(),
        Err(HostError::UnsupportedVersion(9))
    ));
}

#[test]
fn the_context_carries_the_store_and_the_declared_network() {
    let dir = tempfile::tempdir().unwrap();
    let host = host(dir.path());
    let context = host.context("alpha").unwrap();
    assert_eq!(context.id(), "alpha");
    assert_eq!(context.store().root(), dir.path().join("modules/alpha"));
    assert!(context.http().check("https://api.example.com/x").is_ok());
    assert!(context.http().check("https://example.com/").is_err());
    assert!(!context.is_enabled());
    host.enable("alpha").unwrap();
    assert!(context.is_enabled());
}

#[test]
fn settings_start_from_the_manifest_defaults_and_are_validated() {
    let dir = tempfile::tempdir().unwrap();
    let host = host(dir.path());
    let context = host.context("alpha").unwrap();
    assert_eq!(
        context.settings().unwrap().get("count"),
        Some(&SettingValue::Number(2))
    );
    host.set_setting("alpha", "count", SettingValue::Number(3))
        .unwrap();
    assert_eq!(
        context.settings().unwrap().get("count"),
        Some(&SettingValue::Number(3))
    );
    assert!(matches!(
        host.set_setting("alpha", "count", SettingValue::Number(9)),
        Err(HostError::InvalidSetting { .. })
    ));
    assert!(matches!(
        host.set_setting("alpha", "missing", SettingValue::Number(1)),
        Err(HostError::InvalidSetting { .. })
    ));
    assert!(dir.path().join("core/settings/alpha.json").is_file());
}
