#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_core::block::{BlockKind, BlockTemplate, DayTemplate, PomodoroPlan, WeekTemplate};
use cadence_core::planner::{BlockState, DayPlan, DayProgress, PauseInterval, plan, plan_date};
use cadence_core::time::{Date, Minutes, TimePoint, Weekday, parse_time_of_day, time_of_day};

const DAY: Date = Date::constant(2026, 9, 22);

fn at(hours: i32, minutes: i32) -> TimePoint {
    TimePoint::new(DAY, time_of_day(hours, minutes))
}

fn mins(value: i32) -> Minutes {
    Minutes::new(value)
}

fn anchored(id: &str, start: Minutes, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind: BlockKind::Anchored,
        start: Some(start),
        duration: Some(mins(duration)),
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
        pushups_on_break: true,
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
            anchored("work", time_of_day(8, 30), 390),
            flexible("lunch", 60),
            flexible_pomodoros("french", 2),
            flexible_pomodoros("logic", 1),
            soft("reading", time_of_day(21, 0), 30),
        ],
        ..Default::default()
    }
}

fn day_of(day_start: Minutes, blocks: Vec<BlockTemplate>) -> DayTemplate {
    DayTemplate {
        day_start,
        blocks,
        ..DayTemplate::default()
    }
}

fn expect_block(result: &DayPlan, index: usize, start: Minutes, end: Minutes, state: BlockState) {
    let block = &result.blocks[index];
    assert_eq!(block.template_index, index, "block {index}");
    assert_eq!(block.start, start, "start of block {index}");
    assert_eq!(block.end, end, "end of block {index}");
    assert_eq!(block.state, state, "state of block {index}");
}

#[test]
fn an_untouched_day_at_day_start_matches_the_template() {
    let result = plan(&weekday(), &DayProgress::default(), at(8, 30));

    assert_eq!(result.blocks.len(), 5);
    expect_block(
        &result,
        0,
        time_of_day(8, 30),
        time_of_day(15, 0),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(15, 0),
        time_of_day(16, 0),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        2,
        time_of_day(16, 0),
        time_of_day(16, 55),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        3,
        time_of_day(16, 55),
        time_of_day(17, 20),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        4,
        time_of_day(21, 0),
        time_of_day(21, 30),
        BlockState::Upcoming,
    );
    assert!(!result.does_not_fit());
}

#[test]
fn a_late_day_start_shifts_flexible_blocks_and_leaves_anchored_blocks_alone() {
    let day = day_of(
        time_of_day(8, 0),
        vec![
            flexible("warmup", 60),
            anchored("standup", time_of_day(12, 0), 60),
            flexible("review", 30),
        ],
    );
    let progress = DayProgress {
        actual_day_start: Some(time_of_day(9, 0)),
        ..DayProgress::default()
    };

    let result = plan(&day, &progress, at(9, 0));

    expect_block(
        &result,
        0,
        time_of_day(9, 0),
        time_of_day(10, 0),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        1,
        time_of_day(12, 0),
        time_of_day(13, 0),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        2,
        time_of_day(13, 0),
        time_of_day(13, 30),
        BlockState::Upcoming,
    );
}

fn fixed_starts_and_a_sequence() -> DayTemplate {
    day_of(
        time_of_day(8, 0),
        vec![
            anchored("standup", time_of_day(8, 0), 30),
            flexible("deep", 120),
            anchored("meeting", time_of_day(12, 0), 60),
            flexible("mail", 30),
            flexible("review", 45),
        ],
    )
}

fn deep_work_started_late() -> DayProgress {
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(true);
    progress.block_mut(1).actual_start = Some(time_of_day(9, 0));
    progress
}

fn clock(text: &str) -> Minutes {
    parse_time_of_day(text).expect("a time of day")
}

fn expect_schedule(result: &DayPlan, expected: &[(usize, &str, &str, BlockState)]) {
    for &(index, start, end, state) in expected {
        expect_block(result, index, clock(start), clock(end), state);
    }
}

#[test]
fn a_fixed_start_and_a_sequence_follow_the_template_when_on_time() {
    let result = plan(
        &fixed_starts_and_a_sequence(),
        &DayProgress::default(),
        at(8, 0),
    );

    expect_schedule(
        &result,
        &[
            (0, "08:00", "08:30", BlockState::Active),
            (1, "08:30", "10:30", BlockState::Upcoming),
            (2, "12:00", "13:00", BlockState::Upcoming),
            (3, "13:00", "13:30", BlockState::Upcoming),
            (4, "13:30", "14:15", BlockState::Upcoming),
        ],
    );
}

