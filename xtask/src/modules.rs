use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use cadence_manifest::{DiscoveredModule, ManifestError, discover};
use serde::Deserialize;

pub const BEGIN: &str = "# xtask:modules:begin";
pub const END: &str = "# xtask:modules:end";

pub const MODULE_DEPENDENCIES: &[&str] = &[
    "cadence-host",
    "cadence-manifest",
    "serde",
    "serde_json",
    "tauri",
    "thiserror",
];
pub const MODULE_BUILD_DEPENDENCIES: &[&str] = &["tauri-plugin"];
pub const MODULE_DEV_DEPENDENCIES: &[&str] =
    &["cadence-host", "serde_json", "tauri", "tempfile", "tokio"];
pub const CLIPPY_CONFIG_ALLOWLIST: &[&str] = &["modules/terminal/host"];
const CLIPPY_CONFIG_NAMES: [&str; 2] = ["clippy.toml", ".clippy.toml"];
const SKIPPED_DIRS: [&str; 4] = ["node_modules", "target", "dist", ".git"];

pub const MODULE_EXTRA_DEPENDENCIES: &[(&str, &[&str])] = &[
    ("french", &["cadence-module-study"]),
    ("spotify", &["base64", "getrandom", "sha2"]),
    ("study", &["rusqlite"]),
    ("terminal", &["cadence-terminal-protocol"]),
];

#[derive(Debug, thiserror::Error)]
pub enum XtaskError {
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("io error on {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path} has no {BEGIN} / {END} block")]
    MissingMarkers { path: PathBuf },
    #[error("{path}: {source}")]
    Toml {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("app/Cargo.toml module dependencies are stale, run `cargo xtask sync-modules`")]
    Stale,
    #[error("module checks failed:\n{0}")]
    Report(String),
    #[error("{path}: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("rustc -vV did not name the host triple")]
    NoHostTriple,
    #[error("{command} failed")]
    Command { command: String },
}

