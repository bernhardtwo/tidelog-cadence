use std::cell::Cell;

use tauri::RunEvent;
use tidelog_cadence_lib::startup::on_run_event;

fn shows(event: &RunEvent, start_hidden: bool) -> u32 {
    let count = Cell::new(0);
    on_run_event(event, start_hidden, || count.set(count.get() + 1));
    count.get()
}

#[test]
fn the_main_window_is_shown_once_the_event_loop_is_ready() {
    assert_eq!(shows(&RunEvent::Ready, false), 1);
}

#[test]
fn start_minimized_keeps_the_window_hidden_when_ready() {
    assert_eq!(shows(&RunEvent::Ready, true), 0);
}

#[test]
fn other_loop_events_never_show_the_window() {
    assert_eq!(shows(&RunEvent::MainEventsCleared, false), 0);
    assert_eq!(shows(&RunEvent::Exit, false), 0);
}