#[test]
fn a_block_running_late_stretches_to_now_while_the_fixed_start_after_it_holds() {
    let result = plan(
        &fixed_starts_and_a_sequence(),
        &deep_work_started_late(),
        at(11, 50),
    );

    expect_schedule(
        &result,
        &[
            (0, "08:00", "08:30", BlockState::Done),
            (1, "09:00", "11:50", BlockState::Active),
            (2, "12:00", "13:00", BlockState::Upcoming),
            (3, "13:00", "13:30", BlockState::Upcoming),
            (4, "13:30", "14:15", BlockState::Upcoming),
        ],
    );
}

#[test]
fn a_fixed_start_begins_on_the_clock_even_while_the_block_before_it_overruns() {
    let result = plan(
        &fixed_starts_and_a_sequence(),
        &deep_work_started_late(),
        at(12, 40),
    );

    expect_schedule(
        &result,
        &[
            (1, "09:00", "12:40", BlockState::Active),
            (2, "12:00", "13:00", BlockState::Active),
            (3, "13:00", "13:30", BlockState::Upcoming),
            (4, "13:30", "14:15", BlockState::Upcoming),
        ],
    );
}

#[test]
fn the_blocks_in_sequence_shift_forward_once_the_day_runs_past_a_fixed_block() {
    let result = plan(
        &fixed_starts_and_a_sequence(),
        &deep_work_started_late(),
        at(13, 50),
    );

    expect_schedule(
        &result,
        &[
            (1, "09:00", "13:50", BlockState::Active),
            (2, "12:00", "13:00", BlockState::Unconfirmed),
            (3, "13:50", "14:20", BlockState::Upcoming),
            (4, "14:20", "15:05", BlockState::Upcoming),
        ],
    );
}

#[test]
fn a_closed_pause_extends_the_active_block_and_pushes_the_flexible_blocks_after_it() {
    let day = day_of(
        time_of_day(9, 0),
        vec![flexible("deep", 60), flexible("mail", 30)],
    );
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(9, 0));
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(9, 10),
        end: Some(time_of_day(9, 20)),
    });

    let result = plan(&day, &progress, at(9, 25));

    expect_block(
        &result,
        0,
        time_of_day(9, 0),
        time_of_day(10, 10),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(10, 10),
        time_of_day(10, 40),
        BlockState::Upcoming,
    );
}

#[test]
fn a_pause_still_running_counts_up_to_now() {
    let day = day_of(
        time_of_day(9, 0),
        vec![flexible("deep", 60), flexible("mail", 30)],
    );
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(9, 0));
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(9, 10),
        end: None,
    });

    let result = plan(&day, &progress, at(9, 25));

    expect_block(
        &result,
        0,
        time_of_day(9, 0),
        time_of_day(10, 15),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(10, 15),
        time_of_day(10, 45),
        BlockState::Upcoming,
    );
}

#[test]
fn an_extended_anchored_block_moves_its_end_and_reflows_the_chain() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).extended = mins(30);

    let result = plan(&weekday(), &progress, at(8, 30));

    expect_block(
        &result,
        0,
        time_of_day(8, 30),
        time_of_day(15, 30),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(15, 30),
        time_of_day(16, 30),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        2,
        time_of_day(16, 30),
        time_of_day(17, 25),
        BlockState::Upcoming,
    );
}

#[test]
fn a_flexible_block_that_would_overlap_an_anchored_block_moves_entirely_after_it() {
    let day = day_of(
        time_of_day(8, 0),
        vec![
            flexible("writing", 120),
            anchored("meeting", time_of_day(9, 0), 60),
        ],
    );

    let result = plan(&day, &DayProgress::default(), at(8, 0));

    expect_block(
        &result,
        0,
        time_of_day(10, 0),
        time_of_day(12, 0),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        1,
        time_of_day(9, 0),
        time_of_day(10, 0),
        BlockState::Upcoming,
    );
}

#[test]
fn a_skipped_block_leaves_the_chain() {
    let mut progress = DayProgress::default();
    progress.block_mut(1).skipped = true;

    let result = plan(&weekday(), &progress, at(8, 30));

    assert_eq!(result.blocks[1].state, BlockState::Skipped);
    expect_block(
        &result,
        2,
        time_of_day(15, 0),
        time_of_day(15, 55),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        3,
        time_of_day(15, 55),
        time_of_day(16, 20),
        BlockState::Upcoming,
    );
}

