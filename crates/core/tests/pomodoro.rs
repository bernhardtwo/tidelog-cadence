use cadence_core::block::{BlockTemplate, PomodoroPlan, derive_pomodoro_count, pomodoro_duration};
use cadence_core::clock::{Clock, ManualClock};
use cadence_core::phase::{PhaseKind, PhasePause, PhaseRecord};
use cadence_core::pomodoro::{PomodoroEvent, PomodoroSession, PomodoroState};
use cadence_core::time::{Date, Instant, Minutes, Seconds, TimePoint, time_of_day};

const DAY: Date = Date::constant(2026, 9, 22);

fn at(hours: i32, minutes: i32) -> Instant {
    TimePoint::new(DAY, time_of_day(hours, minutes)).instant()
}

fn mins(value: i32) -> Minutes {
    Minutes::new(value)
}

fn remaining_minutes(value: i32) -> Seconds {
    Seconds::from(Minutes::new(value))
}

fn sod(hours: i64, minutes: i64) -> Seconds {
    Seconds::new(hours * 3600 + minutes * 60)
}

fn has_phase(events: &[PomodoroEvent], phase: PhaseKind, index: u32) -> bool {
    events.iter().any(|event| {
        matches!(event, PomodoroEvent::PhaseStarted { phase: started, index: started_index, .. }
            if *started == phase && *started_index == index)
    })
}

fn has_prompt(events: &[PomodoroEvent], set_index: u32) -> bool {
    events.contains(&PomodoroEvent::PushupPrompt { set_index })
}

fn has_any_prompt(events: &[PomodoroEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, PomodoroEvent::PushupPrompt { .. }))
}

fn has_completion(events: &[PomodoroEvent]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, PomodoroEvent::SessionCompleted { .. }))
}

fn phase_sequence(session: &mut PomodoroSession, clock: &mut ManualClock) -> Vec<PomodoroState> {
    let mut phases = Vec::new();
    session.start(clock.now());
    phases.push(session.state());
    while session.state() != PomodoroState::Completed {
        clock.advance(session.remaining(clock.now()));
        session.tick(clock.now());
        phases.push(session.state());
    }
    phases
}

fn pomodoro_block(count: u32) -> BlockTemplate {
    BlockTemplate {
        activity_id: "work".into(),
        pomodoro: Some(PomodoroPlan {
            count: Some(count),
            ..PomodoroPlan::default()
        }),
        pushups_on_break: true,
        ..BlockTemplate::default()
    }
}

#[test]
fn pomodoro_duration_counts_focus_time_and_the_breaks_between_sessions() {
    let plan = PomodoroPlan::default();
    assert_eq!(pomodoro_duration(&plan, 0), Minutes::ZERO);
    assert_eq!(pomodoro_duration(&plan, 1), mins(25));
    assert_eq!(pomodoro_duration(&plan, 2), mins(55));
    assert_eq!(pomodoro_duration(&plan, 4), mins(115));
    assert_eq!(pomodoro_duration(&plan, 5), mins(155));
    assert_eq!(pomodoro_duration(&plan, 12), mins(375));
    assert_eq!(pomodoro_duration(&plan, 13), mins(415));

    let no_long_breaks = PomodoroPlan {
        long_break_every: 0,
        ..PomodoroPlan::default()
    };
    assert_eq!(pomodoro_duration(&no_long_breaks, 5), mins(145));
}

#[test]
fn pomodoro_count_is_the_largest_number_of_sessions_that_fits_the_duration() {
    let plan = PomodoroPlan::default();
    assert_eq!(derive_pomodoro_count(&plan, mins(390)), 12);
    assert_eq!(derive_pomodoro_count(&plan, mins(375)), 12);
    assert_eq!(derive_pomodoro_count(&plan, mins(374)), 11);
    assert_eq!(derive_pomodoro_count(&plan, mins(59)), 2);
    assert_eq!(derive_pomodoro_count(&plan, mins(29)), 1);
    assert_eq!(derive_pomodoro_count(&plan, mins(24)), 0);
    assert_eq!(derive_pomodoro_count(&plan, mins(-5)), 0);

    let work = BlockTemplate {
        pomodoro: Some(plan),
        duration: Some(mins(390)),
        ..BlockTemplate::default()
    };
    assert_eq!(work.resolved_pomodoro_count(), Some(12));

    let french = pomodoro_block(2);
    assert_eq!(french.resolved_pomodoro_count(), Some(2));
    assert_eq!(french.resolved_duration(), Some(mins(55)));

    let logic = pomodoro_block(1);
    assert_eq!(logic.resolved_duration(), Some(mins(25)));

    let lunch = BlockTemplate {
        duration: Some(mins(45)),
        ..BlockTemplate::default()
    };
    assert_eq!(lunch.resolved_pomodoro_count(), None);
    assert!(PomodoroSession::from_template(&lunch).is_none());
}

