#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use cadence_core::block::BlockKind;
use cadence_day::{BlockStateName, MemoryProgressStore};
use common::{Harness, MONDAY, SATURDAY, TestClock, anchored, flexible, monday, monday_only};

#[test]
fn a_weekday_without_template_is_a_free_day() {
    let clock = TestClock::at(SATURDAY, 10, 0, 0);
    let mut harness = Harness::new(clock, monday_only(&flexible("work", 60)));
    harness.controller.tick();
    let view = harness.controller.view();
    assert!(view.free_day);
    assert_eq!(view.date, "2026-12-12");
    assert_eq!(view.weekday, "sat");
    assert_eq!(view.now, 600);
    assert_eq!(view.blocks.len(), 0);
    assert_eq!(view.current, None);
    assert!(!view.actions.can_start);
    assert!(!view.actions.can_skip);
    assert_eq!(view.summary.target_minutes, 0);
    assert_eq!(view.prompt, None);
}

#[test]
fn no_template_at_all_is_a_free_day_that_reports_the_template_error() {
    let clock = TestClock::at(MONDAY, 9, 0, 0);
    let controller = cadence_day::DayController::new(
        Box::new(clock),
        Box::new(MemoryProgressStore::default()),
        None,
        Some("template has 1 problem".to_owned()),
    );
    let view = controller.view();
    assert!(view.free_day);
    assert_eq!(view.weekday, "mon");
    assert_eq!(
        view.template_error.as_deref(),
        Some("template has 1 problem")
    );
}

#[test]
fn blocks_follow_the_day_start_in_sequence() {
    let blocks = [
        flexible("work", 60),
        flexible("french", 30),
        anchored("lunch", "09:30", 30),
    ]
    .join(",");
    let harness = Harness::new(TestClock::at(MONDAY, 8, 0, 0), monday_only(&blocks));
    let view = harness.controller.view();
    assert!(!view.free_day);
    let spans: Vec<(u32, u32)> = view
        .blocks
        .iter()
        .map(|block| (block.start, block.end))
        .collect();
    assert_eq!(spans, vec![(480, 540), (540, 570), (570, 600)]);
    assert_eq!(view.blocks[0].name, "Work");
    assert_eq!(view.blocks[0].activity_id, "work");
    assert_eq!(view.blocks[2].kind, BlockKind::Anchored);
    assert!(view.blocks[0].current);
    assert_eq!(view.current.as_ref().map(|current| current.index), Some(0));
    assert_eq!(view.summary.target_minutes, 60);
}

#[test]
fn flexible_blocks_shift_when_the_day_starts_late_and_jump_over_anchored_ones() {
    let blocks = [
        flexible("work", 60),
        flexible("french", 30),
        anchored("lunch", "09:30", 30),
    ]
    .join(",");
    let mut harness = Harness::new(TestClock::at(MONDAY, 8, 0, 0), monday_only(&blocks));
    harness.jump(monday(8, 20));
    let view = harness.controller.view();
    let spans: Vec<(u32, u32)> = view
        .blocks
        .iter()
        .map(|block| (block.start, block.end))
        .collect();
    assert_eq!(spans, vec![(500, 560), (600, 630), (570, 600)]);
    assert_eq!(view.blocks[0].state, BlockStateName::Upcoming);
    assert_eq!(
        view.current
            .as_ref()
            .map(|current| current.remaining_seconds),
        Some(0)
    );
}

#[test]
fn the_current_block_counts_down_to_its_start() {
    let harness = Harness::new(
        TestClock::at(MONDAY, 8, 0, 0),
        monday_only(&anchored("work", "09:00", 60)),
    );
    let view = harness.controller.view();
    let current = view.current.expect("the anchored block is next");
    assert_eq!(current.remaining_seconds, 3600);
    assert!(!current.running);
    assert_eq!(view.blocks[0].state, BlockStateName::Upcoming);
}

#[test]
fn a_new_document_applies_to_today_at_once() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 8, 0, 0),
        monday_only(&flexible("work", 60)),
    );
    harness.controller.start();
    let replacement = monday_only(&[flexible("work", 90), flexible("french", 30)].join(","));
    harness
        .controller
        .set_document(Some(replacement), Some("warning".to_owned()));
    let view = harness.controller.view();
    assert_eq!(view.blocks.len(), 2);
    assert_eq!(view.blocks[0].end, 570);
    assert_eq!(view.blocks[0].state, BlockStateName::Active);
    assert_eq!(view.template_error.as_deref(), Some("warning"));

    harness.controller.set_document(None, None);
    assert!(harness.controller.view().free_day);
}
