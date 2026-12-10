use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const COMPATIBLE_LICENSES: [&str; 8] = [
    "MPL-2.0",
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "0BSD",
];

#[derive(Debug, thiserror::Error)]
pub enum ManifestError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid manifest {path}: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("manifest {path} declares id {declared} but lives in folder {folder}")]
    IdMismatch {
        path: PathBuf,
        declared: String,
        folder: String,
    },
    #[error("module id {0} must match [a-z][a-z0-9_]*")]
    InvalidId(String),
    #[error("module {id} declares invalid network host {host}")]
    InvalidHost { id: String, host: String },
    #[error("module {id}: {reason}")]
    Invalid { id: String, reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Linux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Microphone,
    Sidecar,
    Files,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Toggle(bool),
    Number(i64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SettingKind {
    Text,
    Toggle,
    Number { min: i64, max: i64 },
    Choice { options: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Setting {
    pub key: String,
    pub label: String,
    #[serde(flatten)]
    pub kind: SettingKind,
    pub default: SettingValue,
}

impl Setting {
    #[must_use]
    pub fn accepts(&self, value: &SettingValue) -> bool {
        match (&self.kind, value) {
            (SettingKind::Text, SettingValue::Text(_))
            | (SettingKind::Toggle, SettingValue::Toggle(_)) => true,
            (SettingKind::Number { min, max }, SettingValue::Number(number)) => {
                (*min..=*max).contains(number)
            }
            (SettingKind::Choice { options }, SettingValue::Text(text)) => options.contains(text),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawKind {
    Text,
    Toggle,
    Number,
    Choice,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSetting {
    key: String,
    label: String,
    kind: RawKind,
    default: SettingValue,
    min: Option<i64>,
    max: Option<i64>,
    options: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    id: String,
    title: String,
    version: String,
    author: String,
    license: String,
    #[serde(rename = "crate")]
    crate_name: String,
    route: String,
    #[serde(default)]
    shortcut: Option<String>,
    platforms: Vec<Platform>,
    #[serde(default)]
    commands: Vec<String>,
    #[serde(default)]
    network: Vec<String>,
    #[serde(default)]
    permissions: Vec<Permission>,
    #[serde(default)]
    sidecar: Option<String>,
    #[serde(default)]
    settings: Vec<RawSetting>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModuleManifest {
    pub id: String,
    pub title: String,
    pub version: String,
    pub author: String,
    pub license: String,
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub route: String,
    pub shortcut: Option<String>,
    pub platforms: Vec<Platform>,
    pub commands: Vec<String>,
    pub network: Vec<String>,
    pub permissions: Vec<Permission>,
    pub sidecar: Option<String>,
    pub settings: Vec<Setting>,
}

impl ModuleManifest {
    #[must_use]
    pub fn default_settings(&self) -> BTreeMap<String, SettingValue> {
        self.settings
            .iter()
            .map(|setting| (setting.key.clone(), setting.default.clone()))
            .collect()
    }

    #[must_use]
    pub fn setting(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|setting| setting.key == key)
    }

    #[must_use]
    pub fn has_permission(&self, permission: Permission) -> bool {
        self.permissions.contains(&permission)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredModule {
    pub dir: PathBuf,
    pub manifest: ModuleManifest,
}

impl DiscoveredModule {
    #[must_use]
    pub fn crate_dir(&self) -> PathBuf {
        self.dir.join("crate")
    }

    #[must_use]
    pub fn ui_entry(&self) -> PathBuf {
        self.dir.join("ui").join("index.tsx")
    }
}

pub fn parse(path: &Path, text: &str) -> Result<ModuleManifest, ManifestError> {
    let raw: RawManifest = toml::from_str(text).map_err(|source| ManifestError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    validate(raw)
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn validate_id(id: &str) -> Result<(), ManifestError> {
    if is_identifier(id) {
        Ok(())
    } else {
        Err(ManifestError::InvalidId(id.to_owned()))
    }
}

fn valid_host(host: &str) -> bool {
    host.split('.').count() >= 2
        && host.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

fn valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

fn valid_license(license: &str) -> bool {
    license
        .split(" OR ")
        .all(|part| COMPATIBLE_LICENSES.contains(&part.trim()))
}

fn has_duplicates<T: Ord>(items: impl IntoIterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    items.into_iter().any(|item| !seen.insert(item))
}

#[must_use]
pub fn is_sidecar_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_shortcut(shortcut: &str) -> bool {
    shortcut.strip_prefix("mod+").is_some_and(|key| {
        key.len() == 1
            && key
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    })
}

fn validate(raw: RawManifest) -> Result<ModuleManifest, ManifestError> {
    validate_id(&raw.id)?;
    let id = raw.id.clone();
    let invalid = |reason: String| ManifestError::Invalid {
        id: id.clone(),
        reason,
    };
    for host in &raw.network {
        if !valid_host(host) {
            return Err(ManifestError::InvalidHost {
                id: raw.id.clone(),
                host: host.clone(),
            });
        }
    }
    let expected_route = format!("/{}", raw.id);
    if raw.route != expected_route {
        return Err(invalid(format!("route must be {expected_route}")));
    }
    if let Some(shortcut) = &raw.shortcut
        && !is_shortcut(shortcut)
    {
        return Err(invalid(format!(
            "shortcut {shortcut} must be mod+ and one lowercase letter or digit"
        )));
    }
    let expected_crate = format!("cadence-module-{}", raw.id.replace('_', "-"));
    if raw.crate_name != expected_crate {
        return Err(invalid(format!("crate must be {expected_crate}")));
    }
    if raw.title.trim().is_empty() || raw.author.trim().is_empty() {
        return Err(invalid("title and author must not be empty".to_owned()));
    }
    if !valid_version(&raw.version) {
        return Err(invalid(format!(
            "version {} is not MAJOR.MINOR.PATCH",
            raw.version
        )));
    }
    if !valid_license(&raw.license) {
        return Err(invalid(format!(
            "license {} is not compatible with MPL-2.0",
            raw.license
        )));
    }
    if raw.platforms.is_empty() || has_duplicates(&raw.platforms) {
        return Err(invalid("platforms must list each platform once".to_owned()));
    }
    if has_duplicates(&raw.permissions) || has_duplicates(&raw.network) {
        return Err(invalid(
            "permissions and network hosts must be unique".to_owned(),
        ));
    }
    match (raw.permissions.contains(&Permission::Sidecar), &raw.sidecar) {
        (true, Some(name)) if !is_sidecar_name(name) => {
            return Err(invalid(format!(
                "sidecar {name} must match [a-z][a-z0-9-]*"
            )));
        }
        (true, None) => {
            return Err(invalid(
                "the sidecar permission needs a sidecar binary name".to_owned(),
            ));
        }
        (false, Some(_)) => {
            return Err(invalid("a sidecar needs the sidecar permission".to_owned()));
        }
        _ => {}
    }
    if raw.commands.iter().any(|command| !is_identifier(command)) || has_duplicates(&raw.commands) {
        return Err(invalid(
            "commands must be unique snake_case names".to_owned(),
        ));
    }
    let settings = raw
        .settings
        .into_iter()
        .map(setting)
        .collect::<Result<Vec<_>, _>>()
        .map_err(&invalid)?;
    if has_duplicates(settings.iter().map(|setting| &setting.key)) {
        return Err(invalid("setting keys must be unique".to_owned()));
    }
    Ok(ModuleManifest {
        id: raw.id,
        title: raw.title,
        version: raw.version,
        author: raw.author,
        license: raw.license,
        crate_name: raw.crate_name,
        route: raw.route,
        shortcut: raw.shortcut,
        platforms: raw.platforms,
        commands: raw.commands,
        network: raw.network,
        permissions: raw.permissions,
        sidecar: raw.sidecar,
        settings,
    })
}

fn setting(raw: RawSetting) -> Result<Setting, String> {
    if !is_identifier(&raw.key) {
        return Err(format!("setting key {} must be snake_case", raw.key));
    }
    let kind = match (raw.kind, raw.min, raw.max, raw.options) {
        (RawKind::Text, None, None, None) => SettingKind::Text,
        (RawKind::Toggle, None, None, None) => SettingKind::Toggle,
        (RawKind::Number, Some(min), Some(max), None) if min <= max => {
            SettingKind::Number { min, max }
        }
        (RawKind::Choice, None, None, Some(options))
            if !options.is_empty() && !has_duplicates(&options) =>
        {
            SettingKind::Choice { options }
        }
        _ => return Err(format!("setting {} has an invalid shape", raw.key)),
    };
    let setting = Setting {
        key: raw.key,
        label: raw.label,
        kind,
        default: raw.default,
    };
    if setting.accepts(&setting.default) {
        Ok(setting)
    } else {
        Err(format!(
            "setting {} has a default of the wrong kind",
            setting.key
        ))
    }
}

pub fn discover(modules_root: &Path) -> Result<Vec<DiscoveredModule>, ManifestError> {
    let read_error = |source| ManifestError::Read {
        path: modules_root.to_path_buf(),
        source,
    };
    let mut found = Vec::new();
    for entry in fs::read_dir(modules_root).map_err(read_error)? {
        let dir = entry.map_err(read_error)?.path();
        let path = dir.join("module.toml");
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|source| ManifestError::Read {
            path: path.clone(),
            source,
        })?;
        let manifest = parse(&path, &text)?;
        let folder = dir
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        if folder != manifest.id {
            return Err(ManifestError::IdMismatch {
                path,
                declared: manifest.id,
                folder,
            });
        }
        found.push(DiscoveredModule { dir, manifest });
    }
    found.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    Ok(found)
}
