use cadence_core::activity::Activity;
use cadence_core::block::{BlockKind, BlockTemplate, DayTemplate};
use cadence_core::planner::{DayProgress, PauseInterval, plan};
use cadence_core::summary::{summarize_activity, summary_activity};
use cadence_core::time::{Date, Minutes, TimePoint, time_of_day};

const DAY: Date = Date::constant(2026, 9, 23);

fn at(hours: i32, minutes: i32) -> TimePoint {
    TimePoint::new(DAY, time_of_day(hours, minutes))
}

fn block(id: &str, kind: BlockKind, start: Option<Minutes>, duration: i32) -> BlockTemplate {
    BlockTemplate {
        activity_id: id.into(),
        kind,
        start,
        duration: Some(Minutes::new(duration)),
        ..BlockTemplate::default()
    }
}

fn weekday() -> DayTemplate {
    DayTemplate {
        day_start: time_of_day(8, 30),
        blocks: vec![
            block("work", BlockKind::Anchored, Some(time_of_day(8, 30)), 390),
            block("lunch", BlockKind::Flexible, None, 60),
            block("french", BlockKind::Flexible, None, 55),
            block("logic", BlockKind::Flexible, None, 25),
            block("reading", BlockKind::Soft, Some(time_of_day(21, 0)), 30),
        ],
        ..DayTemplate::default()
    }
}

fn activity(id: &str, name: &str, color: &str) -> Activity {
    Activity {
        id: id.into(),
        name: name.into(),
        color: color.into(),
        category: None,
    }
}

fn activities() -> Vec<Activity> {
    vec![
        activity("work", "Work", "#D6FF3F"),
        activity("lunch", "Lunch", "#FF6B3D"),
        activity("french", "French", "#7FB8FF"),
        activity("logic", "Logic", "#C9A0FF"),
        activity("reading", "Reading", "#F2F0EA"),
    ]
}

#[test]
fn the_summary_follows_the_activity_called_work() {
    assert_eq!(
        summary_activity(&weekday(), &activities()).as_deref(),
        Some("work")
    );
}

#[test]
fn without_an_activity_called_work_the_one_with_the_most_template_time_wins() {
    let mut day = weekday();
    day.blocks[0].activity_id = "deep".into();
    let mut renamed = activities();
    renamed[0] = activity("deep", "Deep focus", "#D6FF3F");

    assert_eq!(summary_activity(&day, &renamed).as_deref(), Some("deep"));
}

#[test]
fn an_activity_named_work_matches_whatever_its_id_and_case() {
    let mut day = weekday();
    day.blocks[0].activity_id = "job".into();
    let mut renamed = activities();
    renamed[0] = activity("job", "WORK", "#D6FF3F");
    day.blocks[2].duration = Some(Minutes::new(600));

    assert_eq!(summary_activity(&day, &renamed).as_deref(), Some("job"));
}

#[test]
fn a_day_without_blocks_has_no_summary_activity() {
    assert_eq!(
        summary_activity(&DayTemplate::default(), &activities()),
        None
    );
}

#[test]
fn the_target_is_the_template_length_whatever_the_actual_end() {
    let day = weekday();
    let mut progress = DayProgress {
        actual_day_start: Some(time_of_day(8, 35)),
        ..DayProgress::default()
    };
    progress.block_mut(0).actual_start = Some(time_of_day(8, 35));
    progress.block_mut(0).actual_end = Some(time_of_day(14, 45));
    progress.block_mut(1).skipped = true;
    progress.block_mut(2).skipped = true;
    progress.block_mut(3).actual_start = Some(time_of_day(16, 52));
    let now = at(16, 53);

    let planned = plan(&day, &progress, now);
    let summary = summarize_activity(&day, &planned, &progress, "work", now.minute_of_day);

    assert_eq!(summary.done, Minutes::new(375));
    assert_eq!(summary.target, Minutes::new(390));
}

#[test]
fn a_running_block_counts_its_elapsed_time_without_pauses() {
    let day = weekday();
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(8, 30));
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(9, 0),
        end: Some(time_of_day(9, 10)),
    });
    let now = at(10, 0);

    let planned = plan(&day, &progress, now);
    let summary = summarize_activity(&day, &planned, &progress, "work", now.minute_of_day);

    assert_eq!(summary.done, Minutes::new(80));
    assert_eq!(summary.target, Minutes::new(390));
}

#[test]
fn a_finished_block_keeps_its_pauses_out_of_the_worked_time() {
    let day = weekday();
    let mut progress = DayProgress::default();
    progress.block_mut(0).actual_start = Some(time_of_day(8, 30));
    progress.block_mut(0).pauses.push(PauseInterval {
        start: time_of_day(9, 0),
        end: Some(time_of_day(9, 10)),
    });
    progress.block_mut(0).actual_end = Some(time_of_day(10, 0));
    let now = at(11, 0);

    let planned = plan(&day, &progress, now);
    let summary = summarize_activity(&day, &planned, &progress, "work", now.minute_of_day);

    assert_eq!(summary.done, Minutes::new(80));
}

#[test]
fn untouched_and_skipped_blocks_count_nothing_but_keep_the_target() {
    let mut day = weekday();
    day.blocks
        .push(block("work", BlockKind::Flexible, None, 60));
    let mut progress = DayProgress::default();
    progress.block_mut(5).skipped = true;
    let now = at(8, 0);

    let planned = plan(&day, &progress, now);
    let summary = summarize_activity(&day, &planned, &progress, "work", now.minute_of_day);

    assert_eq!(summary.done, Minutes::ZERO);
    assert_eq!(summary.target, Minutes::new(450));
}
