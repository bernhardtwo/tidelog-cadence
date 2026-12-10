#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod support;

use cadence_core::phase::PhaseKind;
use cadence_day::{AlarmName, DayEvent};
use cadence_host::{BlockEvent, CoreEvent, Phase, PomodoroEvent};
use serde_json::{Value, json};
use support::{app, invoke, window};
use tidelog_cadence_lib::day::{EventRouter, Routed};

#[test]
fn the_day_view_has_the_contract_the_ui_reads() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let view = invoke(&window(&app), "day_view", json!({})).unwrap();
    for key in [
        "date", "weekday", "now", "freeDay", "blocks", "actions", "summary", "prompt",
    ] {
        assert!(view.get(key).is_some(), "missing {key} in {view}");
    }
}

#[test]
fn actions_answer_with_a_fresh_view_and_unknown_ones_are_refused() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let window = window(&app);
    let view = invoke(
        &window,
        "day_act",
        json!({ "action": { "kind": "dismissPrompt" } }),
    )
    .unwrap();
    assert!(view["blocks"].is_array());
    let extended = invoke(
        &window,
        "day_act",
        json!({ "action": { "kind": "extend", "minutes": 10 } }),
    )
    .unwrap();
    assert!(extended["blocks"].is_array());
    assert!(
        invoke(
            &window,
            "day_act",
            json!({ "action": { "kind": "explode" } })
        )
        .is_err()
    );
}

#[test]
fn a_saved_template_applies_to_today_at_once() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    let window = window(&app);
    let mut template = invoke(&window, "template_get", json!({})).unwrap();
    for day in ["mon", "tue", "wed", "thu", "fri", "sat", "sun"] {
        template["days"][day] = Value::Null;
    }
    let issues = invoke(&window, "template_save", json!({ "template": template })).unwrap();
    assert_eq!(issues, json!([]));
    let view = invoke(&window, "day_view", json!({})).unwrap();
    assert_eq!(view["freeDay"], json!(true));
}

#[test]
fn progress_is_written_inside_the_profile() {
    let profile = tempfile::tempdir().unwrap();
    let app = app(profile.path());
    invoke(
        &window(&app),
        "day_act",
        json!({ "action": { "kind": "start" } }),
    )
    .unwrap();
    let progress = profile.path().join("core/progress");
    assert!(progress.is_dir(), "no progress directory under the profile");
}

#[test]
fn day_events_become_bus_events_and_notifications() {
    let routed = EventRouter::default().route(vec![
        DayEvent::BlockStarted {
            index: 0,
            name: "Work".into(),
            at: 10,
        },
        DayEvent::PhaseStarted {
            index: 0,
            phase: PhaseKind::Focus,
            at: 10,
        },
        DayEvent::PhaseStarted {
            index: 0,
            phase: PhaseKind::ShortBreak,
            at: 20,
        },
        DayEvent::PomodoroFinished { index: 0, at: 30 },
        DayEvent::Alarm {
            alarm: AlarmName::BreakEnd,
            index: Some(0),
            title: "Work".into(),
            message: "Break is over".into(),
        },
        DayEvent::BlockPaused {
            index: 0,
            name: "Work".into(),
            at: 32,
        },
        DayEvent::BlockResumed {
            index: 0,
            name: "Work".into(),
            at: 35,
        },
        DayEvent::BlockEnded {
            index: 0,
            name: "Work".into(),
            at: 40,
            worked_minutes: 25,
        },
    ]);
    assert_eq!(
        routed,
        vec![
            Routed::Bus(CoreEvent::Block(BlockEvent::Started {
                name: "Work".into(),
                at: 10
            })),
            Routed::Bus(CoreEvent::Pomodoro(PomodoroEvent::Started {
                phase: Phase::Focus,
                at: 10
            })),
            Routed::Bus(CoreEvent::Pomodoro(PomodoroEvent::PhaseChanged {
                from: Phase::Focus,
                to: Phase::ShortBreak,
                at: 20,
            })),
            Routed::Bus(CoreEvent::Pomodoro(PomodoroEvent::Finished {
                phase: Phase::ShortBreak,
                at: 30,
            })),
            Routed::Notify {
                title: "Work".into(),
                body: "Break is over".into()
            },
            Routed::Bus(CoreEvent::Block(BlockEvent::Paused {
                name: "Work".into(),
                at: 32
            })),
            Routed::Bus(CoreEvent::Block(BlockEvent::Resumed {
                name: "Work".into(),
                at: 35
            })),
            Routed::Bus(CoreEvent::Block(BlockEvent::Ended {
                name: "Work".into(),
                at: 40
            })),
        ]
    );
}

#[test]
fn the_tray_tooltip_names_the_running_block_and_its_time_left() {
    use cadence_day::CurrentView;
    use tidelog_cadence_lib::tray::tooltip;
    let mut current = CurrentView {
        index: 0,
        name: "Work".into(),
        start: 510,
        end: 900,
        running: true,
        paused: false,
        remaining_seconds: 754,
        pomodoro: None,
    };
    assert_eq!(tooltip(None), "Cadence");
    assert_eq!(tooltip(Some(&current)), "Cadence: Work, 12:34 left");
    current.paused = true;
    assert_eq!(tooltip(Some(&current)), "Cadence: Work, paused");
    current.running = false;
    assert_eq!(tooltip(Some(&current)), "Cadence: Work at 08:30");
}
