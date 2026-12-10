use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::modules::{XtaskError, finish, modules, read};

pub const BUNDLE_CONFIG: &str = "app/tauri.bundle.conf.json";
const PREFIX: &str = "binaries/";

#[derive(Deserialize)]
struct BundleConfig {
    bundle: Bundle,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bundle {
    #[serde(default)]
    external_bin: Vec<String>,
}

pub fn bundled_sidecars(root: &Path) -> Result<Vec<String>, XtaskError> {
    let path = root.join(BUNDLE_CONFIG);
    let config: BundleConfig =
        serde_json::from_str(&read(&path)?).map_err(|source| XtaskError::Json {
            path: path.clone(),
            source,
        })?;
    Ok(config
        .bundle
        .external_bin
        .iter()
        .map(|entry| entry.strip_prefix(PREFIX).unwrap_or(entry).to_owned())
        .collect())
}

pub fn check_sidecars(root: &Path) -> Result<(), XtaskError> {
    let bundled = bundled_sidecars(root)?;
    let report: Vec<String> = modules(root)?
        .iter()
        .filter_map(|module| {
            let id = &module.manifest.id;
            module
                .manifest
                .sidecar
                .as_ref()
                .filter(|name| !bundled.contains(name))
                .map(|name| {
                    format!("  {id} needs the sidecar {name}, which {BUNDLE_CONFIG} does not ship")
                })
        })
        .collect();
    finish(&report)
}

#[must_use]
pub fn sidecar_file_name(name: &str, triple: &str) -> String {
    format!("{name}-{triple}")
}

pub fn host_triple(rustc_version: &str) -> Result<String, XtaskError> {
    rustc_version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(|triple| triple.trim().to_owned())
        .ok_or(XtaskError::NoHostTriple)
}

fn run(command: &mut Command) -> Result<Vec<u8>, XtaskError> {
    let described = format!("{command:?}");
    let output = command.output().map_err(|source| XtaskError::Io {
        path: PathBuf::from(&described),
        source,
    })?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(XtaskError::Command { command: described })
    }
}

pub fn build_sidecars(root: &Path) -> Result<Vec<PathBuf>, XtaskError> {
    let triple = host_triple(&String::from_utf8_lossy(&run(
        Command::new("rustc").arg("-vV")
    )?))?;
    let names = bundled_sidecars(root)?;
    let mut build = Command::new("cargo");
    build
        .current_dir(root)
        .args(["build", "--release", "--locked"]);
    for name in &names {
        build.args(["--bin", name]);
    }
    run(&mut build)?;
    let target = root.join("app/binaries");
    fs::create_dir_all(&target).map_err(|source| XtaskError::Io {
        path: target.clone(),
        source,
    })?;
    names
        .iter()
        .map(|name| {
            let from = root.join("target/release").join(name);
            let to = target.join(sidecar_file_name(name, &triple));
            fs::copy(&from, &to).map_err(|source| XtaskError::Io { path: from, source })?;
            Ok(to)
        })
        .collect()
}
