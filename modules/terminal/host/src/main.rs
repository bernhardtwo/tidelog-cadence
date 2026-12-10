use std::io::{self, BufReader};
use std::process::ExitCode;

use cadence_terminal_host::session::run;

fn main() -> ExitCode {
    match run(Box::new(BufReader::new(io::stdin())), io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
