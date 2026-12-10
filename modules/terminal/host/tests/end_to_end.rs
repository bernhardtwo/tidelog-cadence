#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use cadence_host::{HostBackends, ModuleHost, Profile, SystemSidecars};
use cadence_module_terminal::{SessionMessage, Sessions};
use cadence_terminal_host::session::SHELL_OVERRIDE;
use cadence_terminal_protocol::Event;

const MANIFEST: &str = include_str!("../../module.toml");

#[test]
fn the_module_runs_a_command_through_the_real_host_and_shell() {
    let binary = Path::new(env!("CARGO_BIN_EXE_cadence-terminal-host"));
    let home = tempfile::tempdir().unwrap();
    let profile = tempfile::tempdir().unwrap();
    let sidecars = SystemSidecars::in_dir(binary.parent().unwrap())
        .with_env("HOME", home.path().to_str().unwrap())
        .with_env(SHELL_OVERRIDE, "/bin/sh")
        .with_env("ENV", "/dev/null");
    let host = ModuleHost::new(
        Profile::new(profile.path()),
        vec![cadence_manifest::parse(Path::new("module.toml"), MANIFEST).unwrap()],
        HostBackends {
            sidecars: Arc::new(sidecars),
            ..HostBackends::fake()
        },
    );
    let context = host.context("terminal").unwrap();
    let sessions = Sessions::new(move || context.sidecar());
    let (sender, received) = mpsc::channel();
    let id = sessions
        .open(80, 24, move |message| {
            let _ = sender.send(message);
        })
        .unwrap();
    sessions
        .write(id, "printf 'tidelog-%s\\n' $((6*7)) && exit 0\r")
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut text = Vec::new();
    let code = loop {
        let left = deadline
            .checked_duration_since(Instant::now())
            .expect("the shell did not exit in time");
        match received.recv_timeout(left).unwrap() {
            SessionMessage::Output { data } => {
                text.extend(Event::Output { data }.output_bytes().unwrap());
            }
            SessionMessage::Exit { code } => break code,
            SessionMessage::Error { message } => panic!("{message}"),
        }
    };
    let text = String::from_utf8_lossy(&text);
    assert!(text.contains("tidelog-42"), "{text}");
    assert_eq!(code, Some(0));
    assert!(sessions.list().unwrap()[0].exited);
    sessions.close(id).unwrap();
}
