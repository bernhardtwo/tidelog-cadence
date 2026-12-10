use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

const APP_COMMANDS: &[&str] = &[
    "list_modules",
    "set_module_enabled",
    "set_module_setting",
    "app_info",
    "open_sponsors",
    "settings_get",
    "settings_save",
    "template_get",
    "template_save",
    "routine_import_pick",
    "routine_import_confirm",
    "routine_import_cancel",
    "routine_export",
    "autostart_get",
    "autostart_set",
    "day_view",
    "day_act",
];

fn main() {
    if let Err(error) = generate() {
        println!("cargo::error={error}");
        return;
    }
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS));
    if let Err(error) = tauri_build::try_build(attributes) {
        println!("cargo::error={error:#}");
    }
}

fn generate() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?);
    let modules_root = manifest_dir.join("..").join("modules");
    println!("cargo::rerun-if-changed={}", modules_root.display());
    let modules = cadence_manifest::discover(&modules_root).map_err(|e| e.to_string())?;
    let mut sources = String::new();
    let mut plugins = String::new();
    for module in &modules {
        let toml = module.dir.join("module.toml");
        println!("cargo::rerun-if-changed={}", toml.display());
        writeln!(
            sources,
            "    include_str!({:?}),",
            toml.display().to_string()
        )
        .map_err(|e| e.to_string())?;
        writeln!(
            plugins,
            "        {}::plugin(host.context({:?})?),",
            module.manifest.crate_name.replace('-', "_"),
            module.manifest.id
        )
        .map_err(|e| e.to_string())?;
    }
    let code = format!(
        "pub const MANIFEST_SOURCES: &[&str] = &[\n{sources}];\n\n\
         pub fn plugins<R: tauri::Runtime>(\n    host: &cadence_host::ModuleHost,\n) -> Result<Vec<tauri::plugin::TauriPlugin<R>>, cadence_host::HostError> {{\n    Ok(vec![\n{plugins}    ])\n}}\n"
    );
    let out = PathBuf::from(env::var("OUT_DIR").map_err(|e| e.to_string())?).join("modules.rs");
    fs::write(out, code).map_err(|e| e.to_string())
}
