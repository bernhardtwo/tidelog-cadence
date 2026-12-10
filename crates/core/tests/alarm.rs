use std::collections::BTreeSet;

use cadence_core::alarm::{Alarm, AlarmKind, AlarmPolicy, AlarmScheduler, record_raised};
use cadence_core::block::{BlockKind, BlockTemplate, DayTemplate};
use cadence_core::phase::PhaseKind;
use cadence_core::planner::{DayProgress, plan};
use cadence_core::pomodoro::PomodoroEvent;
use cadence_core::time::{Date, Instant, Minutes, Seconds, TimePoint, time_of_day};

const DAY: Date = Date::constant(2026, 9, 22);

fn at(hours: i32, minutes: i32) -> Instant {
    TimePoint::new(DAY, time_of_day(hours, minutes)).instant()
}

fn at_s(hours: i32, minutes: i32, seconds: i64) -> Instant {
    at(hours, minutes) + Seconds::new(seconds)
}

fn anchored(id: &str, start: Minutes, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Anchored,
        start: Some(start),
        duration: Some(Minutes::new(duration)),
        ..BlockTemplate::default()
    }
}

fn flexible(id: &str, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Flexible,
        duration: Some(Minutes::new(duration)),
        ..BlockTemplate::default()
    }
}

fn soft(id: &str, earliest: Minutes, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Soft,
        start: Some(earliest),
        duration: Some(Minutes::new(duration)),
        ..BlockTemplate::default()
    }
}

fn weekday() -> DayTemplate {
    DayTemplate {
        day_start: time_of_day(8, 30),
        day_cutoff: time_of_day(23, 0),
        blocks: vec![
            anchored("work", time_of_day(8, 30), 390),
            flexible("lunch", 60),
            flexible("french", 55),
            soft("reading", time_of_day(21, 0), 30),
        ],
        ..Default::default()
    }
}

struct Harness {
    day: DayTemplate,
    progress: DayProgress,
    scheduler: AlarmScheduler,
}

impl Harness {
    fn new() -> Self {
        Self {
            day: weekday(),
            progress: DayProgress::default(),
            scheduler: AlarmScheduler::default(),
        }
    }

    fn eval(&mut self, now: Instant) -> Vec<Alarm> {
        self.eval_with(now, &[])
    }

    fn eval_with(&mut self, now: Instant, events: &[PomodoroEvent]) -> Vec<Alarm> {
        let planned = plan(&self.day, &self.progress, now.time_point());
        self.scheduler
            .evaluate(&self.day, &planned, &self.progress, events, now)
    }
}

fn alarm(kind: AlarmKind, block: usize, at: Instant) -> Alarm {
    Alarm {
        kind,
        block_index: Some(block),
        at,
    }
}

fn kinds_of(alarms: &[Alarm]) -> Vec<AlarmKind> {
    alarms.iter().map(|alarm| alarm.kind).collect()
}

fn phase_started(phase: PhaseKind, index: u32) -> PomodoroEvent {
    PomodoroEvent::PhaseStarted {
        phase,
        index,
        at: at(9, 0),
    }
}

#[test]
fn the_first_evaluation_fires_nothing_from_the_past() {
    let mut h = Harness::new();
    assert_eq!(h.eval(at(10, 0)), []);
    assert_eq!(h.eval(at_s(10, 0, 1)), []);
}

#[test]
fn block_start_fires_once_when_an_anchored_block_starts() {
    let mut h = Harness::new();
    assert_eq!(h.eval(at(8, 29)), []);
    assert_eq!(h.eval(at_s(8, 29, 59)), []);

    assert_eq!(
        h.eval(at(8, 30)),
        vec![alarm(AlarmKind::BlockStart, 0, at(8, 30))]
    );

    assert_eq!(h.eval(at_s(8, 30, 1)), []);
    assert_eq!(h.eval(at(8, 31)), []);
}

#[test]
fn a_block_the_user_already_started_gets_no_start_alarm() {
    let mut h = Harness::new();
    h.progress.block_mut(0).actual_start = Some(time_of_day(8, 25));
    assert_eq!(h.eval(at_s(8, 29, 59)), []);
    assert_eq!(h.eval(at(8, 30)), []);
}

