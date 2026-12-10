use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Instant;

use cadence_host::{HostError, Sidecar, SidecarProcess};
use cadence_terminal_protocol::{Encoding, Event, ProtocolError, Request, decode_event, encode};
use serde::Serialize;

use crate::activity::{Activity, ActivityState};

pub const MAX_CELLS: u16 = 1_000;

#[derive(Debug, thiserror::Error)]
pub enum TerminalError {
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    #[error("the terminal host stopped answering: {0}")]
    Io(#[from] io::Error),
    #[error("no terminal session {0}")]
    Unknown(u64),
    #[error("a terminal of {cols} by {rows} cells is not possible")]
    Size { cols: u16, rows: u16 },
    #[error("terminal sessions lock poisoned")]
    Poisoned,
}

impl<T> From<PoisonError<T>> for TerminalError {
    fn from(_: PoisonError<T>) -> Self {
        Self::Poisoned
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SessionMessage {
    Output { data: String },
    Exit { code: Option<i32> },
    Error { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionInfo {
    pub id: u64,
    pub state: ActivityState,
    pub exited: bool,
}

type Launch = Box<dyn Fn() -> Result<Sidecar, HostError> + Send + Sync>;

struct Session {
    stdin: Box<dyn Write + Send>,
    activity: Arc<Mutex<Activity>>,
    _process: SidecarProcess,
}

#[derive(Default)]
struct Table {
    next: u64,
    sessions: BTreeMap<u64, Session>,
}

pub struct Sessions {
    launch: Launch,
    epoch: Instant,
    table: Mutex<Table>,
}

fn check_size(cols: u16, rows: u16) -> Result<(), TerminalError> {
    let fits = |cells: u16| (1..=MAX_CELLS).contains(&cells);
    if fits(cols) && fits(rows) {
        Ok(())
    } else {
        Err(TerminalError::Size { cols, rows })
    }
}

fn millis(epoch: Instant) -> i64 {
    i64::try_from(epoch.elapsed().as_millis()).unwrap_or(i64::MAX)
}

fn send(stdin: &mut Box<dyn Write + Send>, request: &Request) -> Result<(), TerminalError> {
    stdin.write_all(encode(request)?.as_bytes())?;
    stdin.flush()?;
    Ok(())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn pump(
    stdout: Box<dyn Read + Send>,
    activity: &Mutex<Activity>,
    epoch: Instant,
    sink: &(dyn Fn(SessionMessage) + Send),
) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match decode_event(&line) {
            Ok(Event::Output { data }) => {
                lock(activity).output(millis(epoch));
                sink(SessionMessage::Output { data });
            }
            Ok(Event::Exit { code }) => {
                lock(activity).exited(millis(epoch));
                sink(SessionMessage::Exit { code });
                return;
            }
            Ok(Event::Error { message }) => sink(SessionMessage::Error { message }),
            Err(error) => sink(SessionMessage::Error {
                message: error.to_string(),
            }),
        }
    }
    lock(activity).exited(millis(epoch));
    sink(SessionMessage::Exit { code: None });
}

impl Sessions {
    pub fn new(launch: impl Fn() -> Result<Sidecar, HostError> + Send + Sync + 'static) -> Self {
        Self {
            launch: Box::new(launch),
            epoch: Instant::now(),
            table: Mutex::new(Table::default()),
        }
    }

    pub fn open(
        &self,
        cols: u16,
        rows: u16,
        sink: impl Fn(SessionMessage) + Send + 'static,
    ) -> Result<u64, TerminalError> {
        check_size(cols, rows)?;
        let Sidecar {
            mut stdin,
            stdout,
            process,
        } = (self.launch)()?;
        send(&mut stdin, &Request::Open { cols, rows })?;
        let activity = Arc::new(Mutex::new(Activity::new(millis(self.epoch))));
        let pumped = Arc::clone(&activity);
        let epoch = self.epoch;
        thread::spawn(move || pump(stdout, &pumped, epoch, &sink));
        let mut table = self.table.lock()?;
        table.next += 1;
        let id = table.next;
        table.sessions.insert(
            id,
            Session {
                stdin,
                activity,
                _process: process,
            },
        );
        Ok(id)
    }

    fn with_session<T>(
        &self,
        id: u64,
        action: impl FnOnce(&mut Session) -> Result<T, TerminalError>,
    ) -> Result<T, TerminalError> {
        let mut table = self.table.lock()?;
        let session = table
            .sessions
            .get_mut(&id)
            .ok_or(TerminalError::Unknown(id))?;
        action(session)
    }

    pub fn write(&self, id: u64, data: &str) -> Result<(), TerminalError> {
        self.write_encoded(id, data, Encoding::Utf8)
    }

    pub fn write_encoded(
        &self,
        id: u64,
        data: &str,
        encoding: Encoding,
    ) -> Result<(), TerminalError> {
        let request = Request::Input {
            data: data.to_owned(),
            encoding,
        };
        request.input_bytes()?;
        let now = millis(self.epoch);
        self.with_session(id, |session| {
            lock(&session.activity).input(now);
            send(&mut session.stdin, &request)
        })
    }

    pub fn resize(&self, id: u64, cols: u16, rows: u16) -> Result<(), TerminalError> {
        check_size(cols, rows)?;
        self.with_session(id, |session| {
            send(&mut session.stdin, &Request::Resize { cols, rows })
        })
    }

    pub fn close(&self, id: u64) -> Result<(), TerminalError> {
        let mut session = self
            .table
            .lock()?
            .sessions
            .remove(&id)
            .ok_or(TerminalError::Unknown(id))?;
        let _ = send(&mut session.stdin, &Request::Close);
        Ok(())
    }

    pub fn close_all(&self) {
        let sessions = std::mem::take(&mut lock(&self.table).sessions);
        for (_, mut session) in sessions {
            let _ = send(&mut session.stdin, &Request::Close);
        }
    }

    pub fn list(&self) -> Result<Vec<SessionInfo>, TerminalError> {
        let now = millis(self.epoch);
        let table = self.table.lock()?;
        Ok(table
            .sessions
            .iter()
            .map(|(id, session)| {
                let mut activity = lock(&session.activity);
                activity.tick(now);
                SessionInfo {
                    id: *id,
                    state: activity.state(),
                    exited: activity.is_exited(),
                }
            })
            .collect())
    }
}
