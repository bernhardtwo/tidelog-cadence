#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::io::{BufRead, BufReader, Write, pipe};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cadence_host::{HostError, Sidecar};
use cadence_module_terminal::{ActivityState, SessionMessage, Sessions, TerminalError};
use cadence_terminal_protocol::{Encoding, Event, Request, decode_request, encode};

#[derive(Clone, Copy)]
enum Script {
    Echo,
    Silent,
    HangUp,
}

type Log = Arc<Mutex<Vec<Request>>>;

fn reply(out: &mut impl Write, event: &Event) {
    let _ = out.write_all(encode(event).unwrap().as_bytes());
    let _ = out.flush();
}

fn fake_host(script: Script, log: &Log) -> Sidecar {
    let (from_app, to_host) = pipe().unwrap();
    let (from_host, mut to_app) = pipe().unwrap();
    let log = Arc::clone(log);
    thread::spawn(move || {
        for line in BufReader::new(from_app).lines() {
            let request = decode_request(&line.unwrap()).unwrap();
            log.lock().unwrap().push(request.clone());
            match (script, request) {
                (Script::HangUp, _) => return,
                (Script::Silent, _) | (Script::Echo, Request::Resize { .. }) => {}
                (Script::Echo, Request::Open { .. }) => {
                    reply(&mut to_app, &Event::output(b"hello"));
                }
                (Script::Echo, request @ Request::Input { .. }) => {
                    reply(&mut to_app, &Event::output(&request.input_bytes().unwrap()));
                    if request.input_bytes().unwrap() == b"exit\r" {
                        reply(&mut to_app, &Event::Exit { code: Some(7) });
                        return;
                    }
                }
                (Script::Echo, Request::Close) => {
                    reply(&mut to_app, &Event::Exit { code: Some(0) });
                    return;
                }
            }
        }
    });
    Sidecar::from_pipes(Box::new(to_host), Box::new(from_host))
}

struct Fixture {
    sessions: Sessions,
    log: Log,
}

fn fixture(script: Script) -> Fixture {
    let log = Log::default();
    let launch_log = Arc::clone(&log);
    Fixture {
        sessions: Sessions::new(move || Ok(fake_host(script, &launch_log))),
        log,
    }
}

fn sink() -> (
    impl Fn(SessionMessage) + Send + 'static,
    Receiver<SessionMessage>,
) {
    let (sender, receiver) = mpsc::channel();
    (
        move |message| {
            let _ = sender.send(message);
        },
        receiver,
    )
}

fn next(receiver: &Receiver<SessionMessage>) -> SessionMessage {
    receiver.recv_timeout(Duration::from_secs(5)).unwrap()
}

fn output(text: &[u8]) -> SessionMessage {
    let Event::Output { data } = Event::output(text) else {
        unreachable!()
    };
    SessionMessage::Output { data }
}

fn requests(log: &Log, count: usize) -> Vec<Request> {
    for _ in 0..250 {
        let seen = log.lock().unwrap().clone();
        if seen.len() >= count {
            return seen;
        }
        thread::sleep(Duration::from_millis(20));
    }
    log.lock().unwrap().clone()
}

#[test]
fn opening_starts_a_sidecar_with_the_size_and_streams_its_output() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let first = fixture.sessions.open(100, 30, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    let (send, _second_received) = sink();
    let second = fixture.sessions.open(80, 24, send).unwrap();
    assert_ne!(first, second);
    assert_eq!(
        requests(&fixture.log, 2)[..2],
        [
            Request::Open {
                cols: 100,
                rows: 30
            },
            Request::Open { cols: 80, rows: 24 }
        ]
    );
    assert_eq!(
        fixture
            .sessions
            .list()
            .unwrap()
            .iter()
            .map(|info| info.id)
            .collect::<Vec<_>>(),
        vec![first, second]
    );
}

#[test]
fn input_and_resizes_reach_the_sidecar() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    fixture.sessions.write(id, "ls -l\r").unwrap();
    assert_eq!(next(&received), output(b"ls -l\r"));
    fixture.sessions.resize(id, 120, 40).unwrap();
    assert_eq!(
        requests(&fixture.log, 3),
        vec![
            Request::Open { cols: 80, rows: 24 },
            Request::Input {
                data: "ls -l\r".to_owned(),
                encoding: Encoding::Utf8
            },
            Request::Resize {
                cols: 120,
                rows: 40
            }
        ]
    );
}

