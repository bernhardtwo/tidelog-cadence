use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let command = std::env::args().nth(1).unwrap_or_default();
    let result = match command.as_str() {
        "check-text" => check_text(&root),
        _ => Err("usage: cargo xtask check-text".to_owned()),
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

fn check_text(root: &std::path::Path) -> Result<String, String> {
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
