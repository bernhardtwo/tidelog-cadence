use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Profile;

const LOCK_FILE: &str = "instance.lock";
const SOCKET_FILE: &str = "instance.sock";
const LEGACY_WAKE: &[u8] = b"wake";
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    #[error("could not reach the profile: {0}")]
    Io(#[from] io::Error),
    #[error("the running app sent a reply this version does not understand: {0}")]
    Reply(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Request {
    Wake,
    ImportRoutines { routines: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub location: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Reply {
    Done,
    Imported { days: Vec<String> },
    Rejected { issues: Vec<Problem> },
    Failed { message: String },
}

pub enum Instance {
    Primary(PrimaryInstance),
    Secondary,
}

pub struct PrimaryInstance {
    socket: PathBuf,
    listener: Option<UnixListener>,
    _lock: File,
}

fn socket_path(profile: &Profile) -> PathBuf {
    profile.core_dir().join(SOCKET_FILE)
}

impl Instance {
    pub fn acquire(profile: &Profile) -> Result<Self, InstanceError> {
        let dir = profile.core_dir();
        fs::create_dir_all(&dir)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join(LOCK_FILE))?;
        let socket = socket_path(profile);
        match lock.try_lock() {
            Ok(()) => {
                match fs::remove_file(&socket) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => {
                        return Err(error.into());
                    }
                    _ => {}
                }
                let listener = UnixListener::bind(&socket)?;
                Ok(Self::Primary(PrimaryInstance {
                    socket,
                    listener: Some(listener),
                    _lock: lock,
                }))
            }
            Err(TryLockError::WouldBlock) => {
                let _ = send(profile, &Request::Wake);
                Ok(Self::Secondary)
            }
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}

fn read_request(stream: &mut UnixStream) -> Option<Request> {
    let mut message = Vec::new();
    stream.read_to_end(&mut message).ok()?;
    if message == LEGACY_WAKE {
        return Some(Request::Wake);
    }
    serde_json::from_slice(&message).ok()
}

impl PrimaryInstance {
    pub fn serve(&mut self, handler: impl Fn(Request) -> Reply + Send + 'static) {
        let Some(listener) = self.listener.take() else {
            return;
        };
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let reply = match read_request(&mut stream) {
                    Some(request) => handler(request),
                    None => Reply::Failed {
                        message: "unknown request".to_owned(),
                    },
                };
                if let Ok(bytes) = serde_json::to_vec(&reply) {
                    let _ = stream.write_all(&bytes);
                }
            }
        });
    }

    pub fn on_wake(&mut self, callback: impl Fn() + Send + 'static) {
        self.serve(move |request| {
            if request == Request::Wake {
                callback();
            }
            Reply::Done
        });
    }
}

impl Drop for PrimaryInstance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
    }
}

pub fn send(profile: &Profile, request: &Request) -> Result<Option<Reply>, InstanceError> {
    let mut stream = match UnixStream::connect(socket_path(profile)) {
        Ok(stream) => stream,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error.into()),
    };
    stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
    let bytes =
        serde_json::to_vec(request).map_err(|error| InstanceError::Reply(error.to_string()))?;
    stream.write_all(&bytes)?;
    stream.shutdown(Shutdown::Write)?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply)?;
    serde_json::from_slice(&reply)
        .map(Some)
        .map_err(|error| InstanceError::Reply(error.to_string()))
}
