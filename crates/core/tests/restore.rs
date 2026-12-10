#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_core::alarm::{AlarmKind, AlarmScheduler};
use cadence_core::block::{BlockKind, BlockTemplate, DayTemplate, PomodoroPlan};
use cadence_core::phase::{PhaseKind, PhaseRecord};
use cadence_core::planner::{BlockState, DayProgress, PauseInterval, plan};
use cadence_core::pomodoro::PomodoroSession;
use cadence_core::progress_json::{parse_progress, serialize_progress};
use cadence_core::restore::{RestoreRefusal, restore_block, restore_refusal, skip_block};
use cadence_core::summary::worked_minutes;
use cadence_core::time::{Date, Instant, Minutes, Seconds, TimePoint, time_of_day};

const DAY: Date = Date::constant(2026, 9, 24);

fn at(hours: i32, minutes: i32) -> TimePoint {
    TimePoint::new(DAY, time_of_day(hours, minutes))
}

fn instant(hours: i32, minutes: i32) -> Instant {
    at(hours, minutes).instant()
}

fn sod(hours: i64, minutes: i64) -> Seconds {
    Seconds::new(hours * 3600 + minutes * 60)
}

fn mins(value: i32) -> Minutes {
    Minutes::new(value)
}

fn anchored_pomodoros(id: &str, start: Minutes, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Anchored,
        start: Some(start),
        duration: Some(mins(duration)),
        pomodoro: Some(PomodoroPlan::default()),
        ..BlockTemplate::default()
    }
}

fn flexible(id: &str, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Flexible,
        duration: Some(mins(duration)),
        ..BlockTemplate::default()
    }
}

fn flexible_pomodoros(id: &str, count: u32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Flexible,
        pomodoro: Some(PomodoroPlan {
            count: Some(count),
            ..PomodoroPlan::default()
        }),
        ..BlockTemplate::default()
    }
}

fn soft(id: &str, earliest: Minutes, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Soft,
        start: Some(earliest),
        duration: Some(mins(duration)),
        ..BlockTemplate::default()
    }
}

fn weekday() -> DayTemplate {
    DayTemplate {
        day_start: time_of_day(8, 30),
        day_cutoff: time_of_day(23, 0),
        blocks: vec![
            anchored_pomodoros("work", time_of_day(8, 30), 390),
            flexible("lunch", 60),
            flexible_pomodoros("french", 2),
            flexible_pomodoros("logic", 1),
            soft("reading", time_of_day(21, 0), 30),
        ],
        ..Default::default()
    }
}

fn work_running() -> DayProgress {
    let mut progress = DayProgress::default();
    let work = progress.block_mut(0);
    work.actual_start = Some(time_of_day(8, 30));
    work.phases = vec![
        PhaseRecord::new(PhaseKind::Focus, 0, sod(8, 30), Some(sod(8, 55))),
        PhaseRecord::new(PhaseKind::ShortBreak, 0, sod(8, 55), Some(sod(9, 0))),
        PhaseRecord::new(PhaseKind::Focus, 1, sod(9, 0), Some(sod(9, 25))),
        PhaseRecord::new(PhaseKind::ShortBreak, 1, sod(9, 25), Some(sod(9, 30))),
        PhaseRecord::new(PhaseKind::Focus, 2, sod(9, 30), None),
    ];
    progress
}

fn work_skipped_at_12_05_and_restored_at_12_10() -> (DayTemplate, DayProgress) {
    let day = weekday();
    let mut progress = work_running();
    skip_block(progress.block_mut(0), instant(12, 5));
    let result = restore_block(&day, &mut progress, 0, instant(12, 10)).expect("restorable");
    assert_eq!(result.pomodoro_count, Some(5));
    (day, progress)
}

#[test]
fn skipping_a_running_block_closes_its_records_and_stamps_the_skip() {
    let mut progress = work_running();
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(12, 0),
        end: None,
    });

    skip_block(progress.block_mut(0), instant(12, 5));

    let work = progress.block(0).expect("work progress");
    assert!(work.skipped);
    assert_eq!(work.skips.len(), 1);
    assert_eq!(work.skips[0].at, time_of_day(12, 5));
    assert_eq!(work.skips[0].restored_at, None);
    assert_eq!(work.pauses[0].end, Some(time_of_day(12, 5)));
    assert_eq!(work.phases.len(), 5);
    assert_eq!(work.phases[4].end, Some(sod(12, 5)));
    assert_eq!(
        plan(&weekday(), &progress, at(12, 5)).blocks[0].state,
        BlockState::Skipped
    );
}

