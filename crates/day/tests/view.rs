#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod common;

use std::collections::BTreeSet;

use serde_json::Value;

use common::{Harness, MONDAY, TestClock, anchored, monday, monday_only, pomodoro_block};

fn keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .cloned()
        .collect()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn view_on_a_break() -> Value {
    let blocks = [pomodoro_block("work", 2), anchored("lunch", "12:00", 60)].join(",");
    let mut harness = Harness::new(TestClock::at(MONDAY, 8, 0, 0), monday_only(&blocks));
    harness.controller.start();
    harness.run_until(monday(8, 25));
    serde_json::to_value(harness.controller.view()).unwrap()
}

#[test]
fn the_day_view_has_the_agreed_top_level_keys() {
    let json = view_on_a_break();

    assert_eq!(
        keys(&json),
        set(&[
            "date",
            "weekday",
            "now",
            "freeDay",
            "templateError",
            "storageError",
            "blocks",
            "current",
            "actions",
            "summary",
            "doesNotFit",
            "prompt",
        ])
    );
    assert_eq!(json["date"], "2026-12-07");
    assert_eq!(json["weekday"], "mon");
    assert_eq!(json["now"], 505);
    assert_eq!(json["freeDay"], false);
    assert_eq!(json["templateError"], Value::Null);
    assert_eq!(json["storageError"], Value::Null);
    assert_eq!(json["doesNotFit"], false);
}

#[test]
fn a_block_row_has_the_agreed_keys() {
    let json = view_on_a_break();
    let block = &json["blocks"][0];
    assert_eq!(
        keys(block),
        set(&[
            "index",
            "name",
            "activityId",
            "kind",
            "mode",
            "start",
            "end",
            "durationMinutes",
            "state",
            "current",
            "overrunsCutoff",
            "pomodoroCount",
            "canRestore",
            "skippedAt",
            "workedMinutes",
            "pushups",
            "work",
        ])
    );
    assert_eq!(block["work"], true);
    assert_eq!(json["blocks"][1]["work"], false);
    assert_eq!(block["kind"], "flexible");
    assert_eq!(block["mode"], "plain");
    assert_eq!(block["state"], "active");
    assert_eq!(block["skippedAt"], Value::Null);
    assert_eq!(block["workedMinutes"], 25);
    assert_eq!(json["blocks"][1]["kind"], "anchored");
    assert_eq!(json["blocks"][1]["state"], "upcoming");
}

#[test]
fn the_current_block_and_its_pomodoro_have_the_agreed_keys() {
    let json = view_on_a_break();
    let current = &json["current"];
    assert_eq!(
        keys(current),
        set(&[
            "index",
            "name",
            "start",
            "end",
            "running",
            "paused",
            "remainingSeconds",
            "pomodoro",
        ])
    );
    assert_eq!(current["remainingSeconds"], 1800);
    assert_eq!(
        keys(&current["pomodoro"]),
        set(&[
            "index",
            "total",
            "phase",
            "phaseSeconds",
            "remainingSeconds",
            "done",
            "onBreak",
            "nextBreakAt",
        ])
    );
    assert_eq!(current["pomodoro"]["phase"], "shortBreak");
}

#[test]
fn actions_summary_and_prompt_have_the_agreed_keys() {
    let json = view_on_a_break();

    assert_eq!(
        keys(&json["actions"]),
        set(&[
            "canStart",
            "canPause",
            "canResume",
            "canSkip",
            "canPostpone",
            "canFinish",
            "canExtend",
            "canSkipPhase",
        ])
    );
    assert_eq!(
        keys(&json["summary"]),
        set(&["doneMinutes", "targetMinutes", "pushupsToday"])
    );
    assert_eq!(json["summary"]["doneMinutes"], 25);
    assert_eq!(json["summary"]["targetMinutes"], 55);

    let prompt = &json["prompt"];
    assert_eq!(
        keys(prompt),
        set(&[
            "kind",
            "index",
            "name",
            "start",
            "end",
            "phase",
            "pushups",
            "defaultReps",
            "snoozable",
        ])
    );
    assert_eq!(prompt["kind"], "break");
    assert_eq!(prompt["phase"], "shortBreak");
    assert_eq!(prompt["pushups"], true);
}

#[test]
fn state_and_prompt_names_are_camel_case() {
    let mut harness = Harness::new(
        TestClock::at(MONDAY, 13, 30, 0),
        monday_only(&anchored("lunch", "12:00", 60)),
    );
    harness.controller.tick();
    let json = serde_json::to_value(harness.controller.view()).unwrap();
    assert_eq!(json["blocks"][0]["state"], "unconfirmed");
    assert_eq!(json["prompt"]["kind"], "unconfirmed");
    assert_eq!(json["prompt"]["phase"], Value::Null);
    assert_eq!(json["current"], Value::Null);
}