#[test]
fn sizes_must_be_sensible() {
    let fixture = fixture(Script::Echo);
    let (send, _received) = sink();
    assert!(matches!(
        fixture.sessions.open(0, 24, send),
        Err(TerminalError::Size { .. })
    ));
    let (send, _received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    for (cols, rows) in [(80, 0), (0, 24), (5000, 24), (80, 5000)] {
        assert!(
            matches!(
                fixture.sessions.resize(id, cols, rows),
                Err(TerminalError::Size { .. })
            ),
            "{cols}x{rows}"
        );
    }
}

#[test]
fn closing_tells_the_sidecar_and_forgets_the_session() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    fixture.sessions.close(id).unwrap();
    assert_eq!(requests(&fixture.log, 2)[1], Request::Close);
    assert_eq!(fixture.sessions.list().unwrap().len(), 0);
    for result in [
        fixture.sessions.write(id, "x"),
        fixture.sessions.resize(id, 80, 24),
        fixture.sessions.close(id),
    ] {
        assert!(matches!(result, Err(TerminalError::Unknown(missing)) if missing == id));
    }
}

#[test]
fn an_exit_is_forwarded_and_the_session_stays_listed_as_exited() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    fixture.sessions.write(id, "exit\r").unwrap();
    assert_eq!(next(&received), output(b"exit\r"));
    assert_eq!(next(&received), SessionMessage::Exit { code: Some(7) });
    let listed = fixture.sessions.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].exited);
    assert_eq!(listed[0].state, ActivityState::Finished);
    fixture.sessions.close(id).unwrap();
    assert_eq!(fixture.sessions.list().unwrap().len(), 0);
}

#[test]
fn a_sidecar_that_hangs_up_counts_as_an_exit_without_code() {
    let fixture = fixture(Script::HangUp);
    let (send, received) = sink();
    fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), SessionMessage::Exit { code: None });
    assert!(fixture.sessions.list().unwrap()[0].exited);
}

#[test]
fn opening_returns_before_the_sidecar_says_anything() {
    let fixture = fixture(Script::Silent);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    fixture.sessions.write(id, "a").unwrap();
    assert!(received.recv_timeout(Duration::from_millis(100)).is_err());
    let listed = fixture.sessions.list().unwrap();
    assert_eq!((listed[0].id, listed[0].exited), (id, false));
    assert_eq!(listed[0].state, ActivityState::Idle);
}

#[test]
fn a_launch_failure_is_reported_and_leaves_nothing_behind() {
    let sessions = Sessions::new(|| Err(HostError::SidecarNotAllowed("terminal".to_owned())));
    let (send, _received) = sink();
    assert!(matches!(
        sessions.open(80, 24, send),
        Err(TerminalError::Host(HostError::SidecarNotAllowed(_)))
    ));
    assert_eq!(sessions.list().unwrap().len(), 0);
}

#[test]
fn closing_everything_tells_every_sidecar_and_forgets_every_session() {
    let fixture = fixture(Script::Echo);
    let (first_send, first) = sink();
    let (second_send, second) = sink();
    fixture.sessions.open(80, 24, first_send).unwrap();
    fixture.sessions.open(100, 30, second_send).unwrap();
    assert_eq!(next(&first), output(b"hello"));
    assert_eq!(next(&second), output(b"hello"));
    fixture.sessions.close_all();
    let closes = requests(&fixture.log, 4)
        .into_iter()
        .filter(|request| *request == Request::Close)
        .count();
    assert_eq!(closes, 2);
    assert_eq!(fixture.sessions.list().unwrap().len(), 0);
    assert_eq!(next(&first), SessionMessage::Exit { code: Some(0) });
    assert_eq!(next(&second), SessionMessage::Exit { code: Some(0) });
}

#[test]
fn binary_input_travels_as_base64_and_reaches_the_shell_byte_for_byte() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    fixture
        .sessions
        .write_encoded(id, "G1tNICEh/w==", Encoding::Base64)
        .unwrap();
    assert_eq!(next(&received), output(b"\x1b[M !!\xff"));
}

#[test]
fn input_that_is_not_base64_is_refused_before_it_reaches_the_sidecar() {
    let fixture = fixture(Script::Echo);
    let (send, received) = sink();
    let id = fixture.sessions.open(80, 24, send).unwrap();
    assert_eq!(next(&received), output(b"hello"));
    let result = fixture
        .sessions
        .write_encoded(id, "not base64!", Encoding::Base64);
    assert!(matches!(result, Err(TerminalError::Protocol(_))));
    fixture.sessions.resize(id, 90, 30).unwrap();
    assert_eq!(
        requests(&fixture.log, 2),
        vec![
            Request::Open { cols: 80, rows: 24 },
            Request::Resize { cols: 90, rows: 30 }
        ]
    );
}
