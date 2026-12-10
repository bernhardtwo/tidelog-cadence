#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use cadence_terminal_host::session::{SHELL_OVERRIDE, shell_environment};
use cadence_terminal_protocol::{Event, Request, decode_event, encode};

struct Host {
    child: Child,
    stdin: Option<ChildStdin>,
    events: Receiver<Event>,
    _home: tempfile::TempDir,
}

fn host() -> Host {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cadence-terminal-host"))
        .env("HOME", home.path())
        .env(SHELL_OVERRIDE, "/bin/sh")
        .env("ENV", "/dev/null")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (sender, events) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if sender.send(decode_event(&line).unwrap()).is_err() {
                break;
            }
        }
    });
    Host {
        child,
        stdin: Some(stdin),
        events,
        _home: home,
    }
}

impl Host {
    fn send(&mut self, request: &Request) {
        let stdin = self.stdin.as_mut().unwrap();
        stdin
            .write_all(encode(request).unwrap().as_bytes())
            .unwrap();
        stdin.flush().unwrap();
    }

    fn type_text(&mut self, text: &str) {
        self.send(&Request::Input {
            data: text.to_owned(),
            encoding: cadence_terminal_protocol::Encoding::Utf8,
        });
    }

    fn until_exit(&self) -> (String, Option<i32>) {
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut text = Vec::new();
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            match self.events.recv_timeout(left) {
                Ok(event @ Event::Output { .. }) => text.extend(event.output_bytes().unwrap()),
                Ok(Event::Exit { code }) => {
                    return (String::from_utf8_lossy(&text).into_owned(), code);
                }
                Ok(Event::Error { message }) => panic!("{message}"),
                Err(_) => break,
            }
        }
        panic!("no exit, output so far: {}", String::from_utf8_lossy(&text));
    }

    fn finish(mut self) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.success();
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        panic!("the host did not stop");
    }
}

#[test]
fn a_session_runs_the_shell_and_reports_its_exit() {
    let mut host = host();
    host.send(&Request::Open {
        cols: 100,
        rows: 30,
    });
    host.send(&Request::Resize { cols: 90, rows: 20 });
    host.type_text("echo tidelog-$((6*7)) \"$TERM\" \"$PWD\"\r");
    host.type_text("exit 3\r");
    let (output, code) = host.until_exit();
    assert!(output.contains("tidelog-42 xterm-256color"), "{output}");
    assert!(!output.contains(SHELL_OVERRIDE), "{output}");
    assert_eq!(code, Some(3));
    assert!(host.finish());
}

#[test]
fn close_ends_the_shell_and_the_host() {
    let mut host = host();
    host.send(&Request::Open { cols: 80, rows: 24 });
    host.send(&Request::Close);
    let (_, code) = host.until_exit();
    assert_ne!(code, Some(0));
    assert!(host.finish());
}

#[test]
fn the_host_stops_when_the_app_goes_away() {
    let mut host = host();
    host.send(&Request::Open { cols: 80, rows: 24 });
    host.stdin = None;
    host.until_exit();
    assert!(host.finish());
}

#[test]
fn the_first_message_must_open_a_session() {
    let mut host = host();
    host.type_text("echo nope\r");
    let event = host.events.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(matches!(event, Event::Error { .. }), "{event:?}");
    assert!(!host.finish());
}

#[test]
fn the_shell_override_picks_the_shell_and_stays_in_the_host() {
    let environment = shell_environment(&[
        (SHELL_OVERRIDE.to_owned(), "/bin/sh".to_owned()),
        ("HOME".to_owned(), "/nowhere".to_owned()),
    ]);
    let value = |name: &str| {
        environment
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    assert_eq!(value("SHELL"), Some("/bin/sh"));
    assert_eq!(value("HOME"), Some("/nowhere"));
    assert_eq!(value(SHELL_OVERRIDE), None);
}
