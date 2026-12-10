#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;

use xtask::modules::XtaskError;
use xtask::sidecars::{
    BUNDLE_CONFIG, bundled_sidecars, check_sidecars, host_triple, sidecar_file_name,
};

fn module(root: &Path, id: &str, sidecar: Option<&str>) {
    let dir = root.join("modules").join(id);
    fs::create_dir_all(dir.join("crate")).unwrap();
    let (permissions, line) = sidecar.map_or_else(
        || ("[]".to_owned(), String::new()),
        |name| {
            (
                "[\"sidecar\"]".to_owned(),
                format!("sidecar = \"{name}\"\n"),
            )
        },
    );
    fs::write(
        dir.join("module.toml"),
        format!(
            "id = \"{id}\"\ntitle = \"A\"\nversion = \"0.1.0\"\nauthor = \"A\"\nlicense = \"MPL-2.0\"\ncrate = \"cadence-module-{id}\"\nroute = \"/{id}\"\nplatforms = [\"macos\", \"linux\"]\npermissions = {permissions}\n{line}"
        ),
    )
    .unwrap();
}

fn bundle(root: &Path, names: &[&str]) {
    fs::create_dir_all(root.join("app")).unwrap();
    let list = names
        .iter()
        .map(|name| format!("\"binaries/{name}\""))
        .collect::<Vec<_>>()
        .join(", ");
    fs::write(
        root.join(BUNDLE_CONFIG),
        format!("{{ \"bundle\": {{ \"externalBin\": [{list}] }} }}"),
    )
    .unwrap();
}

#[test]
fn the_bundle_names_its_sidecars_under_binaries() {
    let root = tempfile::tempdir().unwrap();
    bundle(root.path(), &["cadence-terminal-host", "cadence-mcp"]);
    assert_eq!(
        bundled_sidecars(root.path()).unwrap(),
        ["cadence-terminal-host", "cadence-mcp"]
    );
}

#[test]
fn every_module_sidecar_must_ship_in_the_bundle() {
    let root = tempfile::tempdir().unwrap();
    module(root.path(), "alpha", Some("alpha-host"));
    module(root.path(), "beta", None);
    bundle(root.path(), &[]);
    let Err(XtaskError::Report(report)) = check_sidecars(root.path()) else {
        panic!("a missing sidecar was accepted");
    };
    assert!(report.contains("alpha-host"), "{report}");
    bundle(root.path(), &["alpha-host"]);
    check_sidecars(root.path()).unwrap();
}

#[test]
fn tauri_wants_each_sidecar_suffixed_with_the_target_triple() {
    assert_eq!(
        sidecar_file_name("cadence-terminal-host", "aarch64-apple-darwin"),
        "cadence-terminal-host-aarch64-apple-darwin"
    );
    let rustc = "rustc 1.100.1 (abc 2026-11-01)\nbinary: rustc\nhost: x86_64-unknown-linux-gnu\nrelease: 1.100.1\n";
    assert_eq!(host_triple(rustc).unwrap(), "x86_64-unknown-linux-gnu");
    assert!(host_triple("binary: rustc\n").is_err());
}

#[test]
fn the_repository_bundle_ships_the_terminal_host() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    check_sidecars(&root).unwrap();
    assert!(
        bundled_sidecars(&root)
            .unwrap()
            .contains(&"cadence-terminal-host".to_owned())
    );
}
