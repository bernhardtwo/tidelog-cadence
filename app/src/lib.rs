mod core_commands;
pub mod day;
mod day_commands;
pub mod documents;
mod error;
mod modules;
pub mod platform;
mod platform_commands;

use cadence_host::{ModuleHost, Profile};
use cadence_manifest::ModuleManifest;
use documents::Documents;
use platform::Platform;
use tauri::{AppHandle, Manager, Runtime};

pub use error::AppError;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/modules.rs"));
}

pub fn manifests() -> Result<Vec<ModuleManifest>, AppError> {
    generated::MANIFEST_SOURCES
        .iter()
        .map(|source| {
            cadence_manifest::parse(std::path::Path::new("module.toml"), source)
                .map_err(AppError::from)
        })
        .collect()
}

pub fn builder<R: Runtime>(
    builder: tauri::Builder<R>,
    profile: Profile,
    platform: impl FnOnce(&AppHandle<R>) -> Platform + Send + 'static,
) -> Result<tauri::Builder<R>, AppError> {
    let documents = Documents::new(&profile);
    let day = day::Day::new(&profile, &documents);
    let host = ModuleHost::new(profile, manifests()?);
    let mut builder = builder.invoke_handler(tauri::generate_handler![
        modules::list_modules,
        modules::set_module_enabled,
        modules::set_module_setting,
        core_commands::app_info,
        core_commands::settings_get,
        core_commands::settings_save,
        core_commands::template_get,
        core_commands::template_save,
        platform_commands::autostart_get,
        platform_commands::autostart_set,
        day_commands::day_view,
        day_commands::day_act,
    ]);
    for plugin in generated::plugins::<R>(&host)? {
        builder = builder.plugin(plugin);
    }
    Ok(builder
        .manage(host)
        .manage(documents)
        .manage(day)
        .setup(move |app| {
            app.manage(platform(app.handle()));
            day::start_ticker(app.handle());
            app.state::<ModuleHost>().restore(app.handle())?;
            Ok(())
        }))
}

pub fn run() -> Result<(), AppError> {
    let profile = Profile::from_args(std::env::args(), Profile::default_root)?;
    let base = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::Builder::new().build());
    builder(base, profile, platform::system)?
        .run(tauri::generate_context!())
        .map_err(AppError::from)
}
