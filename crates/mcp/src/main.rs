use std::fmt::Display;
use std::io::Write as _;
use std::process::ExitCode;

use cadence_mcp::CadenceServer;
use cadence_profile::Profile;
use rmcp::ServiceExt as _;

fn fail(error: impl Display) -> ExitCode {
    let _ = writeln!(std::io::stderr(), "cadence-mcp: {error}");
    ExitCode::FAILURE
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let profile = match Profile::from_args(std::env::args(), Profile::default_root) {
        Ok(profile) => profile,
        Err(error) => return fail(error),
    };
    let service = match CadenceServer::new(profile)
        .serve(rmcp::transport::stdio())
        .await
    {
        Ok(service) => service,
        Err(error) => return fail(error),
    };
    match service.waiting().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => fail(error),
    }
}
