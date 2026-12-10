use tauri::RunEvent;

pub fn on_run_event(event: &RunEvent, start_hidden: bool, show: impl FnOnce()) {
    match event {
        RunEvent::Ready if !start_hidden => show(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => show(),
        _ => {}
    }
}
