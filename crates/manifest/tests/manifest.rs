#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;

use cadence_manifest::{
    ManifestError, Permission, Platform, SettingKind, SettingValue, discover, parse,
};

const EXAMPLE: &str = r#"
id = "example"
title = "Example"
version = "0.1.0"
author = "Tidelog Cadence contributors"
license = "MPL-2.0"
crate = "cadence-module-example"
route = "/example"
platforms = ["macos", "linux"]
commands = ["greet", "count"]
network = ["api.example.com"]
permissions = ["files"]

[[settings]]
key = "greeting"
label = "Greeting"
kind = "text"
default = "Hello"

[[settings]]
key = "loud"
label = "Shout"
kind = "toggle"
default = false

[[settings]]
key = "repeat"
label = "Repeat"
kind = "number"
min = 1
max = 5
default = 2

[[settings]]
key = "tone"
label = "Tone"
kind = "choice"
options = ["calm", "bright"]
default = "calm"
"#;

fn parsed(text: &str) -> Result<cadence_manifest::ModuleManifest, ManifestError> {
    parse(Path::new("module.toml"), text)
}

fn with(replace: &str, by: &str) -> String {
    assert!(EXAMPLE.contains(replace), "{replace}");
    EXAMPLE.replacen(replace, by, 1)
}

#[test]
fn parses_the_full_manifest() {
    let manifest = parsed(EXAMPLE).unwrap();
    assert_eq!(manifest.id, "example");
    assert_eq!(manifest.version, "0.1.0");
    assert_eq!(manifest.author, "Tidelog Cadence contributors");
    assert_eq!(manifest.license, "MPL-2.0");
    assert_eq!(manifest.crate_name, "cadence-module-example");
    assert_eq!(manifest.platforms, vec![Platform::Macos, Platform::Linux]);
    assert_eq!(manifest.commands, vec!["greet", "count"]);
    assert_eq!(manifest.network, vec!["api.example.com"]);
    assert_eq!(manifest.permissions, vec![Permission::Files]);
    assert_eq!(manifest.settings.len(), 4);
    assert_eq!(manifest.settings[0].key, "greeting");
    assert_eq!(
        manifest.settings[2].kind,
        SettingKind::Number { min: 1, max: 5 }
    );
    assert_eq!(manifest.settings[2].default, SettingValue::Number(2));
    assert_eq!(
        manifest.settings[3].kind,
        SettingKind::Choice {
            options: vec!["calm".to_owned(), "bright".to_owned()]
        }
    );
}

#[test]
fn optional_lists_default_to_empty() {
    let text = r#"
id = "tiny"
title = "Tiny"
version = "1.0.0"
author = "A"
license = "MIT"
crate = "cadence-module-tiny"
route = "/tiny"
platforms = ["linux"]
"#;
    let manifest = parsed(text).unwrap();
    assert_eq!(manifest.commands.len(), 0);
    assert_eq!(manifest.network.len(), 0);
    assert_eq!(manifest.permissions.len(), 0);
    assert_eq!(manifest.settings.len(), 0);
}

#[test]
fn unknown_fields_are_rejected_everywhere() {
    assert!(matches!(
        parsed(&format!("shell = true\n{EXAMPLE}")),
        Err(ManifestError::Parse { .. })
    ));
    assert!(matches!(
        parsed(&with(
            "default = \"Hello\"",
            "default = \"Hello\"\nsecret = true"
        )),
        Err(ManifestError::Parse { .. })
    ));
}

#[test]
fn network_and_unknown_permissions_are_not_permissions() {
    for bad in ["\"network\"", "\"camera\"", "\"shell\""] {
        assert!(
            matches!(
                parsed(&with(
                    "permissions = [\"files\"]",
                    &format!("permissions = [{bad}]")
                )),
                Err(ManifestError::Parse { .. })
            ),
            "{bad}"
        );
    }
    let all = parsed(&with(
        "permissions = [\"files\"]",
        "permissions = [\"microphone\", \"sidecar\", \"files\"]\nsidecar = \"example-host\"",
    ))
    .unwrap();
    assert_eq!(
        all.permissions,
        vec![
            Permission::Microphone,
            Permission::Sidecar,
            Permission::Files
        ]
    );
}

#[test]
fn ids_hosts_and_routes_are_validated() {
    assert!(matches!(
        parsed(&with("id = \"example\"", "id = \"Example\"")),
        Err(ManifestError::InvalidId(_))
    ));
    for host in [
        "https://api.example.com/",
        "localhost",
        "a..b",
        "*.example.com",
    ] {
        assert!(
            matches!(
                parsed(&with("\"api.example.com\"", &format!("\"{host}\""))),
                Err(ManifestError::InvalidHost { .. })
            ),
            "{host}"
        );
    }
    assert!(matches!(
        parsed(&with("route = \"/example\"", "route = \"/other\"")),
        Err(ManifestError::Invalid { .. })
    ));
    assert!(matches!(
        parsed(&with(
            "crate = \"cadence-module-example\"",
            "crate = \"example\""
        )),
        Err(ManifestError::Invalid { .. })
    ));
}

