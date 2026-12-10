use cadence_day::DayView;
use tauri::{AppHandle, Runtime, State};

use crate::day::{Day, DayAction, apply};

#[tauri::command]
pub fn day_view(day: State<'_, Day>) -> DayView {
    day.view()
}

#[tauri::command]
pub fn day_act<R: Runtime>(app: AppHandle<R>, day: State<'_, Day>, action: DayAction) -> DayView {
    let events = day.with(|controller| apply(controller, action));
    day.dispatch(&app, events);
    day.view()
}
