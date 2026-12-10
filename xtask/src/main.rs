use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use xtask::modules;

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "check-text" => check_text(&root),
        "sync-modules" => modules::sync_modules(&root, true)
            .map(|changed| {
                if changed {
                    "app/Cargo.toml updated".to_owned()
                } else {
                    "app/Cargo.toml already in sync".to_owned()
                }
            })
            .map_err(|error| error.to_string()),
        "check-modules" => modules::sync_modules(&root, false)
            .map(|_| "module dependencies in sync".to_owned())
            .map_err(|error| error.to_string()),
        "check-permissions" => modules::check_permissions(&root)
            .map(|()| "manifests match plugin permissions".to_owned())
            .map_err(|error| error.to_string()),
        "check-deps" => modules::check_dependencies(&root)
            .map(|()| "module dependencies within the allowlist".to_owned())
            .map_err(|error| error.to_string()),
        "check-sidecars" => xtask::sidecars::check_sidecars(&root)
            .map(|()| "every module sidecar ships in the bundle".to_owned())
            .map_err(|error| error.to_string()),
        "sidecars" => xtask::sidecars::build_sidecars(&root)
            .map(|paths| {
                paths
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .map_err(|error| error.to_string()),
        _ => Err(
            "usage: cargo xtask check-text | sync-modules | check-modules | check-permissions | check-deps | check-sidecars | sidecars"
                .to_owned(),
        ),
    };
    match result {
        Ok(message) => {
            let _ = writeln!(std::io::stdout(), "{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}

fn check_text(root: &Path) -> Result<String, String> {
    let findings = xtask::text::scan_repository(root).map_err(|error| error.to_string())?;
    if findings.is_empty() {
        return Ok("text rules hold".to_owned());
    }
    Err(findings
        .iter()
        .map(|finding| {
            format!(
                "{}:{}: {}",
                finding.path.display(),
                finding.line,
                finding.rule.describe()
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}