#[test]
fn a_postponed_block_moves_to_the_end_of_the_flexible_chain() {
    let mut progress = DayProgress::default();
    progress.block_mut(1).postponed = true;

    let result = plan(&weekday(), &progress, at(8, 30));

    expect_block(
        &result,
        2,
        time_of_day(15, 0),
        time_of_day(15, 55),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        3,
        time_of_day(15, 55),
        time_of_day(16, 20),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        1,
        time_of_day(16, 20),
        time_of_day(17, 20),
        BlockState::Upcoming,
    );
}

#[test]
fn blocks_that_end_after_the_cutoff_do_not_fit() {
    let mut day = weekday();
    day.blocks[1].duration = Some(mins(600));

    let result = plan(&day, &DayProgress::default(), at(8, 30));

    assert_eq!(result.blocks[0].state, BlockState::Active);
    for planned in &result.blocks[1..] {
        assert_eq!(planned.state, BlockState::DoesNotFit, "{planned:?}");
    }
    assert!(result.does_not_fit());
}

#[test]
fn an_active_block_that_will_end_after_the_cutoff_is_flagged_not_marked_does_not_fit() {
    let day = DayTemplate {
        day_start: time_of_day(9, 0),
        day_cutoff: time_of_day(23, 0),
        blocks: vec![flexible("late", 60), flexible("after", 15)],
        ..Default::default()
    };
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(22, 30));

    let result = plan(&day, &progress, at(22, 40));

    expect_block(
        &result,
        0,
        time_of_day(22, 30),
        time_of_day(23, 30),
        BlockState::Active,
    );
    assert!(result.blocks[0].overruns_cutoff);
    assert_eq!(result.overruns_cutoff(), vec![0]);
    assert_eq!(result.blocks[1].state, BlockState::DoesNotFit);
    assert!(!result.blocks[1].overruns_cutoff);
}

#[test]
fn an_active_block_that_ends_in_time_is_not_flagged() {
    let day = DayTemplate {
        day_start: time_of_day(9, 0),
        day_cutoff: time_of_day(23, 0),
        blocks: vec![flexible("late", 60), flexible("after", 15)],
        ..Default::default()
    };
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(21, 0));

    let on_time = plan(&day, &progress, at(21, 10));

    assert_eq!(on_time.blocks[0].state, BlockState::Active);
    assert!(!on_time.blocks[0].overruns_cutoff);
    assert_eq!(on_time.overruns_cutoff(), Vec::<usize>::new());
    assert!(!on_time.does_not_fit());
}

fn reading_first() -> DayTemplate {
    day_of(
        time_of_day(8, 0),
        vec![
            soft("reading", time_of_day(8, 0), 30),
            flexible("writing", 60),
            flexible("mail", 15),
        ],
    )
}

#[test]
fn a_soft_block_listed_first_still_comes_after_the_flexible_chain() {
    let result = plan(&reading_first(), &DayProgress::default(), at(8, 0));

    expect_block(
        &result,
        1,
        time_of_day(8, 0),
        time_of_day(9, 0),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        2,
        time_of_day(9, 0),
        time_of_day(9, 15),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        0,
        time_of_day(9, 15),
        time_of_day(9, 45),
        BlockState::Upcoming,
    );
}

#[test]
fn a_soft_block_keeps_its_earliest_start_when_the_chain_finishes_before_it() {
    let mut day = reading_first();
    day.blocks[0].start = Some(time_of_day(11, 0));

    let result = plan(&day, &DayProgress::default(), at(8, 0));

    expect_block(
        &result,
        0,
        time_of_day(11, 0),
        time_of_day(11, 30),
        BlockState::Upcoming,
    );
}

#[test]
fn a_started_soft_block_keeps_its_actual_start_and_never_pushes_other_blocks() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(9, 30));

    let result = plan(&reading_first(), &progress, at(9, 40));

    expect_block(
        &result,
        0,
        time_of_day(9, 30),
        time_of_day(10, 0),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(9, 40),
        time_of_day(10, 40),
        BlockState::Upcoming,
    );
    expect_block(
        &result,
        2,
        time_of_day(10, 40),
        time_of_day(10, 55),
        BlockState::Upcoming,
    );
}

#[test]
fn an_active_block_that_runs_late_pushes_the_blocks_after_it() {
    let day = day_of(
        time_of_day(9, 0),
        vec![flexible("deep", 60), flexible("mail", 30)],
    );
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(9, 0));

    let result = plan(&day, &progress, at(10, 30));

    expect_block(
        &result,
        0,
        time_of_day(9, 0),
        time_of_day(10, 30),
        BlockState::Active,
    );
    expect_block(
        &result,
        1,
        time_of_day(10, 30),
        time_of_day(11, 0),
        BlockState::Upcoming,
    );
}

