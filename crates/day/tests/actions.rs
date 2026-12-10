#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use cadence_day::{AlarmName, BlockStateName, DayEvent, PromptKind};
use common::{Harness, MONDAY, TestClock, alarms, anchored, flexible, monday, monday_only, unix};

fn work_then_french() -> Harness {
    Harness::new(
        TestClock::at(MONDAY, 8, 0, 0),
        monday_only(&[flexible("work", 60), flexible("french", 30)].join(",")),
    )
}

#[test]
fn start_runs_the_current_block_and_reports_it() {
    let mut harness = work_then_french();
    let events = harness.controller.start();
    assert_eq!(
        events,
        vec![DayEvent::BlockStarted {
            index: 0,
            name: "Work".to_owned(),
            at: unix(monday(8, 0)),
        }]
    );
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Active);
    let current = view.current.expect("work runs");
    assert!(current.running);
    assert!(!current.paused);
    assert_eq!(current.remaining_seconds, 3600);
    assert!(view.actions.can_pause);
    assert!(view.actions.can_finish);
    assert!(!view.actions.can_start);
    assert!(!view.actions.can_postpone);
    assert_eq!(
        harness.stored(MONDAY).block(0).unwrap().actual_start,
        Some(cadence_core::time::Minutes::new(480))
    );
}

#[test]
fn paused_time_is_not_worked() {
    let mut harness = work_then_french();
    harness.controller.start();
    harness.jump(monday(8, 10));
    let paused = harness.controller.pause();
    assert_eq!(
        paused,
        vec![DayEvent::BlockPaused {
            index: 0,
            name: "Work".to_owned(),
            at: unix(monday(8, 10)),
        }]
    );
    let view = harness.controller.view();
    assert!(view.current.as_ref().unwrap().paused);
    assert!(view.actions.can_resume);
    assert!(!view.actions.can_pause);

    harness.jump(monday(8, 25));
    let resumed = harness.controller.resume();
    assert_eq!(
        resumed,
        vec![DayEvent::BlockResumed {
            index: 0,
            name: "Work".to_owned(),
            at: unix(monday(8, 25)),
        }]
    );
    harness.jump(monday(8, 35));
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].worked_minutes, 20);
    assert_eq!(view.blocks[0].end, 555);
    assert_eq!(view.summary.done_minutes, 20);

    let finished = harness.controller.finish();
    assert_eq!(
        finished[0],
        DayEvent::BlockEnded {
            index: 0,
            name: "Work".to_owned(),
            at: unix(monday(8, 35)),
            worked_minutes: 20,
        }
    );
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Done);
    assert_eq!(view.blocks[0].worked_minutes, 20);
    assert_eq!(view.summary.done_minutes, 20);
    assert_eq!(view.current.as_ref().map(|current| current.index), Some(1));
    assert!(!view.actions.can_finish);
}

#[test]
fn a_restored_anchored_block_continues_from_now_and_its_skipped_time_is_not_worked() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 9, 0, 0),
        monday_only(&anchored("work", "09:00", 120)),
    );
    harness.controller.start();
    harness.jump(monday(9, 30));
    let skipped = harness.controller.skip();
    assert!(skipped.contains(&DayEvent::BlockEnded {
        index: 0,
        name: "Work".to_owned(),
        at: unix(monday(9, 30)),
        worked_minutes: 30,
    }));
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Skipped);
    assert_eq!(view.blocks[0].skipped_at, Some(570));
    assert!(view.blocks[0].can_restore);
    assert_eq!(view.summary.done_minutes, 0);

    harness.jump(monday(10, 0));
    let restored = harness.controller.restore(0);
    assert!(restored.contains(&DayEvent::BlockRestored {
        index: 0,
        name: "Work".to_owned(),
    }));
    harness.jump(monday(10, 30));
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Active);
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (540, 660));
    assert_eq!(view.blocks[0].skipped_at, None);
    assert!(!view.blocks[0].can_restore);
    assert!(view.current.as_ref().unwrap().running);
    assert_eq!(view.blocks[0].worked_minutes, 60);
    assert_eq!(view.summary.done_minutes, 60);
}

#[test]
fn a_restored_flexible_block_goes_back_in_the_queue() {
    let mut harness = work_then_french();
    harness.controller.skip();
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Skipped);
    assert_eq!(view.current.as_ref().map(|current| current.index), Some(1));

    harness.controller.start();
    harness.jump(monday(8, 30));
    harness.controller.finish();
    harness.controller.restore(0);
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Upcoming);
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (510, 570));
    assert!(view.blocks[0].current);
    assert_eq!(view.blocks[0].worked_minutes, 0);
}