pub(crate) fn read(path: &Path) -> Result<String, XtaskError> {
    fs::read_to_string(path).map_err(|source| XtaskError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn parse_toml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, XtaskError> {
    toml::from_str(&read(path)?).map_err(|source| XtaskError::Toml {
        path: path.to_path_buf(),
        source,
    })
}

pub(crate) fn modules(root: &Path) -> Result<Vec<DiscoveredModule>, XtaskError> {
    let dir = root.join("modules");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    Ok(discover(&dir)?)
}

pub(crate) fn finish(report: &[String]) -> Result<(), XtaskError> {
    if report.is_empty() {
        Ok(())
    } else {
        Err(XtaskError::Report(report.join("\n")))
    }
}

#[must_use]
pub fn dependency_block(modules: &[DiscoveredModule]) -> String {
    let mut out = String::new();
    for module in modules {
        let _ = writeln!(
            out,
            "{} = {{ path = \"../modules/{}/crate\" }}",
            module.manifest.crate_name, module.manifest.id
        );
    }
    out
}

pub fn render_app_manifest(current: &str, block: &str, path: &Path) -> Result<String, XtaskError> {
    let missing = || XtaskError::MissingMarkers {
        path: path.to_path_buf(),
    };
    let start = current.find(BEGIN).ok_or_else(missing)?;
    let end = current.find(END).ok_or_else(missing)?;
    let head = &current[..start + BEGIN.len()];
    let tail = &current[end..];
    Ok(format!("{head}\n{block}{tail}"))
}

pub fn sync_modules(root: &Path, write: bool) -> Result<bool, XtaskError> {
    let modules = modules(root)?;
    let path = root.join("app").join("Cargo.toml");
    let current = read(&path)?;
    let next = render_app_manifest(&current, &dependency_block(&modules), &path)?;
    if next == current {
        return Ok(false);
    }
    if !write {
        return Err(XtaskError::Stale);
    }
    fs::write(&path, next).map_err(|source| XtaskError::Io { path, source })?;
    Ok(true)
}

#[derive(Debug, Deserialize)]
struct PermissionFile {
    default: Option<DefaultSet>,
    #[serde(default)]
    permission: Vec<toml::Value>,
    #[serde(default)]
    set: Vec<toml::Value>,
}

#[derive(Debug, Deserialize)]
struct DefaultSet {
    permissions: Vec<String>,
}

fn stems(dir: &Path) -> Result<BTreeSet<String>, XtaskError> {
    let mut out = BTreeSet::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    let io = |source| XtaskError::Io {
        path: dir.to_path_buf(),
        source,
    };
    for entry in fs::read_dir(dir).map_err(io)? {
        let path = entry.map_err(io)?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "toml")
            && let Some(stem) = path.file_stem()
        {
            out.insert(stem.to_string_lossy().into_owned());
        }
    }
    Ok(out)
}

fn handler_commands(source: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = source;
    while let Some(start) = rest.find("generate_handler![") {
        let after = &rest[start + "generate_handler![".len()..];
        let Some(end) = after.find(']') else { break };
        for name in after[..end].split(',') {
            let name = name.trim();
            if !name.is_empty() {
                out.insert(name.rsplit("::").next().unwrap_or(name).to_owned());
            }
        }
        rest = &after[end..];
    }
    out
}

fn diff(
    label: &str,
    expected: &BTreeSet<String>,
    actual: &BTreeSet<String>,
    report: &mut Vec<String>,
) {
    let missing: Vec<_> = expected.difference(actual).cloned().collect();
    let extra: Vec<_> = actual.difference(expected).cloned().collect();
    if !missing.is_empty() || !extra.is_empty() {
        report.push(format!(
            "  {label}: missing {missing:?}, undeclared {extra:?}"
        ));
    }
}

pub fn check_module_permissions(module: &DiscoveredModule) -> Result<Vec<String>, XtaskError> {
    let id = &module.manifest.id;
    let crate_dir = module.crate_dir();
    let permissions = crate_dir.join("permissions");
    let declared: BTreeSet<String> = module.manifest.commands.iter().cloned().collect();
    let mut report = Vec::new();

    let generated = stems(&permissions.join("autogenerated").join("commands"))?;
    diff(
        &format!("{id} build.rs COMMANDS"),
        &declared,
        &generated,
        &mut report,
    );

    let handlers = handler_commands(&read(&crate_dir.join("src").join("lib.rs"))?);
    diff(
        &format!("{id} generate_handler!"),
        &declared,
        &handlers,
        &mut report,
    );

    let parsed: PermissionFile = parse_toml(&permissions.join("default.toml"))?;
    let expected_default: BTreeSet<String> = declared
        .iter()
        .map(|command| format!("allow-{}", command.replace('_', "-")))
        .collect();
    let actual_default: BTreeSet<String> = parsed
        .default
        .map_or_else(BTreeSet::new, |set| set.permissions.into_iter().collect());
    diff(
        &format!("{id} default permission set"),
        &expected_default,
        &actual_default,
        &mut report,
    );
    if !parsed.permission.is_empty() || !parsed.set.is_empty() {
        report.push(format!(
            "  {id} default.toml defines extra permissions or sets"
        ));
    }

    let allowed_files: BTreeSet<String> = BTreeSet::from(["default".to_owned()]);
    diff(
        &format!("{id} permission files"),
        &allowed_files,
        &stems(&permissions)?,
        &mut report,
    );
    Ok(report)
}

pub fn check_permissions(root: &Path) -> Result<(), XtaskError> {
    let mut report = Vec::new();
    for module in modules(root)? {
        report.extend(check_module_permissions(&module)?);
    }
    finish(&report)
}

fn table<'a>(manifest: &'a toml::Table, key: &str) -> Option<&'a toml::Table> {
    manifest.get(key).and_then(toml::Value::as_table)
}

