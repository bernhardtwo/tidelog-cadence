use std::fmt::{self, Debug};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use cadence_manifest::is_sidecar_name;

const GRACE: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(20);

#[derive(Debug, thiserror::Error)]
pub enum SidecarError {
    #[error("{0:?} is not a sidecar name")]
    InvalidName(String),
    #[error("the sidecar {} is not installed", .0.display())]
    NotFound(PathBuf),
    #[error("cannot find the folder of the running app: {0}")]
    NoExecutable(io::Error),
    #[error("could not start the sidecar {binary}: {source}")]
    Spawn { binary: String, source: io::Error },
}

pub struct Sidecar {
    pub stdin: Box<dyn Write + Send>,
    pub stdout: Box<dyn Read + Send>,
    pub process: SidecarProcess,
}

impl Sidecar {
    #[must_use]
    pub fn from_pipes(stdin: Box<dyn Write + Send>, stdout: Box<dyn Read + Send>) -> Self {
        Self {
            stdin,
            stdout,
            process: SidecarProcess { child: None },
        }
    }
}

impl Debug for Sidecar {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Sidecar")
            .field("process", &self.process)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub struct SidecarProcess {
    child: Option<Child>,
}

impl SidecarProcess {
    #[must_use]
    pub fn id(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }
}

fn reap(mut child: Child) {
    let start = Instant::now();
    while start.elapsed() < GRACE {
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        thread::sleep(POLL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

impl Drop for SidecarProcess {
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            thread::spawn(move || reap(child));
        }
    }
}

pub trait SidecarLauncher: Send + Sync + Debug {
    fn launch(&self, binary: &str) -> Result<Sidecar, SidecarError>;
}

#[derive(Debug, Clone, Default)]
pub struct SystemSidecars {
    dir: Option<PathBuf>,
    env: Vec<(String, String)>,
}

impl SystemSidecars {
    #[must_use]
    pub fn next_to_executable() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            dir: Some(dir.to_path_buf()),
            env: Vec::new(),
        }
    }

    #[cfg(feature = "test-support")]
    #[must_use]
    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_owned(), value.to_owned()));
        self
    }

    fn dir(&self) -> Result<PathBuf, SidecarError> {
        if let Some(dir) = &self.dir {
            return Ok(dir.clone());
        }
        let executable = std::env::current_exe().map_err(SidecarError::NoExecutable)?;
        executable.parent().map(Path::to_path_buf).ok_or_else(|| {
            SidecarError::NoExecutable(io::Error::other("the executable has no folder"))
        })
    }
}

impl SidecarLauncher for SystemSidecars {
    fn launch(&self, binary: &str) -> Result<Sidecar, SidecarError> {
        if !is_sidecar_name(binary) {
            return Err(SidecarError::InvalidName(binary.to_owned()));
        }
        let path = self
            .dir()?
            .join(format!("{binary}{}", std::env::consts::EXE_SUFFIX));
        if !path.is_file() {
            return Err(SidecarError::NotFound(path));
        }
        let spawn = |source| SidecarError::Spawn {
            binary: binary.to_owned(),
            source,
        };
        let mut child = Command::new(&path)
            .envs(self.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(spawn)?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(spawn(io::Error::other("the sidecar has no pipes")));
        };
        Ok(Sidecar {
            stdin: Box::new(stdin),
            stdout: Box::new(stdout),
            process: SidecarProcess { child: Some(child) },
        })
    }
}

#[cfg(feature = "test-support")]
#[derive(Debug, Default)]
pub struct RecordingSidecars {
    launched: std::sync::Mutex<Vec<String>>,
}

#[cfg(feature = "test-support")]
impl RecordingSidecars {
    #[must_use]
    pub fn launched(&self) -> Vec<String> {
        self.launched
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

#[cfg(feature = "test-support")]
impl SidecarLauncher for RecordingSidecars {
    fn launch(&self, binary: &str) -> Result<Sidecar, SidecarError> {
        self.launched
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(binary.to_owned());
        let (reader, writer) = io::pipe().map_err(|source| SidecarError::Spawn {
            binary: binary.to_owned(),
            source,
        })?;
        Ok(Sidecar::from_pipes(Box::new(writer), Box::new(reader)))
    }
}