#[test]
fn a_long_break_follows_every_fourth_focus_session_and_never_the_last_one() {
    use PomodoroState::{Completed, Focus, LongBreak, ShortBreak};
    let mut clock = ManualClock::new(at(9, 0));
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 8, false);

    let expected = vec![
        Focus, ShortBreak, Focus, ShortBreak, Focus, ShortBreak, Focus, LongBreak, Focus,
        ShortBreak, Focus, ShortBreak, Focus, ShortBreak, Focus, Completed,
    ];
    assert_eq!(phase_sequence(&mut session, &mut clock), expected);
    assert_eq!(session.current_index(), 7);
    assert_eq!(session.total_count(), 8);
    assert_eq!(session.remaining(clock.now()), Seconds::ZERO);
}

#[test]
fn exactly_four_sessions_end_with_completion_instead_of_a_long_break() {
    let mut clock = ManualClock::new(at(9, 0));
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 4, false);

    let phases = phase_sequence(&mut session, &mut clock);

    assert_eq!(phases.len(), 8);
    assert_eq!(phases[6], PomodoroState::Focus);
    assert_eq!(phases[7], PomodoroState::Completed);
}

#[test]
fn a_single_session_completes_without_any_break() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 1, true);
    session.start(at(9, 0));

    let events = session.tick(at(9, 25));

    assert_eq!(session.state(), PomodoroState::Completed);
    assert!(has_completion(&events));
    assert!(!has_any_prompt(&events));
}

#[test]
fn a_session_of_zero_completes_on_start() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 0, false);

    let events = session.start(at(9, 0));

    assert_eq!(
        events,
        vec![PomodoroEvent::SessionCompleted { at: at(9, 0) }]
    );
    assert_eq!(session.state(), PomodoroState::Completed);
}

#[test]
fn entering_a_break_prompts_for_pushups_when_the_block_asks_for_them() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 3, true);
    session.start(at(9, 0));

    let first = session.tick(at(9, 25));
    assert_eq!(session.state(), PomodoroState::ShortBreak);
    assert!(has_phase(&first, PhaseKind::ShortBreak, 0));
    assert!(has_prompt(&first, 0));

    session.tick(at(9, 30));
    let second = session.tick(at(9, 55));
    assert!(has_prompt(&second, 1));
}

#[test]
fn entering_a_break_without_pushups_prompts_nothing() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 3, false);
    session.start(at(9, 0));

    let events = session.tick(at(9, 25));

    assert_eq!(session.state(), PomodoroState::ShortBreak);
    assert!(!has_any_prompt(&events));
}

#[test]
fn pause_and_resume_keep_the_remaining_time() {
    let mut clock = ManualClock::new(at(9, 0));
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 2, false);
    session.start(clock.now());

    clock.advance(remaining_minutes(10));
    session.pause(clock.now());
    assert_eq!(session.state(), PomodoroState::Paused);
    assert_eq!(session.remaining(clock.now()), remaining_minutes(15));

    clock.advance(remaining_minutes(30));
    assert_eq!(session.remaining(clock.now()), remaining_minutes(15));
    assert_eq!(session.tick(clock.now()), []);

    session.resume(clock.now());
    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.remaining(clock.now()), remaining_minutes(15));

    clock.advance(remaining_minutes(14));
    session.tick(clock.now());
    assert_eq!(session.state(), PomodoroState::Focus);

    clock.advance(remaining_minutes(1));
    session.tick(clock.now());
    assert_eq!(session.state(), PomodoroState::ShortBreak);
}