fn outside(manifest: &toml::Table, key: &str, allowed: &BTreeSet<&str>) -> Vec<String> {
    table(manifest, key).map_or_else(Vec::new, |deps| {
        deps.keys()
            .filter(|name| !allowed.contains(name.as_str()))
            .cloned()
            .collect()
    })
}

fn enables_test_support(manifest: &toml::Table) -> bool {
    table(manifest, "dependencies")
        .and_then(|deps| deps.get("cadence-host"))
        .and_then(toml::Value::as_table)
        .and_then(|spec| spec.get("features"))
        .and_then(toml::Value::as_array)
        .is_some_and(|features| {
            features
                .iter()
                .any(|feature| feature.as_str() == Some("test-support"))
        })
}

pub fn check_module_dependencies(module: &DiscoveredModule) -> Result<Vec<String>, XtaskError> {
    let id = module.manifest.id.as_str();
    let manifest: toml::Table = parse_toml(&module.crate_dir().join("Cargo.toml"))?;
    let extras = MODULE_EXTRA_DEPENDENCIES
        .iter()
        .find(|(module_id, _)| *module_id == id)
        .map_or(&[][..], |(_, extras)| *extras);
    let allowed: BTreeSet<&str> = MODULE_DEPENDENCIES.iter().chain(extras).copied().collect();
    let build: BTreeSet<&str> = MODULE_BUILD_DEPENDENCIES.iter().copied().collect();
    let dev: BTreeSet<&str> = MODULE_DEV_DEPENDENCIES
        .iter()
        .chain(MODULE_DEPENDENCIES)
        .chain(extras)
        .copied()
        .collect();
    let mut report = Vec::new();
    for (key, allowed) in [
        ("dependencies", &allowed),
        ("build-dependencies", &build),
        ("dev-dependencies", &dev),
    ] {
        let extra = outside(&manifest, key, allowed);
        if !extra.is_empty() {
            report.push(format!(
                "  {id} {key} outside the module allowlist: {extra:?}"
            ));
        }
    }
    if manifest.contains_key("target") {
        report.push(format!("  {id} declares target specific dependencies"));
    }
    if enables_test_support(&manifest) {
        report.push(format!(
            "  {id} enables cadence-host/test-support outside dev-dependencies"
        ));
    }
    Ok(report)
}

fn clippy_configs(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), XtaskError> {
    let entries = fs::read_dir(dir).map_err(|source| XtaskError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| XtaskError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if !SKIPPED_DIRS.contains(&name.as_ref()) {
                clippy_configs(&path, found)?;
            }
        } else if CLIPPY_CONFIG_NAMES.contains(&name.as_ref()) {
            found.push(path);
        }
    }
    Ok(())
}

pub fn check_clippy_configs(root: &Path) -> Result<Vec<String>, XtaskError> {
    let dir = root.join("modules");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    clippy_configs(&dir, &mut found)?;
    found.sort();
    Ok(found
        .iter()
        .filter_map(|path| {
            let relative = path.strip_prefix(root).unwrap_or(path);
            let parent = relative.parent().unwrap_or(relative);
            let shared = relative == Path::new("modules/clippy.toml");
            let listed = path.file_name().is_some_and(|name| name == "clippy.toml")
                && CLIPPY_CONFIG_ALLOWLIST
                    .iter()
                    .any(|allowed| parent == Path::new(allowed));
            (!shared && !listed).then(|| {
                format!(
                    "  {} is not allowed; modules use modules/clippy.toml and only the crates in CLIPPY_CONFIG_ALLOWLIST may have their own",
                    relative.display()
                )
            })
        })
        .collect())
}

pub fn check_dependencies(root: &Path) -> Result<(), XtaskError> {
    let mut report = Vec::new();
    for module in modules(root)? {
        report.extend(check_module_dependencies(&module)?);
    }
    report.extend(check_clippy_configs(root)?);
    finish(&report)
}