#[test]
fn an_anchored_block_restored_mid_window_continues_from_now_with_the_time_left() {
    let day = weekday();
    let mut progress = work_running();
    skip_block(progress.block_mut(0), instant(12, 5));

    assert_eq!(restore_refusal(&day, &progress, 0, at(12, 10)), None);
    let result = restore_block(&day, &mut progress, 0, instant(12, 10)).expect("restorable");

    let work = progress.block(0).expect("work progress");
    assert!(!work.skipped);
    assert_eq!(work.skips.len(), 1);
    assert_eq!(work.skips[0].restored_at, Some(time_of_day(12, 10)));
    assert_eq!(work.actual_start, Some(time_of_day(8, 30)));
    assert_eq!(work.phases.len(), 5);
    assert_eq!(work.phases[4].end, Some(sod(12, 5)));

    let planned = plan(&day, &progress, at(12, 10));
    assert_eq!(planned.blocks[0].state, BlockState::Active);
    assert_eq!(planned.blocks[0].start, time_of_day(8, 30));
    assert_eq!(planned.blocks[0].end, time_of_day(15, 0));
    assert_eq!(planned.blocks[1].start, time_of_day(15, 0));

    assert_eq!(result.pomodoro_count, Some(5));
    assert_eq!(work.pomodoro_count, Some(5));
    assert_eq!(result.displaced, None);
}

#[test]
fn the_summary_counts_the_time_before_the_skip_and_nothing_of_the_gap() {
    let (day, progress) = work_skipped_at_12_05_and_restored_at_12_10();
    let planned = plan(&day, &progress, at(12, 10));
    let work = progress.block(0);

    assert_eq!(
        worked_minutes(&planned.blocks[0], work, time_of_day(12, 10)),
        mins(215)
    );
    assert_eq!(
        worked_minutes(&planned.blocks[0], work, time_of_day(13, 0)),
        mins(265)
    );
}

#[test]
fn a_restart_after_a_restore_rebuilds_the_recalculated_session_not_the_templates() {
    let (day, progress) = work_skipped_at_12_05_and_restored_at_12_10();
    let mut later = progress.block(0).expect("work progress").clone();
    later
        .phases
        .push(PhaseRecord::new(PhaseKind::Focus, 0, sod(12, 10), None));

    let session =
        PomodoroSession::restore(&day.blocks[0], &later.phases, DAY, later.pomodoro_count)
            .expect("a session to restore");

    assert_eq!(session.total_count(), 5);
    assert_eq!(session.current_index(), 0);
    assert_eq!(session.remaining(instant(12, 20)), Seconds::from(mins(15)));
}

#[test]
fn skipped_minutes_never_count_as_completed_work() {
    let (day, mut progress) = work_skipped_at_12_05_and_restored_at_12_10();
    progress.block_mut(0).actual_end = Some(time_of_day(15, 0));

    let done = plan(&day, &progress, at(15, 0));

    assert_eq!(done.blocks[0].state, BlockState::Done);
    assert_eq!(done.completed_minutes(&progress), mins(385));
    assert_eq!(
        worked_minutes(&done.blocks[0], progress.block(0), time_of_day(15, 0)),
        mins(385)
    );
}

#[test]
fn an_anchored_block_that_was_never_started_is_restored_as_running_from_now() {
    let day = weekday();
    let mut progress = DayProgress::default();
    skip_block(progress.block_mut(0), instant(9, 0));

    let result = restore_block(&day, &mut progress, 0, instant(9, 10)).expect("restorable");

    assert_eq!(
        progress.block(0).and_then(|work| work.actual_start),
        Some(time_of_day(9, 10))
    );
    assert_eq!(result.pomodoro_count, Some(11));
    assert_eq!(
        plan(&day, &progress, at(9, 10)).blocks[0].state,
        BlockState::Active
    );
}

#[test]
fn a_restore_is_refused_for_an_anchored_block_past_its_end() {
    let day = weekday();
    let mut progress = work_running();
    skip_block(progress.block_mut(0), instant(14, 50));

    assert_eq!(restore_refusal(&day, &progress, 0, at(14, 59)), None);
    assert_eq!(
        restore_refusal(&day, &progress, 0, at(15, 0)),
        Some(RestoreRefusal::WindowClosed)
    );
    let before = progress.clone();
    assert_eq!(
        restore_block(&day, &mut progress, 0, instant(15, 30)),
        Err(RestoreRefusal::WindowClosed)
    );
    assert_eq!(progress, before);
}