fn skipped_twice() -> PomodoroSession {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 2, false);
    session.start(at(9, 0));

    let events = session.skip(at(9, 5));
    assert_eq!(session.state(), PomodoroState::ShortBreak);
    assert!(has_phase(&events, PhaseKind::ShortBreak, 0));
    assert_eq!(session.remaining(at(9, 5)), remaining_minutes(5));

    session.skip(at(9, 6));
    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.current_index(), 1);
    session
}

#[test]
fn skip_ends_the_current_phase_immediately() {
    skipped_twice();
}

#[test]
fn skipping_while_paused_acts_on_the_paused_phase() {
    let mut session = skipped_twice();

    session.pause(at(9, 10));
    session.skip(at(9, 12));

    assert_eq!(session.state(), PomodoroState::Completed);
}

#[test]
fn a_coarse_tick_replays_the_phases_that_elapsed_in_between() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 3, true);
    session.start(at(9, 0));

    let events = session.tick(at(9, 40));

    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.current_index(), 1);
    assert_eq!(session.remaining(at(9, 40)), remaining_minutes(15));
    assert!(has_phase(&events, PhaseKind::ShortBreak, 0));
    assert!(has_prompt(&events, 0));
    assert!(has_phase(&events, PhaseKind::Focus, 1));
}

#[test]
fn operations_outside_their_state_are_ignored() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 2, false);
    assert_eq!(session.pause(at(9, 0)), []);
    assert_eq!(session.resume(at(9, 0)), []);
    assert_eq!(session.skip(at(9, 0)), []);
    assert_eq!(session.state(), PomodoroState::Idle);
    assert_eq!(session.remaining(at(9, 0)), remaining_minutes(25));

    session.start(at(9, 0));
    assert_eq!(session.start(at(9, 1)), []);
    assert_eq!(session.resume(at(9, 1)), []);
    assert_eq!(session.state(), PomodoroState::Focus);
}

#[test]
fn completed_sessions_count_the_focus_phases_that_have_ended() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 3, false);
    let mut clock = ManualClock::new(at(9, 0));
    assert_eq!(session.completed_sessions(), 0);

    session.start(clock.now());
    assert_eq!(session.completed_sessions(), 0);

    clock.advance(remaining_minutes(25));
    session.tick(clock.now());
    assert_eq!(session.state(), PomodoroState::ShortBreak);
    assert_eq!(session.completed_sessions(), 1);

    session.pause(clock.now());
    assert_eq!(session.completed_sessions(), 1);
    assert_eq!(session.active_phase(), PomodoroState::ShortBreak);
    session.resume(clock.now());

    clock.advance(remaining_minutes(5));
    session.tick(clock.now());
    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.completed_sessions(), 1);

    session.pause(clock.now());
    assert_eq!(session.completed_sessions(), 1);
    assert_eq!(session.active_phase(), PomodoroState::Focus);
    session.resume(clock.now());

    clock.advance(remaining_minutes(25 + 5 + 25));
    session.tick(clock.now());
    assert_eq!(session.state(), PomodoroState::Completed);
    assert_eq!(session.completed_sessions(), 3);
}

#[test]
fn events_carry_the_instant_the_phase_began() {
    let mut session = PomodoroSession::new(PomodoroPlan::default(), 3, false);
    let mut clock = ManualClock::new(at(9, 0));

    let events = session.start(clock.now());
    assert_eq!(
        events,
        vec![PomodoroEvent::PhaseStarted {
            phase: PhaseKind::Focus,
            index: 0,
            at: at(9, 0)
        }]
    );

    clock.advance(remaining_minutes(40));
    let events = session.tick(clock.now());
    assert_eq!(
        events,
        vec![
            PomodoroEvent::PhaseStarted {
                phase: PhaseKind::ShortBreak,
                index: 0,
                at: at(9, 25)
            },
            PomodoroEvent::PhaseStarted {
                phase: PhaseKind::Focus,
                index: 1,
                at: at(9, 30)
            },
        ]
    );
}

#[test]
fn restore_rebuilds_a_session_in_the_middle_of_a_focus_phase() {
    let history = vec![
        PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), Some(sod(9, 25))),
        PhaseRecord::new(PhaseKind::ShortBreak, 0, sod(9, 25), Some(sod(9, 30))),
        PhaseRecord::new(PhaseKind::Focus, 1, sod(9, 30), None),
    ];

    let mut session = PomodoroSession::restore(&pomodoro_block(4), &history, DAY, None)
        .expect("a session to restore");

    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.current_index(), 1);
    assert_eq!(session.completed_sessions(), 1);
    assert_eq!(session.remaining(at(9, 40)), remaining_minutes(15));
    assert_eq!(session.tick(at(9, 40)), []);
}