#[test]
fn block_start_fires_for_a_flexible_block_when_the_chain_reaches_it() {
    let mut h = Harness::new();
    h.progress.block_mut(0).actual_start = Some(time_of_day(8, 30));
    h.progress.block_mut(0).actual_end = Some(time_of_day(14, 40));

    assert_eq!(h.eval(at_s(14, 39, 59)), []);
    assert_eq!(
        h.eval(at(14, 40)),
        vec![alarm(AlarmKind::BlockStart, 1, at(14, 40))]
    );

    assert_eq!(h.eval(at_s(14, 40, 1)), []);
    assert_eq!(h.eval(at(14, 45)), []);
}

#[test]
fn block_ending_soon_fires_once_five_minutes_before_an_active_block_ends() {
    let mut h = Harness::new();
    assert_eq!(h.eval(at_s(14, 54, 59)), []);

    assert_eq!(
        h.eval(at(14, 55)),
        vec![alarm(AlarmKind::BlockEndingSoon, 0, at(14, 55))]
    );

    assert_eq!(h.eval(at_s(14, 55, 1)), []);
    assert_eq!(h.eval(at(14, 59)), []);
}

#[test]
fn a_soft_block_gets_a_single_reminder_that_cannot_be_snoozed() {
    let mut h = Harness::new();
    h.progress.block_mut(0).confirmed = Some(true);
    h.progress.block_mut(1).skipped = true;
    h.progress.block_mut(2).skipped = true;

    assert_eq!(h.eval(at_s(20, 59, 59)), []);
    assert_eq!(
        h.eval(at(21, 0)),
        vec![alarm(AlarmKind::SoftReminder, 3, at(21, 0))]
    );

    assert_eq!(h.eval(at_s(21, 0, 1)), []);
    assert_eq!(h.eval(at(21, 5)), []);
    assert!(!h.scheduler.can_snooze(3));
    assert!(!h.scheduler.snooze(3, at_s(21, 0, 5)));
}

#[test]
fn pomodoro_phase_changes_become_focus_end_and_break_end_alarms() {
    let mut h = Harness::new();
    h.eval(at(9, 0));

    assert_eq!(
        kinds_of(&h.eval_with(at_s(9, 0, 1), &[phase_started(PhaseKind::ShortBreak, 0)])),
        vec![AlarmKind::PomodoroFocusEnd]
    );
    assert_eq!(
        kinds_of(&h.eval_with(at_s(9, 0, 2), &[phase_started(PhaseKind::LongBreak, 3)])),
        vec![AlarmKind::PomodoroFocusEnd]
    );
    assert_eq!(
        kinds_of(&h.eval_with(at_s(9, 0, 3), &[phase_started(PhaseKind::Focus, 1)])),
        vec![AlarmKind::BreakEnd]
    );
    assert_eq!(
        h.eval_with(at_s(9, 0, 4), &[phase_started(PhaseKind::Focus, 0)]),
        []
    );
    assert_eq!(
        kinds_of(&h.eval_with(
            at_s(9, 0, 5),
            &[PomodoroEvent::SessionCompleted { at: at(9, 0) }]
        )),
        vec![AlarmKind::PomodoroFocusEnd]
    );
    assert_eq!(
        h.eval_with(
            at_s(9, 0, 6),
            &[PomodoroEvent::PushupPrompt { set_index: 0 }]
        ),
        []
    );
}

#[test]
fn alarms_due_in_the_same_second_both_fire_during_normal_ticking() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));

    let due = h.eval_with(at(8, 30), &[phase_started(PhaseKind::ShortBreak, 0)]);

    assert_eq!(
        kinds_of(&due),
        vec![AlarmKind::BlockStart, AlarmKind::PomodoroFocusEnd]
    );
}