#[test]
fn a_finished_pause_stretches_the_restore_window_like_it_stretches_the_block() {
    let day = weekday();
    let mut progress = work_running();
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(10, 0),
        end: Some(time_of_day(10, 20)),
    });
    skip_block(progress.block_mut(0), instant(14, 50));

    assert_eq!(restore_refusal(&day, &progress, 0, at(15, 10)), None);
    assert_eq!(
        restore_refusal(&day, &progress, 0, at(15, 20)),
        Some(RestoreRefusal::WindowClosed)
    );
}

#[test]
fn a_restore_is_refused_for_any_block_after_the_cutoff() {
    let day = weekday();
    let mut progress = DayProgress::default();
    skip_block(progress.block_mut(1), instant(12, 0));
    skip_block(progress.block_mut(4), instant(12, 0));

    for index in [1, 4] {
        assert_eq!(restore_refusal(&day, &progress, index, at(22, 59)), None);
        assert_eq!(
            restore_refusal(&day, &progress, index, at(23, 0)),
            Some(RestoreRefusal::WindowClosed)
        );
    }
}

#[test]
fn a_restore_is_refused_for_a_block_not_skipped_or_denied_after_its_time() {
    let day = weekday();
    let mut progress = DayProgress::default();

    assert_eq!(
        restore_refusal(&day, &progress, 1, at(12, 0)),
        Some(RestoreRefusal::NotSkipped)
    );
    assert_eq!(
        restore_refusal(&day, &progress, 9, at(12, 0)),
        Some(RestoreRefusal::NotSkipped)
    );
    progress.block_mut(0).confirmed = Some(false);
    assert_eq!(
        restore_refusal(&day, &progress, 0, at(15, 20)),
        Some(RestoreRefusal::WindowClosed)
    );
}

#[test]
fn a_flexible_block_skipped_before_its_turn_rejoins_the_queue_in_template_order() {
    let day = weekday();
    let mut progress = DayProgress::default();
    skip_block(progress.block_mut(1), instant(11, 50));
    assert_eq!(
        plan(&day, &progress, at(12, 0)).blocks[2].start,
        time_of_day(15, 0)
    );

    let result = restore_block(&day, &mut progress, 1, instant(12, 0)).expect("restorable");

    assert_eq!(result.pomodoro_count, None);
    assert_eq!(result.displaced, None);
    let planned = plan(&day, &progress, at(12, 0));
    assert_eq!(planned.blocks[1].state, BlockState::Upcoming);
    assert_eq!(planned.blocks[1].start, time_of_day(15, 0));
    assert_eq!(planned.blocks[2].start, time_of_day(16, 0));
}

#[test]
fn a_flexible_block_skipped_while_running_waits_again_from_now_with_its_phases_kept() {
    let day = weekday();
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(8, 30));
    progress.block_mut(0).actual_end = Some(time_of_day(15, 0));
    progress.block_mut(2).actual_start = Some(time_of_day(15, 0));
    progress
        .block_mut(2)
        .phases
        .push(PhaseRecord::new(PhaseKind::Focus, 0, sod(15, 0), None));
    skip_block(progress.block_mut(2), instant(15, 20));

    restore_block(&day, &mut progress, 2, instant(15, 30)).expect("restorable");

    let french = progress.block(2).expect("french progress");
    assert_eq!(french.actual_start, None);
    assert_eq!(french.pauses, []);
    assert_eq!(french.phases.len(), 1);
    assert_eq!(french.phases[0].end, Some(sod(15, 20)));
    let planned = plan(&day, &progress, at(15, 30));
    assert_eq!(planned.blocks[1].start, time_of_day(15, 30));
    assert_eq!(planned.blocks[2].state, BlockState::Upcoming);
    assert_eq!(planned.blocks[2].start, time_of_day(16, 30));
}

#[test]
fn a_postponed_block_restored_takes_its_template_place_again() {
    let day = weekday();
    let mut progress = DayProgress::default();
    progress.block_mut(1).postponed = true;
    skip_block(progress.block_mut(1), instant(12, 0));

    restore_block(&day, &mut progress, 1, instant(12, 10)).expect("restorable");

    assert!(!progress.block(1).expect("lunch progress").postponed);
    assert_eq!(
        plan(&day, &progress, at(12, 10)).blocks[1].start,
        time_of_day(15, 0)
    );
}