#[test]
fn restore_rebuilds_a_session_in_the_middle_of_a_break() {
    let history = vec![
        PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), Some(sod(9, 25))),
        PhaseRecord::new(PhaseKind::ShortBreak, 0, sod(9, 25), None),
    ];

    let mut session = PomodoroSession::restore(&pomodoro_block(4), &history, DAY, None)
        .expect("a session to restore");

    assert_eq!(session.state(), PomodoroState::ShortBreak);
    assert_eq!(session.completed_sessions(), 1);
    assert_eq!(session.remaining(at(9, 27)), remaining_minutes(3));

    let events = session.tick(at(9, 31));
    assert_eq!(
        events,
        vec![PomodoroEvent::PhaseStarted {
            phase: PhaseKind::Focus,
            index: 1,
            at: at(9, 30)
        }]
    );
    assert_eq!(session.remaining(at(9, 31)), remaining_minutes(24));
}

#[test]
fn restore_keeps_a_paused_phase_paused_with_its_frozen_remaining_time() {
    let mut focus = PhaseRecord::new(PhaseKind::Focus, 2, sod(11, 0), None);
    focus.pauses.push(PhasePause {
        start: sod(11, 5),
        end: Some(sod(11, 7)),
    });
    focus.pauses.push(PhasePause {
        start: sod(11, 10),
        end: None,
    });

    let mut session = PomodoroSession::restore(&pomodoro_block(4), &[focus], DAY, None)
        .expect("a session to restore");

    assert_eq!(session.state(), PomodoroState::Paused);
    assert_eq!(session.active_phase(), PomodoroState::Focus);
    assert_eq!(session.current_index(), 2);
    assert_eq!(session.remaining(at(12, 0)), remaining_minutes(17));
    assert_eq!(session.tick(at(12, 0)), []);

    session.resume(at(12, 0));
    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.remaining(at(12, 0)), remaining_minutes(17));
}

#[test]
fn restore_accounts_for_finished_pauses_of_a_running_phase() {
    let mut focus = PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), None);
    focus.pauses.push(PhasePause {
        start: sod(9, 5),
        end: Some(sod(9, 15)),
    });

    let session = PomodoroSession::restore(&pomodoro_block(2), &[focus], DAY, None)
        .expect("a session to restore");

    assert_eq!(session.state(), PomodoroState::Focus);
    assert_eq!(session.remaining(at(9, 20)), remaining_minutes(15));
}

#[test]
fn restore_has_nothing_to_rebuild_without_recorded_phases_or_a_plan() {
    assert!(PomodoroSession::restore(&pomodoro_block(2), &[], DAY, None).is_none());

    let lunch = BlockTemplate {
        activity_id: "lunch".into(),
        duration: Some(mins(60)),
        ..BlockTemplate::default()
    };
    let history = [PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), None)];
    assert!(PomodoroSession::restore(&lunch, &history, DAY, None).is_none());
}

#[test]
fn restore_after_a_completed_last_phase_replays_the_rest_on_the_next_tick() {
    let history = [PhaseRecord::new(
        PhaseKind::Focus,
        1,
        sod(9, 30),
        Some(sod(9, 55)),
    )];

    let mut session = PomodoroSession::restore(&pomodoro_block(2), &history, DAY, None)
        .expect("a session to restore");
    let events = session.tick(at(10, 0));

    assert_eq!(
        events,
        vec![PomodoroEvent::SessionCompleted { at: at(9, 55) }]
    );
    assert_eq!(session.state(), PomodoroState::Completed);
}

#[test]
fn restore_with_a_count_replaces_the_template_count() {
    let history = [PhaseRecord::new(PhaseKind::Focus, 0, sod(12, 10), None)];

    let session = PomodoroSession::restore(&pomodoro_block(12), &history, DAY, Some(5))
        .expect("a session to restore");

    assert_eq!(session.total_count(), 5);
    assert_eq!(session.current_index(), 0);
    assert_eq!(session.remaining(at(12, 20)), remaining_minutes(15));
}