#[test]
fn an_unstarted_flexible_block_never_starts_in_the_past() {
    let result = plan(&weekday(), &DayProgress::default(), at(15, 20));

    expect_block(
        &result,
        0,
        time_of_day(8, 30),
        time_of_day(15, 0),
        BlockState::Unconfirmed,
    );
    expect_block(
        &result,
        1,
        time_of_day(15, 20),
        time_of_day(16, 20),
        BlockState::Upcoming,
    );
}

#[test]
fn an_untouched_anchored_block_whose_time_has_passed_is_unconfirmed_and_counts_nothing() {
    let result = plan(&weekday(), &DayProgress::default(), at(15, 20));

    assert_eq!(result.blocks[0].state, BlockState::Unconfirmed);
    assert_eq!(result.unconfirmed_blocks(), vec![0]);
    assert_eq!(
        result.completed_minutes(&DayProgress::default()),
        Minutes::ZERO
    );
}

#[test]
fn confirming_an_unconfirmed_block_makes_it_done_with_its_planned_length() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(true);

    let result = plan(&weekday(), &progress, at(15, 20));

    expect_block(
        &result,
        0,
        time_of_day(8, 30),
        time_of_day(15, 0),
        BlockState::Done,
    );
    assert_eq!(result.unconfirmed_blocks(), Vec::<usize>::new());
    assert_eq!(result.completed_minutes(&progress), mins(390));
}

#[test]
fn denying_an_unconfirmed_block_makes_it_skipped() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(false);

    let result = plan(&weekday(), &progress, at(15, 20));

    assert_eq!(result.blocks[0].state, BlockState::Skipped);
    assert_eq!(result.unconfirmed_blocks(), Vec::<usize>::new());
    assert_eq!(result.completed_minutes(&progress), Minutes::ZERO);
}

#[test]
fn an_anchored_block_still_running_at_the_clock_is_active_not_unconfirmed() {
    let result = plan(&weekday(), &DayProgress::default(), at(14, 59));

    assert_eq!(result.blocks[0].state, BlockState::Active);
    assert_eq!(result.unconfirmed_blocks(), Vec::<usize>::new());
}

#[test]
fn flexible_blocks_are_never_unconfirmed() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(true);

    let result = plan(&weekday(), &progress, at(22, 30));

    assert_eq!(result.blocks[1].state, BlockState::DoesNotFit);
    assert_eq!(result.unconfirmed_blocks(), Vec::<usize>::new());
}

#[test]
fn completed_minutes_only_count_blocks_that_are_done() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).confirmed = Some(true);
    progress.block_mut(1).actual_start = Some(time_of_day(15, 0));
    progress.block_mut(1).actual_end = Some(time_of_day(15, 45));
    progress.block_mut(2).actual_start = Some(time_of_day(15, 45));

    let result = plan(&weekday(), &progress, at(16, 0));

    assert_eq!(result.blocks[1].state, BlockState::Done);
    assert_eq!(result.blocks[2].state, BlockState::Active);
    assert_eq!(result.completed_minutes(&progress), mins(390 + 45));
}

#[test]
fn finished_blocks_keep_their_actual_times_and_the_chain_continues_from_them() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(8, 30));
    progress.block_mut(0).actual_end = Some(time_of_day(14, 40));

    let result = plan(&weekday(), &progress, at(14, 40));

    expect_block(
        &result,
        0,
        time_of_day(8, 30),
        time_of_day(14, 40),
        BlockState::Done,
    );
    expect_block(
        &result,
        1,
        time_of_day(14, 40),
        time_of_day(15, 40),
        BlockState::Upcoming,
    );
}

#[test]
fn a_weekend_without_a_template_plans_no_blocks() {
    let mut week = WeekTemplate::default();
    for weekday_of_week in [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ] {
        *week.day_mut(weekday_of_week) = Some(weekday());
    }
    let saturday = Date::constant(2026, 9, 26);
    let sunday = Date::constant(2026, 9, 27);
    assert_eq!(saturday.weekday(), Weekday::Saturday);
    assert_eq!(sunday.weekday(), Weekday::Sunday);

    for date in [saturday, sunday] {
        let result = plan_date(
            &week,
            &DayProgress::default(),
            TimePoint::new(date, time_of_day(10, 0)),
        );
        assert_eq!(result.blocks, []);
        assert!(!result.does_not_fit());
        assert_eq!(result.unconfirmed_blocks(), Vec::<usize>::new());
        assert_eq!(
            result.completed_minutes(&DayProgress::default()),
            Minutes::ZERO
        );
    }

    let tuesday = plan_date(&week, &DayProgress::default(), at(8, 30));
    assert_eq!(
        tuesday,
        plan(&weekday(), &DayProgress::default(), at(8, 30))
    );
}
