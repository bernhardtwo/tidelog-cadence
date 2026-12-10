#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use cadence_core::phase::PhaseKind;
use cadence_core::planner::DayProgress;
use cadence_core::progress_json::parse_progress;
use cadence_core::time::Minutes;
use cadence_day::{
    BlockStateName, DayController, DayEvent, FileProgressStore, MemoryProgressStore, ProgressStore,
};
use common::{
    Harness, MONDAY, TUESDAY, TestClock, day, document, flexible, instant, monday, monday_only,
    pomodoro_block, unix,
};

#[test]
fn midnight_loads_the_next_day() {
    let store = MemoryProgressStore::default();
    let mut tuesday = DayProgress::default();
    tuesday.block_mut(0).skipped = true;
    store.clone().save(TUESDAY, &tuesday).unwrap();

    let doc = document(&day(&flexible("work", 60)), &day(&flexible("french", 30)));
    let mut harness = Harness::with_store(TestClock::at(MONDAY, 21, 0, 0), store, Some(doc));
    harness.controller.start();
    harness.jump(instant(MONDAY, 23, 59, 58));
    assert_eq!(harness.controller.view().weekday, "mon");

    harness.run_until(instant(TUESDAY, 0, 0, 1));
    let view = harness.controller.view();
    assert_eq!(view.date, "2026-12-08");
    assert_eq!(view.weekday, "tue");
    assert_eq!(view.now, 0);
    assert_eq!(view.blocks.len(), 1);
    assert_eq!(view.blocks[0].name, "French");
    assert_eq!(view.blocks[0].state, BlockStateName::Skipped);
    assert_eq!(
        harness.stored(MONDAY).block(0).unwrap().actual_start,
        Some(Minutes::new(21 * 60))
    );
}

#[test]
fn a_restart_restores_the_running_session_and_its_phase() {
    let store = MemoryProgressStore::default();
    let clock = TestClock::at(MONDAY, 8, 0, 0);
    let doc = monday_only(&pomodoro_block("work", 2));
    {
        let mut first = Harness::with_store(clock.clone(), store.clone(), Some(doc.clone()));
        first.controller.start();
        first.run_until(monday(8, 26));
    }

    clock.set(monday(8, 27));
    let mut second = Harness::with_store(clock, store, Some(doc));
    let view = second.controller.view();
    let current = view.current.expect("the block still runs");
    assert!(current.running);
    let pomodoro = current.pomodoro.expect("the session is back");
    assert_eq!(pomodoro.phase, PhaseKind::ShortBreak);
    assert_eq!(pomodoro.remaining_seconds, 180);
    assert_eq!(pomodoro.index, 1);
    assert_eq!(pomodoro.done, 1);

    let events = second.run_until(monday(8, 30));
    assert!(events.contains(&DayEvent::PhaseStarted {
        index: 0,
        phase: PhaseKind::Focus,
        at: unix(monday(8, 30)),
    }));
    let phases = second.stored(MONDAY).block(0).unwrap().phases.clone();
    assert_eq!(phases.len(), 3);
    assert_eq!(phases[2].kind, PhaseKind::Focus);
    assert_eq!(phases[2].index, 1);
}

#[test]
fn the_file_store_writes_one_file_per_date() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileProgressStore::new(dir.path().join("progress"));
    let clock = TestClock::at(MONDAY, 8, 0, 0);
    let mut controller = DayController::new(
        Box::new(clock),
        Box::new(store),
        Some(monday_only(&flexible("work", 60))),
        None,
    );
    controller.start();

    let folder = dir.path().join("progress");
    let names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["2026-12-07.json".to_owned()]);
    let text = std::fs::read_to_string(folder.join("2026-12-07.json")).unwrap();
    let progress = parse_progress(&text).unwrap();
    assert_eq!(
        progress.block(0).unwrap().actual_start,
        Some(Minutes::new(480))
    );

    let reader = FileProgressStore::new(&folder);
    assert_eq!(reader.load(MONDAY).unwrap(), Some(progress));
    assert_eq!(
        reader
            .load(cadence_core::time::Date::constant(2026, 12, 9))
            .unwrap(),
        None
    );
    assert_eq!(reader.path_for(MONDAY), folder.join("2026-12-07.json"));
}

#[test]
fn a_corrupt_progress_file_is_reported_as_a_storage_error() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("2026-12-07.json"), "{ not json").unwrap();
    let controller = DayController::new(
        Box::new(TestClock::at(MONDAY, 8, 0, 0)),
        Box::new(FileProgressStore::new(dir.path())),
        Some(monday_only(&flexible("work", 60))),
        None,
    );
    let view = controller.view();
    let error = view.storage_error.expect("the corrupt file is reported");
    assert!(error.contains("2026-12-07.json"));
    assert_eq!(view.blocks[0].state, BlockStateName::Upcoming);
}

#[test]
fn a_failed_save_is_reported_as_a_storage_error() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "").unwrap();
    let mut controller = DayController::new(
        Box::new(TestClock::at(MONDAY, 8, 0, 0)),
        Box::new(FileProgressStore::new(blocker.join("progress"))),
        Some(monday_only(&flexible("work", 60))),
        None,
    );
    controller.start();
    assert!(controller.view().storage_error.is_some());
}