#[test]
fn a_restored_block_that_no_longer_fits_shows_it_like_any_other() {
    let mut late = weekday();
    late.blocks[1].duration = Some(mins(600));
    let mut progress = DayProgress::default();
    skip_block(progress.block_mut(1), instant(12, 0));

    restore_block(&late, &mut progress, 1, instant(12, 10)).expect("restorable");

    assert_eq!(
        plan(&late, &progress, at(12, 10)).blocks[1].state,
        BlockState::DoesNotFit
    );
}

#[test]
fn restoring_an_anchored_block_returns_the_flexible_block_that_took_its_window_to_upcoming() {
    let day = weekday();
    let mut progress = work_running();
    skip_block(progress.block_mut(0), instant(12, 5));
    assert_eq!(
        plan(&day, &progress, at(12, 5)).blocks[1].start,
        time_of_day(12, 5)
    );
    let lunch = progress.block_mut(1);
    lunch.actual_start = Some(time_of_day(12, 5));
    lunch.pauses.push(PauseInterval {
        start: time_of_day(12, 15),
        end: None,
    });
    lunch
        .phases
        .push(PhaseRecord::new(PhaseKind::Focus, 0, sod(12, 5), None));
    assert_eq!(
        plan(&day, &progress, at(12, 20)).blocks[1].state,
        BlockState::Active
    );

    let result = restore_block(&day, &mut progress, 0, instant(12, 20)).expect("restorable");

    assert_eq!(result.displaced, Some(1));
    let lunch = progress.block(1).expect("lunch progress");
    assert_eq!(lunch.actual_start, None);
    assert_eq!(lunch.actual_end, None);
    assert_eq!(lunch.pauses, []);
    assert_eq!(lunch.phases.len(), 1);
    assert_eq!(lunch.phases[0].end, Some(sod(12, 20)));
    assert_eq!(lunch.phases[0].pauses, []);

    let planned = plan(&day, &progress, at(12, 20));
    assert_eq!(planned.blocks[0].state, BlockState::Active);
    assert_eq!(planned.blocks[0].end, time_of_day(15, 0));
    assert_eq!(planned.blocks[1].state, BlockState::Upcoming);
    assert_eq!(planned.blocks[1].start, time_of_day(15, 0));
    assert_eq!(planned.blocks[2].start, time_of_day(16, 0));
    assert_eq!(result.pomodoro_count, Some(5));
}

#[test]
fn restoring_an_anchored_block_before_its_window_leaves_a_running_flexible_block_alone() {
    let day = weekday();
    let mut early = DayProgress::default();
    skip_block(early.block_mut(0), instant(8, 0));
    early.block_mut(1).actual_start = Some(time_of_day(8, 0));

    let result = restore_block(&day, &mut early, 0, instant(8, 10)).expect("restorable");

    assert_eq!(result.displaced, None);
    assert_eq!(
        early.block(1).and_then(|lunch| lunch.actual_start),
        Some(time_of_day(8, 0))
    );
    assert_eq!(early.block(0).and_then(|work| work.actual_start), None);
    assert_eq!(
        plan(&day, &early, at(8, 10)).blocks[0].state,
        BlockState::Upcoming
    );
}

#[test]
fn a_skip_survives_the_progress_file_while_still_skipped() {
    let day = weekday();
    let mut progress = work_running();
    skip_block(progress.block_mut(0), instant(12, 5));

    let reloaded =
        parse_progress(&serialize_progress(&progress).expect("serializable")).expect("parsable");

    assert_eq!(reloaded, progress);
    assert_eq!(
        plan(&day, &reloaded, at(12, 8)).blocks[0].state,
        BlockState::Skipped
    );
    assert_eq!(restore_refusal(&day, &reloaded, 0, at(12, 8)), None);
}

#[test]
fn a_skip_and_its_restore_survive_the_progress_file() {
    let (day, progress) = work_skipped_at_12_05_and_restored_at_12_10();

    let reloaded =
        parse_progress(&serialize_progress(&progress).expect("serializable")).expect("parsable");

    assert_eq!(reloaded, progress);
    let work = reloaded.block(0).expect("work progress");
    assert_eq!(work.pomodoro_count, Some(5));
    assert_eq!(work.skips[0].restored_at, Some(time_of_day(12, 10)));
    let planned = plan(&day, &reloaded, at(12, 20));
    assert_eq!(planned, plan(&day, &progress, at(12, 20)));
    assert_eq!(
        worked_minutes(&planned.blocks[0], Some(work), time_of_day(12, 20)),
        mins(225)
    );
}

