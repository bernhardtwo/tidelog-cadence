#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use cadence_core::phase::{PhaseKind, PromptAnswer};
use cadence_core::time::Seconds;
use cadence_day::{AlarmName, BlockStateName, DayEvent, PromptKind};
use common::{Harness, MONDAY, TestClock, alarms, monday, monday_only, pomodoro_block, unix};

fn second_of_day(hours: i64, minutes: i64) -> Seconds {
    Seconds::new(hours * 3600 + minutes * 60)
}

fn started_pomodoro() -> Harness {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 8, 0, 0),
        monday_only(&pomodoro_block("work", 2)),
    );
    let events = harness.controller.start();
    assert_eq!(
        events,
        vec![
            DayEvent::BlockStarted {
                index: 0,
                name: "Work".to_owned(),
                at: unix(monday(8, 0)),
            },
            DayEvent::PhaseStarted {
                index: 0,
                phase: PhaseKind::Focus,
                at: unix(monday(8, 0)),
            },
        ]
    );
    harness
}

#[test]
fn a_pomodoro_block_starts_in_focus() {
    let harness = started_pomodoro();
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].pomodoro_count, 2);
    assert_eq!((view.blocks[0].start, view.blocks[0].end), (480, 535));
    let pomodoro = view.current.unwrap().pomodoro.expect("a session runs");
    assert_eq!(pomodoro.index, 1);
    assert_eq!(pomodoro.total, 2);
    assert_eq!(pomodoro.phase, PhaseKind::Focus);
    assert_eq!(pomodoro.phase_seconds, 1500);
    assert_eq!(pomodoro.remaining_seconds, 1500);
    assert_eq!(pomodoro.done, 0);
    assert!(!pomodoro.on_break);
    assert_eq!(pomodoro.next_break_at, Some(505));
    assert!(view.actions.can_skip_phase);
}

#[test]
fn phases_progress_over_ticks_and_the_break_prompt_brings_pushups() {
    let mut harness = started_pomodoro();
    let events = harness.run_until(monday(8, 25));
    assert_eq!(
        events,
        vec![
            DayEvent::PhaseStarted {
                index: 0,
                phase: PhaseKind::ShortBreak,
                at: unix(monday(8, 25)),
            },
            DayEvent::PushupPrompt { index: 0, set: 0 },
            DayEvent::Alarm {
                alarm: AlarmName::PomodoroFocusEnd,
                index: Some(0),
                title: "Focus done".to_owned(),
                message: "Take a break".to_owned(),
            },
        ]
    );
    let view = harness.controller.view();
    let pomodoro = view.current.as_ref().unwrap().pomodoro.as_ref().unwrap();
    assert_eq!(pomodoro.phase, PhaseKind::ShortBreak);
    assert!(pomodoro.on_break);
    assert_eq!(pomodoro.done, 1);
    assert_eq!(pomodoro.phase_seconds, 300);
    assert_eq!(pomodoro.next_break_at, None);

    let prompt = view.prompt.expect("the break opens the overlay");
    assert_eq!(prompt.kind, PromptKind::Break);
    assert_eq!(prompt.phase, Some(PhaseKind::ShortBreak));
    assert!(prompt.pushups);
    assert_eq!(prompt.default_reps, 10);
    assert!(!prompt.snoozable);
    assert_eq!(prompt.name, "Work");

    let stored = harness.stored(MONDAY);
    let phases = &stored.block(0).unwrap().phases;
    assert_eq!(phases.len(), 2);
    assert_eq!(phases[0].kind, PhaseKind::Focus);
    assert_eq!(phases[0].start, second_of_day(8, 0));
    assert_eq!(phases[0].end, Some(second_of_day(8, 25)));
    assert_eq!(phases[1].kind, PhaseKind::ShortBreak);
    assert_eq!(phases[1].end, None);
    assert_eq!(
        stored.block(0).unwrap().prompts[0].answer,
        PromptAnswer::Pending
    );
}

#[test]
fn the_prompt_stays_until_dismissed() {
    let mut harness = started_pomodoro();
    harness.run_until(monday(8, 25));
    harness.run_until(monday(8, 27));
    assert_eq!(
        harness.controller.view().prompt.map(|prompt| prompt.kind),
        Some(PromptKind::Break)
    );
    harness.controller.dismiss_prompt();
    assert_eq!(harness.controller.view().prompt, None);
    assert_eq!(
        harness.stored(MONDAY).block(0).unwrap().prompts[0].answer,
        PromptAnswer::Skipped
    );
    harness.run_until(monday(8, 29));
    assert_eq!(harness.controller.view().prompt, None);
}

