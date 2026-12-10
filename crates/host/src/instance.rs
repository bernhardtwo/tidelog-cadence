use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread;

use crate::Profile;

const LOCK_FILE: &str = "instance.lock";
const SOCKET_FILE: &str = "instance.sock";
const WAKE: &[u8] = b"wake";

#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    #[error("could not claim the profile: {0}")]
    Io(#[from] io::Error),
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

impl Instance {
    pub fn acquire(profile: &Profile) -> Result<Self, InstanceError> {
        let dir = profile.core_dir();
        fs::create_dir_all(&dir)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join(LOCK_FILE))?;
        let socket = dir.join(SOCKET_FILE);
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
                if let Ok(mut stream) = UnixStream::connect(&socket) {
                    stream.write_all(WAKE)?;
                }
                Ok(Self::Secondary)
            }
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}

impl PrimaryInstance {
    pub fn on_wake(&mut self, callback: impl Fn() + Send + 'static) {
        let Some(listener) = self.listener.take() else {
            return;
        };
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut message = Vec::new();
                if stream.read_to_end(&mut message).is_ok() && message == WAKE {
                    callback();
                }
            }
        });
    }
}

impl Drop for PrimaryInstance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
    }
}
