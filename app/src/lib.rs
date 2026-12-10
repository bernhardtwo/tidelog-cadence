mod error;
mod modules;

use cadence_host::{ModuleHost, Profile};
use cadence_manifest::ModuleManifest;
use tauri::{Manager, Runtime};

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
) -> Result<tauri::Builder<R>, AppError> {
    let host = ModuleHost::new(profile, manifests()?);
    let mut builder = builder.invoke_handler(tauri::generate_handler![
        modules::list_modules,
        modules::set_module_enabled,
        modules::set_module_setting,
    ]);
    for plugin in generated::plugins::<R>(&host)? {
        builder = builder.plugin(plugin);
    }
    Ok(builder.manage(host).setup(|app| {
        app.state::<ModuleHost>().restore(app.handle())?;
        Ok(())
    }))
}

pub fn run() -> Result<(), AppError> {
    let profile = Profile::from_args(std::env::args(), Profile::default_root)?;
    builder(tauri::Builder::default(), profile)?
        .run(tauri::generate_context!())
        .map_err(AppError::from)
}