#[test]
fn a_skipped_block_out_of_its_window_cannot_be_restored() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 9, 0, 0),
        monday_only(&anchored("work", "09:00", 60)),
    );
    harness.controller.skip();
    harness.jump(monday(10, 5));
    assert!(!harness.controller.view().blocks[0].can_restore);
    assert_eq!(harness.controller.restore(0).len(), 0);
    assert_eq!(
        harness.controller.view().blocks[0].state,
        BlockStateName::Skipped
    );
}

#[test]
fn extend_adds_minutes_to_the_current_block() {
    let mut harness = work_then_french();
    harness.controller.start();
    harness.controller.extend(10);
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].end, 550);
    assert_eq!(view.blocks[0].duration_minutes, 70);
    assert_eq!((view.blocks[1].start, view.blocks[1].end), (550, 580));
    assert!(view.actions.can_extend);
    assert_eq!(harness.stored(MONDAY).block(0).unwrap().extended.get(), 10);
}

#[test]
fn postpone_moves_a_flexible_block_to_the_end_of_the_queue() {
    let mut harness = work_then_french();
    assert!(harness.controller.view().actions.can_postpone);
    harness.controller.postpone();
    let view = harness.controller.view();
    assert_eq!((view.blocks[1].start, view.blocks[1].end), (480, 510));
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (510, 570));
    assert_eq!(view.current.as_ref().map(|current| current.index), Some(1));
    assert!(harness.stored(MONDAY).block(0).unwrap().postponed);
}

#[test]
fn an_anchored_block_cannot_be_postponed() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 8, 0, 0),
        monday_only(&anchored("work", "09:00", 60)),
    );
    assert!(!harness.controller.view().actions.can_postpone);
    harness.controller.postpone();
    assert_eq!(harness.controller.view().blocks[0].start, 540);
}

#[test]
fn a_past_anchored_block_asks_for_confirmation_until_answered() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 9, 30, 0),
        monday_only(&anchored("work", "08:00", 60)),
    );
    assert_eq!(
        harness.controller.view().blocks[0].state,
        BlockStateName::Unconfirmed
    );
    let events = harness.controller.tick();
    assert_eq!(alarms(&events), vec![AlarmName::UnconfirmedPending]);
    let prompt = harness.controller.view().prompt.expect("asks yes or no");
    assert_eq!(prompt.kind, PromptKind::Unconfirmed);
    assert_eq!(prompt.index, 0);
    assert_eq!((prompt.start, prompt.end), (480, 540));

    harness.jump(monday(9, 31));
    assert!(harness.controller.view().prompt.is_some());

    harness.controller.confirm(0, true);
    let view = harness.controller.view();
    assert_eq!(view.prompt, None);
    assert_eq!(view.blocks[0].state, BlockStateName::Done);
    assert_eq!(view.summary.done_minutes, 60);
    let stored = harness.stored(MONDAY);
    assert_eq!(stored.block(0).unwrap().confirmed, Some(true));
    assert!(stored.unconfirmed_raised.contains(&0));
}

#[test]
fn a_block_that_did_not_happen_is_skipped() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 9, 30, 0),
        monday_only(&anchored("work", "08:00", 60)),
    );
    harness.controller.tick();
    harness.controller.confirm(0, false);
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Skipped);
    assert_eq!(view.summary.done_minutes, 0);
}

#[test]
fn events_serialize_with_a_snake_case_kind_tag() {
    let event = DayEvent::BlockEnded {
        index: 2,
        name: "Work".to_owned(),
        at: 100,
        worked_minutes: 20,
    };
    assert_eq!(
        serde_json::to_value(&event).unwrap(),
        serde_json::json!({
            "kind": "block_ended", "index": 2, "name": "Work", "at": 100, "worked_minutes": 20
        })
    );
    let alarm = DayEvent::Alarm {
        alarm: AlarmName::PomodoroFocusEnd,
        index: Some(0),
        title: "Focus done".to_owned(),
        message: "Take a break".to_owned(),
    };
    assert_eq!(
        serde_json::to_value(&alarm).unwrap(),
        serde_json::json!({
            "kind": "alarm", "alarm": "pomodoro_focus_end", "index": 0,
            "title": "Focus done", "message": "Take a break"
        })
    );
    let prompt = DayEvent::PushupPrompt { index: 1, set: 0 };
    assert_eq!(
        serde_json::to_value(&prompt).unwrap(),
        serde_json::json!({ "kind": "pushup_prompt", "index": 1, "set": 0 })
    );
}