#[test]
fn a_skip_without_a_recorded_time_still_restores() {
    let day = weekday();
    let mut progress =
        parse_progress(r#"{"version": 1, "blocks": {"0": {"actualStart": 510, "skipped": true}}}"#)
            .expect("parsable");
    assert_eq!(progress.block(0).expect("work progress").skips, []);

    restore_block(&day, &mut progress, 0, instant(12, 10)).expect("restorable");

    let work = progress.block(0).expect("work progress");
    assert!(!work.skipped);
    assert_eq!(work.skips, []);
    let planned = plan(&day, &progress, at(12, 10));
    assert_eq!(planned.blocks[0].state, BlockState::Active);
    assert_eq!(
        worked_minutes(&planned.blocks[0], Some(work), time_of_day(12, 10)),
        mins(220)
    );
}

#[test]
fn an_ending_soon_alarm_already_fired_does_not_repeat_after_a_restore() {
    let day = weekday();
    let mut scheduler = AlarmScheduler::default();
    let mut progress = work_running();
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(14, 54)),
        &progress,
        &[],
        instant(14, 54),
    );
    let alarms = scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(14, 55)),
        &progress,
        &[],
        instant(14, 55),
    );
    assert_eq!(alarms.len(), 1);
    assert_eq!(alarms[0].kind, AlarmKind::BlockEndingSoon);

    skip_block(progress.block_mut(0), instant(14, 56));
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(14, 56)),
        &progress,
        &[],
        instant(14, 56),
    );
    restore_block(&day, &mut progress, 0, instant(14, 57)).expect("restorable");
    scheduler.rearm(0);

    for minute in [57, 58] {
        let now = at(14, minute);
        assert_eq!(
            scheduler.evaluate(
                &day,
                &plan(&day, &progress, now),
                &progress,
                &[],
                now.instant()
            ),
            []
        );
    }
}

#[test]
fn an_ending_soon_alarm_still_ahead_fires_once_after_a_restore() {
    let day = weekday();
    let mut scheduler = AlarmScheduler::default();
    let mut progress = work_running();
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(12, 4)),
        &progress,
        &[],
        instant(12, 4),
    );
    skip_block(progress.block_mut(0), instant(12, 5));
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(12, 5)),
        &progress,
        &[],
        instant(12, 5),
    );
    restore_block(&day, &mut progress, 0, instant(12, 10)).expect("restorable");
    scheduler.rearm(0);
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(12, 10)),
        &progress,
        &[],
        instant(12, 10),
    );
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(14, 54)),
        &progress,
        &[],
        instant(14, 54),
    );

    let alarms = scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(14, 55)),
        &progress,
        &[],
        instant(14, 55),
    );

    assert_eq!(alarms.len(), 1);
    assert_eq!(alarms[0].kind, AlarmKind::BlockEndingSoon);
    assert_eq!(alarms[0].block_index, Some(0));
}

#[test]
fn a_soft_block_restored_gets_its_reminder_again() {
    let day = weekday();
    let mut scheduler = AlarmScheduler::default();
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(true);
    for index in 1..4 {
        progress.block_mut(index).actual_start = Some(time_of_day(15, 0));
        progress.block_mut(index).actual_end = Some(time_of_day(15, 5));
    }
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(20, 59)),
        &progress,
        &[],
        instant(20, 59),
    );
    let alarms = scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(21, 0)),
        &progress,
        &[],
        instant(21, 0),
    );
    assert_eq!(alarms.len(), 1);
    assert_eq!(alarms[0].kind, AlarmKind::SoftReminder);

    skip_block(progress.block_mut(4), instant(21, 2));
    scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(21, 2)),
        &progress,
        &[],
        instant(21, 2),
    );
    assert_eq!(restore_refusal(&day, &progress, 4, at(21, 5)), None);
    restore_block(&day, &mut progress, 4, instant(21, 5)).expect("restorable");
    scheduler.rearm(4);

    let alarms = scheduler.evaluate(
        &day,
        &plan(&day, &progress, at(21, 5)),
        &progress,
        &[],
        instant(21, 5),
    );
    assert_eq!(alarms.len(), 1);
    assert_eq!(alarms[0].kind, AlarmKind::SoftReminder);
    assert_eq!(alarms[0].block_index, Some(4));
    assert_eq!(
        scheduler.evaluate(
            &day,
            &plan(&day, &progress, at(21, 6)),
            &progress,
            &[],
            instant(21, 6)
        ),
        []
    );
}