#[test]
fn waking_from_sleep_collapses_missed_alarms_into_the_most_recent_one() {
    let mut h = Harness::new();
    h.day.blocks = vec![
        anchored("a", time_of_day(9, 0), 30),
        anchored("b", time_of_day(10, 0), 30),
        anchored("c", time_of_day(11, 0), 30),
    ];
    h.eval(at(8, 59));

    let replayed = [
        phase_started(PhaseKind::ShortBreak, 0),
        phase_started(PhaseKind::Focus, 1),
    ];
    let due = h.eval_with(at(11, 10), &replayed);

    assert_eq!(
        kinds_of(&due),
        vec![
            AlarmKind::BreakEnd,
            AlarmKind::UnconfirmedPending,
            AlarmKind::UnconfirmedPending
        ]
    );
    assert_eq!(due[1].block_index, Some(0));
    assert_eq!(due[2].block_index, Some(1));

    assert_eq!(h.eval(at_s(11, 10, 1)), []);
    assert_eq!(h.eval(at(11, 11)), []);
}

#[test]
fn snooze_refires_block_start_up_to_the_limit() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    assert_eq!(h.eval(at(8, 30)).len(), 1);

    assert!(h.scheduler.can_snooze(0));
    assert!(h.scheduler.snooze(0, at_s(8, 30, 10)));
    assert_eq!(h.scheduler.snoozes_used(0), 1);
    assert_eq!(h.eval(at_s(8, 35, 9)), []);
    assert_eq!(
        h.eval(at_s(8, 35, 10)),
        vec![alarm(AlarmKind::BlockStart, 0, at_s(8, 35, 10))]
    );
    assert_eq!(h.eval(at_s(8, 35, 11)), []);

    assert!(h.scheduler.snooze(0, at_s(8, 35, 20)));
    assert_eq!(
        kinds_of(&h.eval(at_s(8, 40, 20))),
        vec![AlarmKind::BlockStart]
    );

    assert!(!h.scheduler.can_snooze(0));
    assert!(!h.scheduler.snooze(0, at_s(8, 40, 30)));
    assert_eq!(h.scheduler.snoozes_used(0), 2);
    assert_eq!(h.eval(at_s(8, 45, 30)), []);
    assert_eq!(h.eval(at(9, 0)), []);
}

#[test]
fn snooze_only_delays_the_reminder_and_never_moves_the_block_or_its_end() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    assert_eq!(h.eval(at(8, 30)).len(), 1);
    let before = plan(&h.day, &h.progress, at(8, 31).time_point());
    let progress_before = h.progress.clone();

    assert!(h.scheduler.snooze(0, at(8, 31)));

    assert_eq!(h.progress, progress_before);
    let after = plan(&h.day, &h.progress, at(8, 31).time_point());
    assert_eq!(after, before);
    assert_eq!(after.blocks[0].start, time_of_day(8, 30));
    assert_eq!(after.blocks[0].end, time_of_day(15, 0));
    assert_eq!(after.blocks[1].start, time_of_day(15, 0));

    assert_eq!(kinds_of(&h.eval(at(8, 36))), vec![AlarmKind::BlockStart]);
    assert_eq!(h.eval(at_s(14, 54, 59)), []);
    assert_eq!(
        h.eval(at(14, 55)),
        vec![alarm(AlarmKind::BlockEndingSoon, 0, at(14, 55))]
    );
}

#[test]
fn starting_a_block_cancels_its_pending_snooze() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    h.eval(at(8, 30));
    assert!(h.scheduler.snooze(0, at_s(8, 30, 10)));

    h.progress.block_mut(0).actual_start = Some(time_of_day(8, 32));
    assert_eq!(h.eval(at(8, 32)), []);
    assert_eq!(h.eval(at_s(8, 35, 10)), []);
}

#[test]
fn dismissing_a_block_cancels_its_pending_snooze() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    h.eval(at(8, 30));
    assert!(h.scheduler.snooze(0, at_s(8, 30, 10)));

    h.scheduler.dismiss(0);
    assert_eq!(h.eval(at_s(8, 35, 10)), []);
}

#[test]
fn day_no_longer_fits_fires_once_a_day_even_when_the_day_fits_again_in_between() {
    let mut h = Harness::new();
    h.day.blocks[1].duration = Some(Minutes::new(600));

    assert_eq!(
        kinds_of(&h.eval(at(8, 30))),
        vec![AlarmKind::DayNoLongerFits]
    );
    assert_eq!(h.eval(at_s(8, 30, 1)), []);
    assert_eq!(h.eval(at(9, 0)), []);

    h.progress.block_mut(1).skipped = true;
    assert_eq!(h.eval(at_s(9, 0, 1)), []);

    h.progress.block_mut(1).skipped = false;
    assert_eq!(h.eval(at_s(9, 0, 2)), []);
}

