#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cadence_host::{
    HostBackends, HostError, ModuleHost, Profile, RecordingSidecars, Sidecar, SidecarError,
    SidecarLauncher, SystemSidecars,
};
use cadence_manifest::{ModuleManifest, parse};

fn manifest(id: &str, sidecar: Option<&str>) -> ModuleManifest {
    let extra = sidecar.map_or_else(String::new, |name| {
        format!("permissions = [\"sidecar\"]\nsidecar = \"{name}\"\n")
    });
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
{extra}"#
    );
    parse(Path::new("module.toml"), &text).unwrap()
}

fn host(dir: &Path, sidecars: Arc<dyn SidecarLauncher>) -> ModuleHost {
    ModuleHost::new(
        Profile::new(dir),
        vec![
            manifest("alpha", Some("alpha-host")),
            manifest("beta", None),
        ],
        HostBackends {
            sidecars,
            ..HostBackends::fake()
        },
    )
}

fn script(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn first_line(sidecar: Sidecar, input: &str) -> String {
    let Sidecar {
        mut stdin,
        stdout,
        process,
    } = sidecar;
    stdin.write_all(input.as_bytes()).unwrap();
    stdin.flush().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    drop(process);
    line
}

#[test]
fn a_module_with_the_permission_launches_only_its_declared_binary() {
    let dir = tempfile::tempdir().unwrap();
    let sidecars = Arc::new(RecordingSidecars::default());
    let host = host(dir.path(), sidecars.clone());
    let sidecar = host.context("alpha").unwrap().sidecar().unwrap();
    assert_eq!(first_line(sidecar, "ping\n"), "ping\n");
    assert_eq!(sidecars.launched(), vec!["alpha-host".to_owned()]);
}

#[test]
fn a_module_without_the_permission_cannot_launch_anything() {
    let dir = tempfile::tempdir().unwrap();
    let sidecars = Arc::new(RecordingSidecars::default());
    let host = host(dir.path(), sidecars.clone());
    assert!(matches!(
        host.context("beta").unwrap().sidecar(),
        Err(HostError::SidecarNotAllowed(id)) if id == "beta"
    ));
    assert_eq!(sidecars.launched().len(), 0);
}

#[test]
fn the_system_launcher_runs_the_binary_from_its_folder_with_piped_io() {
    let bin = tempfile::tempdir().unwrap();
    script(bin.path(), "alpha-host", "read line\necho \"got $line\"");
    let profile = tempfile::tempdir().unwrap();
    let host = host(profile.path(), Arc::new(SystemSidecars::in_dir(bin.path())));
    let sidecar = host.context("alpha").unwrap().sidecar().unwrap();
    assert_eq!(first_line(sidecar, "hello\n"), "got hello\n");
}

#[test]
fn the_system_launcher_passes_extra_environment() {
    let bin = tempfile::tempdir().unwrap();
    script(bin.path(), "alpha-host", "echo \"$GREETING\"");
    let launcher = SystemSidecars::in_dir(bin.path()).with_env("GREETING", "hola");
    assert_eq!(
        first_line(launcher.launch("alpha-host").unwrap(), ""),
        "hola\n"
    );
}

#[test]
fn the_system_launcher_refuses_missing_binaries_and_paths() {
    let bin = tempfile::tempdir().unwrap();
    let launcher = SystemSidecars::in_dir(bin.path());
    assert!(matches!(
        launcher.launch("alpha-host"),
        Err(SidecarError::NotFound(path)) if path == bin.path().join("alpha-host")
    ));
    for name in ["../alpha-host", "/bin/sh", "sh -c", "", "Alpha"] {
        assert!(
            matches!(launcher.launch(name), Err(SidecarError::InvalidName(_))),
            "{name}"
        );
    }
}

#[test]
fn the_default_launcher_looks_next_to_the_running_executable() {
    let launcher = SystemSidecars::next_to_executable();
    let expected = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("cadence-missing-sidecar");
    assert!(matches!(
        launcher.launch("cadence-missing-sidecar"),
        Err(SidecarError::NotFound(path)) if path == expected
    ));
}

fn alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .unwrap()
        .success()
}

#[test]
fn dropping_the_process_stops_a_sidecar_that_does_not_exit() {
    let bin = tempfile::tempdir().unwrap();
    script(bin.path(), "alpha-host", "exec sleep 30");
    let sidecar = SystemSidecars::in_dir(bin.path())
        .launch("alpha-host")
        .unwrap();
    let pid = sidecar.process.id().unwrap();
    assert!(alive(pid));
    drop(sidecar);
    let start = Instant::now();
    while alive(pid) && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(pid));
}

#[test]
fn a_sidecar_can_be_built_from_in_memory_pipes() {
    let (reader, writer) = std::io::pipe().unwrap();
    let (out_reader, mut out_writer) = std::io::pipe().unwrap();
    out_writer.write_all(b"from the fake\n").unwrap();
    let sidecar = Sidecar::from_pipes(Box::new(writer), Box::new(out_reader));
    assert_eq!(sidecar.process.id(), None);
    drop(reader);
    assert_eq!(first_line(sidecar, ""), "from the fake\n");
}