#[test]
fn version_license_and_platforms_are_validated() {
    for (from, to) in [
        ("version = \"0.1.0\"", "version = \"1\""),
        ("version = \"0.1.0\"", "version = \"0.1.x\""),
        ("license = \"MPL-2.0\"", "license = \"GPL-3.0-only\""),
        ("author = \"Tidelog Cadence contributors\"", "author = \"\""),
        ("platforms = [\"macos\", \"linux\"]", "platforms = []"),
        (
            "platforms = [\"macos\", \"linux\"]",
            "platforms = [\"macos\", \"macos\"]",
        ),
        (
            "commands = [\"greet\", \"count\"]",
            "commands = [\"greet\", \"greet\"]",
        ),
        (
            "commands = [\"greet\", \"count\"]",
            "commands = [\"Greet\"]",
        ),
    ] {
        assert!(
            matches!(parsed(&with(from, to)), Err(ManifestError::Invalid { .. })),
            "{to}"
        );
    }
    assert!(matches!(
        parsed(&with(
            "platforms = [\"macos\", \"linux\"]",
            "platforms = [\"windows\"]"
        )),
        Err(ManifestError::Parse { .. })
    ));
}

#[test]
fn settings_defaults_must_match_their_kind() {
    for (from, to) in [
        ("default = \"Hello\"", "default = 3"),
        ("default = false", "default = \"no\""),
        ("default = 2", "default = 9"),
        ("default = \"calm\"", "default = \"loud\""),
        ("min = 1", "min = 7"),
        ("options = [\"calm\", \"bright\"]", "options = []"),
        ("key = \"loud\"", "key = \"greeting\""),
        ("key = \"loud\"", "key = \"Loud\""),
    ] {
        assert!(
            matches!(
                parsed(&with(from, to)),
                Err(ManifestError::Invalid { .. } | ManifestError::Parse { .. })
            ),
            "{to}"
        );
    }
}

#[test]
fn discovery_sorts_by_id_and_checks_the_folder() {
    let root = tempfile::tempdir().unwrap();
    for id in ["zeta", "alpha"] {
        let dir = root.path().join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("module.toml"), EXAMPLE.replace("example", id)).unwrap();
    }
    fs::create_dir_all(root.path().join("not_a_module")).unwrap();
    let ids: Vec<String> = discover(root.path())
        .unwrap()
        .into_iter()
        .map(|module| module.manifest.id)
        .collect();
    assert_eq!(ids, vec!["alpha", "zeta"]);

    let wrong = root.path().join("gamma");
    fs::create_dir_all(&wrong).unwrap();
    fs::write(wrong.join("module.toml"), EXAMPLE).unwrap();
    assert!(matches!(
        discover(root.path()),
        Err(ManifestError::IdMismatch { .. })
    ));
}

#[test]
fn settings_values_serialize_plainly() {
    let manifest = parsed(EXAMPLE).unwrap();
    let defaults = manifest.default_settings();
    assert_eq!(
        defaults.get("greeting"),
        Some(&SettingValue::Text("Hello".to_owned()))
    );
    assert_eq!(defaults.get("loud"), Some(&SettingValue::Toggle(false)));
    assert!(manifest.settings[1].accepts(&SettingValue::Toggle(true)));
    assert!(!manifest.settings[2].accepts(&SettingValue::Number(6)));
    assert!(!manifest.settings[3].accepts(&SettingValue::Text("loud".to_owned())));
}

#[test]
fn a_shortcut_is_mod_plus_one_letter_or_digit() {
    assert_eq!(parsed(EXAMPLE).unwrap().shortcut, None);
    let manifest = parsed(&with(
        "route = \"/example\"",
        "route = \"/example\"\nshortcut = \"mod+n\"",
    ))
    .unwrap();
    assert_eq!(manifest.shortcut.as_deref(), Some("mod+n"));
    for bad in ["n", "mod+", "mod+N", "ctrl+n", "mod+nn", "mod+shift+n"] {
        assert!(
            matches!(
                parsed(&with(
                    "route = \"/example\"",
                    &format!("route = \"/example\"\nshortcut = \"{bad}\"")
                )),
                Err(ManifestError::Invalid { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn a_sidecar_permission_names_its_binary() {
    assert_eq!(parsed(EXAMPLE).unwrap().sidecar, None);
    let manifest = parsed(&with(
        "permissions = [\"files\"]",
        "permissions = [\"sidecar\"]\nsidecar = \"example-host2\"",
    ))
    .unwrap();
    assert_eq!(manifest.sidecar.as_deref(), Some("example-host2"));
    assert!(manifest.has_permission(Permission::Sidecar));
}

#[test]
fn a_sidecar_is_declared_exactly_when_the_permission_is() {
    for (permissions, sidecar) in [
        ("[\"sidecar\"]", ""),
        ("[\"files\"]", "sidecar = \"example-host\""),
        ("[]", "sidecar = \"example-host\""),
    ] {
        assert!(
            matches!(
                parsed(&with(
                    "permissions = [\"files\"]",
                    &format!("permissions = {permissions}\n{sidecar}")
                )),
                Err(ManifestError::Invalid { .. })
            ),
            "{permissions} {sidecar}"
        );
    }
}

#[test]
fn a_sidecar_name_is_a_plain_binary_name() {
    for bad in [
        "",
        "Host",
        "1host",
        "-host",
        "host_name",
        "../host",
        "bin/host",
        "host.exe",
        "host name",
    ] {
        assert!(
            matches!(
                parsed(&with(
                    "permissions = [\"files\"]",
                    &format!("permissions = [\"sidecar\"]\nsidecar = \"{bad}\"")
                )),
                Err(ManifestError::Invalid { .. })
            ),
            "{bad}"
        );
    }
}