#[test]
fn state_alarms_recorded_in_the_progress_do_not_fire_again_after_a_restart() {
    let mut h = Harness::new();
    h.day.blocks[2].duration = Some(Minutes::new(600));
    let mut due = h.eval(at_s(14, 59, 59));
    due.extend(h.eval(at(15, 0)));
    assert_eq!(
        kinds_of(&due),
        vec![
            AlarmKind::DayNoLongerFits,
            AlarmKind::BlockStart,
            AlarmKind::UnconfirmedPending
        ]
    );

    let later = plan(&h.day, &h.progress, at(15, 5).time_point());
    let mut unrecorded = AlarmScheduler::default();
    assert_eq!(
        unrecorded
            .evaluate(&h.day, &later, &h.progress, &[], at(15, 5))
            .len(),
        2
    );

    assert!(record_raised(&mut h.progress, &due));
    assert!(h.progress.day_no_longer_fits_raised);
    assert_eq!(h.progress.unconfirmed_raised, BTreeSet::from([0]));
    assert!(!record_raised(&mut h.progress, &due));

    let later = plan(&h.day, &h.progress, at(15, 5).time_point());
    let mut restarted = AlarmScheduler::default();
    assert_eq!(
        restarted.evaluate(&h.day, &later, &h.progress, &[], at(15, 5)),
        []
    );
}

#[test]
fn unconfirmed_pending_fires_once_per_block() {
    let mut h = Harness::new();
    h.eval(at_s(14, 59, 59));

    assert_eq!(
        h.eval(at(15, 0)),
        vec![
            alarm(AlarmKind::BlockStart, 1, at(15, 0)),
            alarm(AlarmKind::UnconfirmedPending, 0, at(15, 0)),
        ]
    );

    assert_eq!(h.eval(at_s(15, 0, 1)), []);
    h.progress.block_mut(0).confirmed = Some(true);
    assert_eq!(h.eval(at_s(15, 0, 2)), []);
}

#[test]
fn reset_forgets_fired_alarms_for_a_new_day() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    assert_eq!(h.eval(at(8, 30)).len(), 1);

    h.scheduler.reset();
    assert_eq!(h.scheduler.last_evaluation(), None);
    assert_eq!(h.eval(at_s(8, 29, 59)), []);
    assert_eq!(h.eval(at(8, 30)).len(), 1);
}

#[test]
fn a_new_policy_applies_to_later_snoozes_and_leads() {
    let mut h = Harness::new();
    h.eval(at_s(8, 29, 59));
    assert_eq!(h.eval(at(8, 30)).len(), 1);
    assert!(h.scheduler.snooze(0, at_s(8, 30, 10)));

    let mut policy = h.scheduler.policy();
    policy.max_snoozes = 1;
    policy.snooze_length = Minutes::new(2);
    h.scheduler.set_policy(policy);

    assert!(!h.scheduler.can_snooze(0));
    assert_eq!(
        kinds_of(&h.eval(at_s(8, 35, 10))),
        vec![AlarmKind::BlockStart]
    );

    policy.max_snoozes = 3;
    h.scheduler.set_policy(policy);
    assert!(h.scheduler.can_snooze(0));
    assert!(h.scheduler.snooze(0, at(8, 36)));
    assert_eq!(h.eval(at_s(8, 37, 59)), []);
    assert_eq!(
        h.eval(at(8, 38)),
        vec![alarm(AlarmKind::BlockStart, 0, at(8, 38))]
    );
}

#[test]
fn the_default_policy_matches_the_documented_values() {
    let policy = AlarmPolicy::default();
    assert_eq!(policy.ending_soon_lead, Minutes::new(5));
    assert_eq!(policy.snooze_length, Minutes::new(5));
    assert_eq!(policy.max_snoozes, 2);
    assert_eq!(policy.collapse_after, Seconds::new(120));
}
