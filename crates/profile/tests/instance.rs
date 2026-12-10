#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::Duration;

use cadence_profile::{Instance, Problem, Profile, Reply, Request, send};

fn primary(profile: &Profile) -> cadence_profile::PrimaryInstance {
    let Instance::Primary(primary) = Instance::acquire(profile).unwrap() else {
        panic!("expected the first instance to be primary");
    };
    primary
}

#[test]
fn the_first_instance_owns_the_profile() {
    let dir = tempfile::tempdir().unwrap();
    let first = Instance::acquire(&Profile::new(dir.path())).unwrap();
    assert!(matches!(first, Instance::Primary(_)));
}

#[test]
fn a_second_instance_wakes_the_first_and_steps_aside() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let mut first = primary(&profile);
    let (sender, receiver) = mpsc::channel();
    first.on_wake(move || {
        let _ = sender.send(());
    });
    assert!(matches!(
        Instance::acquire(&profile).unwrap(),
        Instance::Secondary
    ));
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

#[test]
fn a_request_reaches_the_running_app_and_its_reply_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let mut first = primary(&profile);
    first.serve(|request| match request {
        Request::ImportRoutines { routines } if routines == "good" => Reply::Imported {
            days: vec!["mon".to_owned()],
        },
        Request::ImportRoutines { .. } => Reply::Rejected {
            issues: vec![Problem {
                location: "routines[0]".to_owned(),
                message: "bad".to_owned(),
            }],
        },
        Request::Wake => Reply::Done,
    });
    let good = Request::ImportRoutines {
        routines: "good".to_owned(),
    };
    assert_eq!(
        send(&profile, &good).unwrap(),
        Some(Reply::Imported {
            days: vec!["mon".to_owned()]
        })
    );
    let bad = Request::ImportRoutines {
        routines: "bad".to_owned(),
    };
    assert!(matches!(
        send(&profile, &bad).unwrap(),
        Some(Reply::Rejected { .. })
    ));
}

#[test]
fn nobody_answers_when_the_app_is_not_running() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    assert_eq!(send(&profile, &Request::Wake).unwrap(), None);
    drop(primary(&profile));
    assert_eq!(send(&profile, &Request::Wake).unwrap(), None);
}

#[test]
fn an_older_secondary_that_only_writes_wake_still_wakes_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let mut first = primary(&profile);
    let (sender, receiver) = mpsc::channel();
    first.on_wake(move || {
        let _ = sender.send(());
    });
    let mut stream = UnixStream::connect(profile.core_dir().join("instance.sock")).unwrap();
    stream.write_all(b"wake").unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    receiver.recv_timeout(Duration::from_secs(5)).unwrap();
}

#[test]
fn the_template_lock_lets_one_writer_in_at_a_time() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let held = profile.lock("template").unwrap();
    let other = profile.clone();
    let (sender, receiver) = mpsc::channel();
    let waiter = std::thread::spawn(move || {
        let _second = other.lock("template").unwrap();
        sender.send(()).unwrap();
    });
    assert!(receiver.recv_timeout(Duration::from_millis(200)).is_err());
    drop(held);
    receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    waiter.join().unwrap();
}
