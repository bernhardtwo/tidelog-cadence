use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use cadence_terminal_protocol::{Event, ProtocolError, Request, decode_request, encode};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};

use crate::environment::{
    EnvironmentOptions, LoginAccount, Variables, child_environment, login_defaults,
};

pub const SHELL_OVERRIDE: &str = "TIDELOG_TERMINAL_SHELL";
const DRAIN: Duration = Duration::from_millis(300);
const CHUNK: usize = 16 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("the first message must open the session")]
    NotOpened,
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    #[error("terminal host io error: {0}")]
    Io(#[from] io::Error),
    #[error("could not start the shell: {0}")]
    Pty(String),
}

enum Outgoing {
    Output(Vec<u8>),
    ReaderDone,
    Exited(Option<i32>),
    Error(String),
}

fn pty_error(error: impl std::fmt::Display) -> SessionError {
    SessionError::Pty(error.to_string())
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        rows: rows.max(1),
        cols: cols.max(1),
        pixel_width: 0,
        pixel_height: 0,
    }
}

fn inherited() -> Variables {
    std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}

fn account(inherited: &[(String, String)]) -> LoginAccount {
    let user = nix::unistd::User::from_uid(nix::unistd::Uid::current())
        .ok()
        .flatten();
    let mut account = user.map_or_else(LoginAccount::default, |user| LoginAccount {
        name: user.name,
        home: user.dir.to_string_lossy().into_owned(),
        shell: user.shell.to_string_lossy().into_owned(),
    });
    if let Some((_, shell)) = inherited
        .iter()
        .find(|(name, value)| name == SHELL_OVERRIDE && !value.is_empty())
    {
        account.shell.clone_from(shell);
    }
    account
}

fn locale() -> &'static str {
    if cfg!(target_os = "macos") {
        "en_US.UTF-8"
    } else {
        ""
    }
}

#[must_use]
pub fn shell_environment(inherited: &[(String, String)]) -> Variables {
    let overrides = login_defaults(inherited, &account(inherited), locale());
    child_environment(
        inherited,
        &EnvironmentOptions {
            term_program_version: env!("CARGO_PKG_VERSION").to_owned(),
            overrides,
        },
    )
}

fn command(environment: &[(String, String)]) -> CommandBuilder {
    let mut command = CommandBuilder::new_default_prog();
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    if let Some((_, home)) = environment.iter().find(|(name, _)| name == "HOME") {
        command.cwd(home);
    }
    command
}

fn write_event(output: &mut impl Write, event: &Event) -> Result<(), SessionError> {
    output.write_all(encode(event)?.as_bytes())?;
    output.flush()?;
    Ok(())
}

pub fn run(mut input: Box<dyn BufRead + Send>, mut output: impl Write) -> Result<(), SessionError> {
    let opened = start(&mut input);
    match opened {
        Ok((master, killer, events_rx, events_tx)) => {
            thread::spawn(move || listen(input, master, killer, &events_tx));
            pump(&events_rx, &mut output)
        }
        Err(error) => {
            write_event(
                &mut output,
                &Event::Error {
                    message: error.to_string(),
                },
            )?;
            Err(error)
        }
    }
}

type Started = (
    Box<dyn MasterPty + Send>,
    Box<dyn ChildKiller + Send + Sync>,
    Receiver<Outgoing>,
    Sender<Outgoing>,
);

fn start(input: &mut Box<dyn BufRead + Send>) -> Result<Started, SessionError> {
    let mut line = String::new();
    input.read_line(&mut line)?;
    let Request::Open { cols, rows } = decode_request(&line)? else {
        return Err(SessionError::NotOpened);
    };
    let pair = native_pty_system()
        .openpty(size(cols, rows))
        .map_err(pty_error)?;
    let mut child = pair
        .slave
        .spawn_command(command(&shell_environment(&inherited())))
        .map_err(pty_error)?;
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().map_err(pty_error)?;
    let killer = child.clone_killer();
    let (events_tx, events_rx) = mpsc::channel();
    let output_tx = events_tx.clone();
    thread::spawn(move || {
        let mut buffer = vec![0; CHUNK];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    if output_tx
                        .send(Outgoing::Output(buffer[..read].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
            }
        }
        let _ = output_tx.send(Outgoing::ReaderDone);
    });
    let exit_tx = events_tx.clone();
    thread::spawn(move || {
        let code = child
            .wait()
            .ok()
            .and_then(|status| i32::try_from(status.exit_code()).ok());
        let _ = exit_tx.send(Outgoing::Exited(code));
    });
    Ok((pair.master, killer, events_rx, events_tx))
}

fn listen(
    input: Box<dyn BufRead + Send>,
    master: Box<dyn MasterPty + Send>,
    mut killer: Box<dyn ChildKiller + Send + Sync>,
    events: &Sender<Outgoing>,
) {
    let writer = master.take_writer();
    let mut writer = match writer {
        Ok(writer) => writer,
        Err(error) => {
            let _ = events.send(Outgoing::Error(error.to_string()));
            let _ = killer.kill();
            return;
        }
    };
    for line in input.lines() {
        let Ok(line) = line else { break };
        let handled = handle(&line, master.as_ref(), &mut writer, killer.as_mut());
        if let Err(error) = handled {
            let _ = events.send(Outgoing::Error(error.to_string()));
        }
    }
    let _ = killer.kill();
}

fn handle(
    line: &str,
    master: &dyn MasterPty,
    writer: &mut Box<dyn Write + Send>,
    killer: &mut dyn ChildKiller,
) -> Result<(), SessionError> {
    match decode_request(line)? {
        request @ Request::Input { .. } => {
            writer.write_all(&request.input_bytes()?)?;
            writer.flush()?;
        }
        Request::Resize { cols, rows } => master.resize(size(cols, rows)).map_err(pty_error)?,
        Request::Close => killer.kill()?,
        Request::Open { .. } => return Err(SessionError::Pty("already open".to_owned())),
    }
    Ok(())
}

fn pump(events: &Receiver<Outgoing>, output: &mut impl Write) -> Result<(), SessionError> {
    let mut exited: Option<(Option<i32>, Instant)> = None;
    let mut reader_done = false;
    loop {
        if let Some((code, at)) = exited
            && (reader_done || at.elapsed() >= DRAIN)
        {
            return write_event(output, &Event::Exit { code });
        }
        let next = match exited {
            Some((_, at)) => events.recv_timeout(DRAIN.saturating_sub(at.elapsed())),
            None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match next {
            Ok(Outgoing::Output(bytes)) => write_event(output, &Event::output(&bytes))?,
            Ok(Outgoing::ReaderDone) => reader_done = true,
            Ok(Outgoing::Exited(code)) => exited = Some((code, Instant::now())),
            Ok(Outgoing::Error(message)) => write_event(output, &Event::Error { message })?,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                let code = exited.and_then(|(code, _)| code);
                return write_event(output, &Event::Exit { code });
            }
        }
    }
}
