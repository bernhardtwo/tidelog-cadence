#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use cadence_day::{AlarmName, BlockStateName, DayEvent, PromptKind};
use common::{Harness, MONDAY, TestClock, alarms, day, document, monday, monday_only};

fn anchored_at_nine() -> Harness {
    Harness::new(
        TestClock::at(MONDAY, 8, 58, 0),
        monday_only(&common::anchored("work", "09:00", 60)),
    )
}

#[test]
fn a_block_start_alarm_opens_the_start_prompt() {
    let mut harness = anchored_at_nine();
    let events = harness.run_until(monday(9, 0));
    assert_eq!(
        events,
        vec![DayEvent::Alarm {
            alarm: AlarmName::BlockStart,
            index: Some(0),
            title: "Work".to_owned(),
            message: "Block starts now".to_owned(),
        }]
    );
    let prompt = harness.controller.view().prompt.expect("start overlay");
    assert_eq!(prompt.kind, PromptKind::BlockStart);
    assert_eq!(prompt.index, 0);
    assert_eq!((prompt.start, prompt.end), (540, 600));
    assert!(prompt.snoozable);
    assert!(!prompt.pushups);

    harness.run_until(monday(9, 1));
    assert!(harness.controller.view().prompt.is_some());

    harness.controller.start();
    assert_eq!(harness.controller.view().prompt, None);
}

#[test]
fn a_block_without_fullscreen_alarm_only_notifies() {
    let block = r#"{ "activity": "work", "kind": "anchored", "start": "09:00", "duration": 60, "fullscreenAlarm": false }"#;
    let mut harness = Harness::new(TestClock::at(MONDAY, 8, 58, 0), monday_only(block));
    let events = harness.run_until(monday(9, 0));
    assert_eq!(alarms(&events), vec![AlarmName::BlockStart]);
    assert_eq!(harness.controller.view().prompt, None);
}

#[test]
fn snooze_delays_the_reminder_without_moving_the_block() {
    let mut harness = anchored_at_nine();
    harness.run_until(monday(9, 0));
    assert!(harness.controller.can_snooze(0));
    harness.controller.snooze(0);
    let view = harness.controller.view();
    assert_eq!(view.prompt, None);
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (540, 600));

    let quiet = harness.run_until(monday(9, 4));
    assert_eq!(alarms(&quiet).len(), 0);
    let again = harness.run_until(monday(9, 5));
    assert_eq!(alarms(&again), vec![AlarmName::BlockStart]);
    let view = harness.controller.view();
    assert_eq!(
        view.prompt.map(|prompt| prompt.kind),
        Some(PromptKind::BlockStart)
    );
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (540, 600));
    assert_eq!(view.blocks[0].state, BlockStateName::Active);
}

#[test]
fn snoozes_stop_at_the_limit() {
    let mut harness = anchored_at_nine();
    harness.controller.set_max_snoozes(1);
    harness.run_until(monday(9, 0));
    harness.controller.snooze(0);
    harness.run_until(monday(9, 5));
    assert!(!harness.controller.can_snooze(0));
    let prompt = harness
        .controller
        .view()
        .prompt
        .expect("the reminder is back");
    assert!(!prompt.snoozable);

    harness.controller.snooze(0);
    assert!(harness.controller.view().prompt.is_some());
    let later = harness.run_until(monday(9, 15));
    assert_eq!(alarms(&later).len(), 0);
}

#[test]
fn the_day_no_longer_fits_warning_follows_its_setting() {
    let tight = r#"{ "dayStart": "08:00", "dayCutoff": "09:00", "blocks": [ { "activity": "work", "kind": "flexible", "duration": 60 } ] }"#;
    let mut warned = Harness::new(TestClock::at(MONDAY, 8, 0, 0), document(tight, "null"));
    assert!(!warned.controller.view().does_not_fit);
    let events = warned.run_until(monday(8, 1));
    assert_eq!(alarms(&events), vec![AlarmName::DayNoLongerFits]);
    let view = warned.controller.view();
    assert!(view.does_not_fit);
    assert_eq!(view.blocks[0].state, BlockStateName::DoesNotFit);
    assert!(warned.stored(MONDAY).day_no_longer_fits_raised);

    let mut quiet = Harness::new(TestClock::at(MONDAY, 8, 0, 0), document(tight, "null"));
    quiet.controller.set_warn_day_no_longer_fits(false);
    let events = quiet.run_until(monday(8, 1));
    assert_eq!(alarms(&events).len(), 0);
    assert!(quiet.controller.view().does_not_fit);
}

#[test]
fn a_soft_block_reminds_without_a_prompt() {
    let soft = r#"{ "activity": "reading", "kind": "soft", "start": "08:30", "duration": 30 }"#;
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 8, 29, 0),
        document(&day(soft), "null"),
    );
    let events = harness.run_until(monday(8, 30));
    assert_eq!(
        events,
        vec![DayEvent::Alarm {
            alarm: AlarmName::SoftReminder,
            index: Some(0),
            title: "Reading".to_owned(),
            message: "Whenever you are ready".to_owned(),
        }]
    );
    assert_eq!(harness.controller.view().prompt, None);
}