#[test]
fn logging_pushups_answers_the_break_prompt() {
    let mut harness = started_pomodoro();
    harness.controller.set_default_reps(15);
    harness.run_until(monday(8, 25));
    assert_eq!(harness.controller.view().prompt.unwrap().default_reps, 15);
    let events = harness.controller.log_pushups(12);
    assert!(events.contains(&DayEvent::PushupsLogged { index: 0, reps: 12 }));
    let view = harness.controller.view();
    assert_eq!(view.prompt, None);
    assert_eq!(view.summary.pushups_today, 12);
    let stored = harness.stored(MONDAY);
    assert_eq!(stored.pushups.len(), 1);
    assert_eq!(
        stored.block(0).unwrap().prompts[0].answer,
        PromptAnswer::Logged
    );
}

#[test]
fn the_last_pomodoro_finishes_the_block_and_opens_the_done_prompt() {
    let mut harness = started_pomodoro();
    harness.run_until(monday(8, 25));
    harness.controller.dismiss_prompt();
    let back = harness.run_until(monday(8, 30));
    assert!(back.contains(&DayEvent::PhaseStarted {
        index: 0,
        phase: PhaseKind::Focus,
        at: unix(monday(8, 30)),
    }));
    assert_eq!(alarms(&back), vec![AlarmName::BreakEnd]);
    assert_eq!(harness.controller.view().prompt, None);
    assert_eq!(
        harness
            .controller
            .view()
            .current
            .unwrap()
            .pomodoro
            .unwrap()
            .index,
        2
    );

    let soon = harness.run_until(monday(8, 50));
    assert_eq!(alarms(&soon), vec![AlarmName::BlockEndingSoon]);

    let end = harness.run_until(monday(8, 55));
    assert!(end.contains(&DayEvent::PomodoroFinished {
        index: 0,
        at: unix(monday(8, 55)),
    }));
    assert!(end.contains(&DayEvent::BlockEnded {
        index: 0,
        name: "Work".to_owned(),
        at: unix(monday(8, 55)),
        worked_minutes: 55,
    }));
    assert!(end.contains(&DayEvent::Alarm {
        alarm: AlarmName::PomodoroFocusEnd,
        index: Some(0),
        title: "Focus done".to_owned(),
        message: "Last pomodoro finished".to_owned(),
    }));
    let view = harness.controller.view();
    assert_eq!(view.blocks[0].state, BlockStateName::Done);
    let prompt = view.prompt.expect("block done overlay");
    assert_eq!(prompt.kind, PromptKind::BlockDone);
    assert!(!prompt.pushups);
    assert_eq!(prompt.phase, None);
    assert_eq!(view.summary.done_minutes, 55);

    let stored = harness.stored(MONDAY);
    let phases = &stored.block(0).unwrap().phases;
    assert_eq!(phases.len(), 3);
    assert!(phases.iter().all(|phase| phase.end.is_some()));
}

#[test]
fn skipping_a_phase_records_it_and_moves_on() {
    let mut harness = started_pomodoro();
    harness.run_until(monday(8, 10));
    let events = harness.controller.skip_phase();
    assert!(events.contains(&DayEvent::PhaseStarted {
        index: 0,
        phase: PhaseKind::ShortBreak,
        at: unix(monday(8, 10)),
    }));
    assert!(events.contains(&DayEvent::PushupPrompt { index: 0, set: 0 }));
    let stored = harness.stored(MONDAY);
    let phases = &stored.block(0).unwrap().phases;
    assert!(phases[0].skipped);
    assert_eq!(phases[0].end, Some(second_of_day(8, 10)));
    assert_eq!(phases[1].kind, PhaseKind::ShortBreak);
}

#[test]
fn skipping_the_break_closes_the_break_prompt() {
    let mut harness = started_pomodoro();
    harness.run_until(monday(8, 25));
    harness.controller.skip_phase();
    let view = harness.controller.view();
    assert_eq!(view.prompt, None);
    assert_eq!(
        view.current.unwrap().pomodoro.unwrap().phase,
        PhaseKind::Focus
    );
}

#[test]
fn a_paused_pomodoro_keeps_its_remaining_time() {
    let mut harness = started_pomodoro();
    harness.run_until(monday(8, 10));
    harness.controller.pause();
    harness.run_until(monday(8, 40));
    let view = harness.controller.view();
    let pomodoro = view.current.unwrap().pomodoro.unwrap();
    assert_eq!(pomodoro.phase, PhaseKind::Focus);
    assert_eq!(pomodoro.remaining_seconds, 900);
    harness.controller.resume();
    let events = harness.run_until(monday(8, 55));
    assert!(events.contains(&DayEvent::PhaseStarted {
        index: 0,
        phase: PhaseKind::ShortBreak,
        at: unix(monday(8, 55)),
    }));
    let stored = harness.stored(MONDAY);
    let focus = &stored.block(0).unwrap().phases[0];
    assert_eq!(focus.pauses.len(), 1);
    assert_eq!(focus.pauses[0].end, Some(second_of_day(8, 40)));
}
