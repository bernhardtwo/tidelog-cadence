use std::path::{Path, PathBuf};
use std::process::Command;

const CODE_EXTENSIONS: [&str; 5] = ["rs", "ts", "tsx", "css", "js"];
const DIRECTIVES: [&str; 3] = ["// biome-ignore", "// @ts-expect-error", "/// <reference"];
const MARKERS: [&str; 3] = ["TODO", "FIXME", "XXX"];
const EXEMPT: [&str; 1] = ["xtask/src/text.rs"];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not run git: {0}")]
    Git(#[from] std::io::Error),
    #[error("git ls-files failed: {0}")]
    GitFailed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    EmDash,
    Marker,
    Comment,
}

impl Rule {
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Rule::EmDash => "em dash",
            Rule::Marker => "work marker",
            Rule::Comment => "comment in code",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: PathBuf,
    pub line: usize,
    pub rule: Rule,
}

#[must_use]
pub fn scan(path: &Path, contents: &str) -> Vec<Finding> {
    let is_code = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| CODE_EXTENSIONS.contains(&extension));
    let mut findings = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let mut push = |rule| {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: index + 1,
                rule,
            });
        };
        if line.contains('\u{2014}') {
            push(Rule::EmDash);
        }
        if has_marker(line) {
            push(Rule::Marker);
        }
        if is_code && is_comment(line) {
            push(Rule::Comment);
        }
    }
    findings
}

fn has_marker(line: &str) -> bool {
    line.split(|character: char| !character.is_ascii_alphanumeric())
        .any(|word| MARKERS.contains(&word))
}

fn is_comment(line: &str) -> bool {
    let trimmed = line.trim_start();
    let opens = trimmed.starts_with("//") || trimmed.starts_with("/*");
    opens
        && !DIRECTIVES
            .iter()
            .any(|directive| trimmed.starts_with(directive))
}

pub fn scan_repository(root: &Path) -> Result<Vec<Finding>, Error> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(Error::GitFailed(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    let mut findings = Vec::new();
    for name in output.stdout.split(|byte| *byte == 0) {
        let Ok(name) = std::str::from_utf8(name) else {
            continue;
        };
        if name.is_empty() || is_exempt(name) {
            continue;
        }
        let Ok(contents) = std::fs::read_to_string(root.join(name)) else {
            continue;
        };
        findings.extend(scan(Path::new(name), &contents));
    }
    Ok(findings)
}

fn is_exempt(name: &str) -> bool {
    let file = name.rsplit('/').next().unwrap_or(name);
    EXEMPT.contains(&name) || file.starts_with("LICENSE")
}
