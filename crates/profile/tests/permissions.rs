#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use cadence_profile::{Instance, Profile};

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn the_instance_keeps_its_folder_and_socket_private() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path().join("profile"));
    let Instance::Primary(_primary) = Instance::acquire(&profile).unwrap() else {
        panic!("expected to own the profile");
    };
    let core = profile.core_dir();
    assert_eq!(mode(&core), 0o700);
    assert_eq!(mode(&core.join("instance.sock")), 0o600);
    assert_eq!(mode(&core.join("instance.lock")), 0o600);
}

#[test]
fn a_lock_creates_a_private_folder_and_a_private_file() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let _lock = profile.lock("template").unwrap();
    assert_eq!(mode(&profile.core_dir()), 0o700);
    assert_eq!(mode(&profile.core_dir().join("template.lock")), 0o600);
}

#[test]
fn a_folder_left_open_by_an_older_version_is_closed_again() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let core = profile.core_dir();
    fs::create_dir_all(&core).unwrap();
    fs::set_permissions(&core, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(core.join("instance.lock"), b"").unwrap();
    fs::set_permissions(
        core.join("instance.lock"),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    let Instance::Primary(_primary) = Instance::acquire(&profile).unwrap() else {
        panic!("expected to own the profile");
    };
    assert_eq!(mode(&core), 0o700);
    assert_eq!(mode(&core.join("instance.lock")), 0o600);
    assert_eq!(mode(&core.join("instance.sock")), 0o600);
}
