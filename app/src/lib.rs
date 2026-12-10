mod core_commands;
pub mod day;
mod day_commands;
pub mod documents;
mod error;
mod modules;
pub mod platform;
mod platform_commands;
pub mod routines;
pub mod startup;
pub mod tray;

use cadence_host::{HostBackends, Instance, ModuleHost, Profile};
use cadence_manifest::ModuleManifest;
use cadence_profile::{Reply, Request};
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
    backends: HostBackends,
) -> Result<tauri::Builder<R>, AppError> {
    let documents = Documents::new(&profile);
    let day = day::Day::new(&profile, &documents);
    let opener = core_commands::CoreOpener(std::sync::Arc::clone(&backends.opener));
    let host = ModuleHost::new(profile, manifests()?, backends);
    let mut builder = builder.invoke_handler(tauri::generate_handler![
        modules::list_modules,
        modules::set_module_enabled,
        modules::set_module_setting,
        core_commands::app_info,
        core_commands::open_sponsors,
        core_commands::settings_get,
        core_commands::settings_save,
        core_commands::template_get,
        core_commands::template_save,
        routines::routine_import_pick,
        routines::routine_import_confirm,
        routines::routine_import_cancel,
        routines::routine_export,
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
        .manage(opener)
        .manage(documents)
        .manage(day)
        .manage(routines::PendingImport::default())
        .setup(move |app| {
            app.manage(platform(app.handle()));
            day::start_ticker(app.handle());
            app.state::<ModuleHost>().restore(app.handle())?;
            Ok(())
        }))
}

pub fn run() -> Result<(), AppError> {
    let profile = Profile::from_args(std::env::args(), Profile::default_root)?;
    let Instance::Primary(mut instance) = Instance::acquire(&profile)? else {
        return Ok(());
    };
    let start_hidden = Documents::new(&profile)
        .settings()
        .is_ok_and(|settings| settings.start_minimized);
    let base = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        });
    let app = builder(base, profile, platform::system, HostBackends::system())?
        .build(tauri::generate_context!())?;
    let handle = app.handle().clone();
    tray::install(&handle)?;
    instance.serve(move |request| match request {
        Request::Wake => {
            tray::show_main(&handle);
            Reply::Done
        }
        Request::ImportRoutines { routines } => routines::remote_import(&handle, &routines),
    });
    app.run(move |app, event| {
        startup::on_run_event(&event, start_hidden, || tray::show_main(app));
    });
    drop(instance);
    Ok(())
}
