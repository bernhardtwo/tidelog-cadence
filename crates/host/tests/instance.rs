#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::sync::mpsc;
use std::time::Duration;

use cadence_host::{Instance, Profile};

#[test]
fn the_first_instance_owns_the_profile() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let first = Instance::acquire(&profile).unwrap();
    assert!(matches!(first, Instance::Primary(_)));
}

#[test]
fn a_second_instance_wakes_the_first_and_steps_aside() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let Instance::Primary(mut primary) = Instance::acquire(&profile).unwrap() else {
        panic!("expected the first instance to be primary");
    };
    let (sender, receiver) = mpsc::channel();
    primary.on_wake(move || {
        let _ = sender.send(());
    });
    let second = Instance::acquire(&profile).unwrap();
    assert!(matches!(second, Instance::Secondary));
    receiver.recv_timeout(Duration::from_secs(5)).unwrap();
}

#[test]
fn another_profile_is_independent() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let _primary = Instance::acquire(&Profile::new(first.path())).unwrap();
    assert!(matches!(
        Instance::acquire(&Profile::new(second.path())).unwrap(),
        Instance::Primary(_)
    ));
}

#[test]
fn the_profile_is_free_again_once_the_primary_ends() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    drop(Instance::acquire(&profile).unwrap());
    assert!(matches!(
        Instance::acquire(&profile).unwrap(),
        Instance::Primary(_)
    ));
}
