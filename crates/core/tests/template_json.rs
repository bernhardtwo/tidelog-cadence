#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_core::activity::Activity;
use cadence_core::block::{BlockKind, BlockMode, BlockTemplate, DayTemplate, pomodoro_duration};
use cadence_core::document::DocumentError;
use cadence_core::template_json::{
    Issue, TemplateDocument, TemplateError, ValidationIssue, load_template, parse_template,
    serialize_template, validate,
};
use cadence_core::time::{Minutes, Weekday, time_of_day};

const DEFAULT_TEMPLATE: &str = include_str!("fixtures/default_template.json");

const WEEKDAYS: [Weekday; 5] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
];

fn document_with(blocks: &str, day_cutoff: &str) -> String {
    format!(
        r##"{{"version": 1,
        "activities": [
            {{"id": "a", "name": "A", "color": "#112233"}},
            {{"id": "b", "name": "B", "color": "#445566"}}
        ],
        "week": {{"mon": {{"dayStart": "08:00", "dayCutoff": "{day_cutoff}", "blocks": [{blocks}]}}}}}}"##
    )
}

fn monday_with(blocks: &str) -> String {
    document_with(blocks, "22:00")
}

fn issues_of(json: &str) -> Vec<ValidationIssue> {
    validate(&parse_template(json).expect("a well formed template"))
}

fn messages_of(issues: &[ValidationIssue]) -> Vec<String> {
    issues.iter().map(|issue| issue.issue.to_string()).collect()
}

fn schema_error(json: &str) -> (String, String) {
    match parse_template(json) {
        Err(TemplateError::Document(DocumentError::Schema { path, message })) => (path, message),
        other => panic!("expected a schema error, got {other:?}"),
    }
}

fn monday(document: &TemplateDocument) -> &DayTemplate {
    document.week.day(Weekday::Monday).expect("a Monday")
}

fn default_template() -> TemplateDocument {
    load_template(DEFAULT_TEMPLATE).expect("the default template loads")
}

#[test]
fn the_default_template_describes_the_weekday_from_the_spec() {
    let document = default_template();

    assert_eq!(document.activities.len(), 7);
    assert_eq!(document.activities[0].id, "work");
    assert_eq!(document.activities[4].id, "reading");
    assert_eq!(document.activities[5].id, "review");
    assert_eq!(document.activities[6].id, "study");

    assert!(!document.week.is_free_day(Weekday::Saturday));
    assert!(document.week.is_free_day(Weekday::Sunday));
    for weekday in [Weekday::Monday, Weekday::Wednesday, Weekday::Friday] {
        assert_eq!(document.week.day(weekday), Some(monday(&document)));
    }
    for weekday in [Weekday::Tuesday, Weekday::Thursday] {
        let evening = document.week.day(weekday).expect("an evening day");
        assert_eq!(evening.blocks.len(), 7);
        let study = &evening.blocks[5];
        assert_eq!(study.activity_id, "study");
        assert_eq!(study.kind, BlockKind::Flexible);
        assert_eq!(study.mode, BlockMode::Study);
        assert_eq!(study.duration, Some(Minutes::new(90)));
        assert!(study.pushups_on_break);
        assert_eq!(evening.blocks[6].activity_id, "reading");
    }

    let saturday = document.week.day(Weekday::Saturday).expect("a Saturday");
    assert_eq!(saturday.day_start, time_of_day(10, 0));
    assert_eq!(saturday.blocks.len(), 1);
    assert_eq!(saturday.blocks[0].activity_id, "study");
    assert_eq!(saturday.blocks[0].kind, BlockKind::Anchored);
    assert_eq!(saturday.blocks[0].start, Some(time_of_day(10, 0)));
    assert_eq!(saturday.blocks[0].duration, Some(Minutes::new(180)));
    assert_eq!(saturday.blocks[0].mode, BlockMode::Study);

    let day = monday(&document);
    assert_eq!(day.day_start, time_of_day(8, 30));
    assert_eq!(day.day_cutoff, time_of_day(23, 0));
    assert_eq!(day.blocks.len(), 6);

    let work = &day.blocks[0];
    assert_eq!(work.activity_id, "work");
    assert_eq!(work.kind, BlockKind::Anchored);
    assert_eq!(work.start, Some(time_of_day(8, 30)));
    assert_eq!(work.duration, Some(Minutes::new(390)));
    let plan = work.pomodoro.expect("a pomodoro plan");
    assert_eq!(plan.focus, Minutes::new(25));
    assert_eq!(plan.short_break, Minutes::new(5));
    assert_eq!(plan.long_break, Minutes::new(15));
    assert_eq!(plan.long_break_every, 4);
    assert_eq!(plan.count, None);
    assert_eq!(work.resolved_pomodoro_count(), Some(12));
    assert_eq!(pomodoro_duration(&plan, 12), Minutes::new(375));
    assert!(work.pushups_on_break);

    let lunch = &day.blocks[1];
    assert_eq!(lunch.kind, BlockKind::Flexible);
    assert_eq!(lunch.duration, Some(Minutes::new(60)));
    assert_eq!(lunch.pomodoro, None);
    assert!(!lunch.pushups_on_break);

    let french = &day.blocks[2];
    assert_eq!(french.kind, BlockKind::Flexible);
    assert_eq!(french.resolved_pomodoro_count(), Some(2));
    assert!(french.pushups_on_break);

    let logic = &day.blocks[3];
    assert_eq!(logic.resolved_pomodoro_count(), Some(1));
    assert!(logic.pushups_on_break);

    let review = &day.blocks[4];
    assert_eq!(review.activity_id, "review");
    assert_eq!(review.kind, BlockKind::Flexible);
    assert_eq!(review.mode, BlockMode::Review);
    assert_eq!(review.duration, Some(Minutes::new(20)));

    let reading = &day.blocks[5];
    assert_eq!(reading.kind, BlockKind::Soft);
    assert_eq!(reading.start, Some(time_of_day(21, 0)));
    assert_eq!(reading.duration, Some(Minutes::new(30)));
    assert_eq!(reading.mode, BlockMode::Plain);
}

#[test]
fn the_block_mode_round_trips() {
    let document = parse_template(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 30, "mode": "study"},
           {"activity": "b", "kind": "flexible", "duration": 20, "mode": "review"},
           {"activity": "a", "kind": "flexible", "duration": 10}"#,
    ))
    .expect("a well formed template");
    let blocks = &monday(&document).blocks;
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].mode, BlockMode::Study);
    assert_eq!(blocks[1].mode, BlockMode::Review);
    assert_eq!(blocks[2].mode, BlockMode::Plain);

    let text = serialize_template(&document).expect("serializable");
    assert!(text.contains(r#""mode": "study""#));
    assert!(text.contains(r#""mode": "review""#));
    assert_eq!(text.matches(r#""mode""#).count(), 2);
    assert_eq!(parse_template(&text).expect("parsable"), document);
}

#[test]
fn an_unknown_block_mode_is_a_schema_error() {
    let (path, message) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 30, "mode": "drill"}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].mode");
    assert!(message.contains("drill"), "{message}");
}

#[test]
fn a_template_survives_a_serialize_and_parse_round_trip() {
    let original = default_template();

    let text = serialize_template(&original).expect("serializable");
    let reloaded = load_template(&text).expect("loadable");

    assert_eq!(reloaded, original);
    assert_eq!(serialize_template(&reloaded).expect("serializable"), text);
}

#[test]
fn serialization_writes_the_schema_version_and_omits_free_days() {
    let mut document = TemplateDocument::default();
    document.activities.push(Activity {
        id: "a".into(),
        name: "A".into(),
        color: "#000000".into(),
        category: None,
    });
    *document.week.day_mut(Weekday::Sunday) = Some(DayTemplate {
        day_start: time_of_day(10, 0),
        blocks: vec![BlockTemplate {
            activity_id: "a".into(),
            kind: BlockKind::Soft,
            start: Some(time_of_day(18, 0)),
            duration: Some(Minutes::new(45)),
            ..BlockTemplate::default()
        }],
        ..DayTemplate::default()
    });

    let text = serialize_template(&document).expect("serializable");

    assert!(text.contains(r#""version": 1"#));
    assert!(text.contains(r#""sun""#));
    assert!(!text.contains(r#""mon""#));
    assert!(!text.contains("null"));
    assert!(text.contains(r#""start": "18:00""#));
    assert_eq!(load_template(&text).expect("loadable"), document);
}

#[test]
fn the_weekdays_shorthand_fills_monday_to_friday() {
    let json = r##"{"version": 1,
        "activities": [{"id": "a", "name": "A", "color": "#112233"}],
        "week": {"weekdays": {"dayStart": "09:00", "blocks": [
            {"activity": "a", "kind": "flexible", "duration": 30}]}}}"##;

    let document = load_template(json).expect("loadable");

    for weekday in WEEKDAYS {
        let day = document.week.day(weekday).expect("a weekday");
        assert_eq!(day.day_start, time_of_day(9, 0));
        assert_eq!(day.day_cutoff, time_of_day(23, 0));
        assert_eq!(day.blocks.len(), 1);
    }
    assert!(document.week.is_free_day(Weekday::Saturday));
    assert!(document.week.is_free_day(Weekday::Sunday));
}

#[test]
fn explicit_days_override_the_weekdays_shorthand_whatever_their_order() {
    let json = r##"{"version": 1,
        "activities": [{"id": "a", "name": "A", "color": "#112233"}],
        "week": {
            "wed": {"dayStart": "10:00", "blocks": []},
            "weekdays": {"dayStart": "09:00", "blocks": [
                {"activity": "a", "kind": "flexible", "duration": 30}]},
            "fri": null,
            "sat": {"dayStart": "11:00", "blocks": []}
        }}"##;

    let document = load_template(json).expect("loadable");
    let start_of = |weekday| document.week.day(weekday).map(|day| day.day_start);

    assert_eq!(start_of(Weekday::Monday), Some(time_of_day(9, 0)));
    assert_eq!(start_of(Weekday::Tuesday), Some(time_of_day(9, 0)));
    assert_eq!(start_of(Weekday::Thursday), Some(time_of_day(9, 0)));
    assert_eq!(start_of(Weekday::Wednesday), Some(time_of_day(10, 0)));
    assert!(
        document
            .week
            .day(Weekday::Wednesday)
            .is_some_and(|day| day.blocks.is_empty())
    );
    assert!(document.week.is_free_day(Weekday::Friday));
    assert_eq!(start_of(Weekday::Saturday), Some(time_of_day(11, 0)));
    assert!(document.week.is_free_day(Weekday::Sunday));
}

fn identical_weekdays() -> TemplateDocument {
    let mut document = default_template();
    let monday = monday(&document).clone();
    for weekday in WEEKDAYS {
        *document.week.day_mut(weekday) = Some(monday.clone());
    }
    document
}

#[test]
fn identical_weekdays_serialize_as_the_shorthand() {
    let document = identical_weekdays();

    let text = serialize_template(&document).expect("serializable");

    assert!(text.contains(r#""weekdays""#));
    assert!(!text.contains(r#""mon""#));
    assert!(!text.contains(r#""fri""#));
    assert_eq!(load_template(&text).expect("loadable"), document);
}

#[test]
fn a_differing_weekday_forces_explicit_keys() {
    let mut document = identical_weekdays();
    if let Some(wednesday) = document.week.day_mut(Weekday::Wednesday) {
        wednesday.day_start = time_of_day(9, 0);
    }

    let text = serialize_template(&document).expect("serializable");

    assert!(!text.contains(r#""weekdays""#));
    assert!(text.contains(r#""mon""#));
    assert!(text.contains(r#""wed""#));
    assert_eq!(load_template(&text).expect("loadable"), document);
}

#[test]
fn a_free_weekday_forces_explicit_keys() {
    let mut document = identical_weekdays();
    *document.week.day_mut(Weekday::Friday) = None;

    let text = serialize_template(&document).expect("serializable");

    assert!(!text.contains(r#""weekdays""#));
    assert!(!text.contains(r#""fri""#));
    assert_eq!(load_template(&text).expect("loadable"), document);
}

#[test]
fn validation_reports_an_issue_in_shared_weekdays_once() {
    let json = r##"{"version": 1,
        "activities": [{"id": "a", "name": "A", "color": "#112233"}],
        "week": {"weekdays": {"dayStart": "09:00", "blocks": [
            {"activity": "nope", "kind": "flexible", "duration": 30}]}}}"##;

    let issues = issues_of(json);

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].location, "week.mon.blocks[0]");
}

#[test]
fn malformed_documents_are_typed_errors() {
    assert!(matches!(
        parse_template("{not json"),
        Err(TemplateError::Document(DocumentError::Syntax { .. }))
    ));
    assert!(matches!(
        parse_template("[]"),
        Err(TemplateError::Document(DocumentError::NotAnObject))
    ));
    assert!(matches!(
        parse_template(r#"{"activities": [], "week": {}}"#),
        Err(TemplateError::Document(DocumentError::MissingVersion))
    ));
    assert!(matches!(
        parse_template(r#"{"version": 2, "activities": [], "week": {}}"#),
        Err(TemplateError::Document(DocumentError::UnsupportedVersion {
            found: 2,
            expected: 1
        }))
    ));
    assert!(matches!(
        parse_template(r#"{"version": "1", "activities": [], "week": {}}"#),
        Err(TemplateError::Document(DocumentError::Schema { path, .. })) if path == "version"
    ));
}

#[test]
fn schema_errors_name_the_offending_element() {
    let (path, message) = schema_error(r#"{"version": 1, "week": {}}"#);
    assert_eq!(path, ".");
    assert!(message.contains("activities"), "{message}");

    let (path, message) =
        schema_error(r#"{"version": 1, "activities": [], "week": {"monday": null}}"#);
    assert!(path.starts_with("week"), "{path}");
    assert!(message.contains("monday"), "{message}");

    let (path, message) =
        schema_error(r#"{"version": 1, "activities": [{"id": "a", "name": "A"}], "week": {}}"#);
    assert_eq!(path, "activities[0]");
    assert!(message.contains("color"), "{message}");

    let (path, message) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "fixed", "duration": 10}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].kind");
    assert!(message.contains("fixed"), "{message}");

    let (path, message) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "anchored", "start": "8:00", "duration": 10}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].start");
    assert!(
        message.contains(r#"expected a time formatted as HH:MM, got "8:00""#),
        "{message}"
    );

    let (path, _) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": "10"}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].duration");

    let (path, _) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 10, "pushupsOnBreak": 1}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].pushupsOnBreak");

    let (path, message) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 10, "color": "red"}"#,
    ));
    assert!(path.starts_with("week.mon.blocks[0]"), "{path}");
    assert!(message.contains("color"), "{message}");

    let (path, _) = schema_error(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "pomodoro": {"count": -1}}"#,
    ));
    assert_eq!(path, "week.mon.blocks[0].pomodoro.count");
}

#[test]
fn validation_reports_unknown_activity_ids() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "nope", "kind": "flexible", "duration": 10}"#,
    ));

    assert_eq!(
        issues,
        vec![ValidationIssue {
            location: "week.mon.blocks[0]".into(),
            issue: Issue::UnknownActivity { id: "nope".into() },
        }]
    );
    assert!(
        issues[0]
            .issue
            .to_string()
            .contains(r#"unknown activity id "nope""#)
    );
    assert_eq!(
        issues[0].to_string(),
        r#"week.mon.blocks[0]: unknown activity id "nope""#
    );
}

#[test]
fn validation_reports_duplicate_and_malformed_activities() {
    let json = r##"{"version": 1,
        "activities": [
            {"id": "a", "name": "A", "color": "#112233"},
            {"id": "a", "name": "Again", "color": "red"},
            {"id": "", "name": "Empty", "color": "#FFFFFF"}
        ],
        "week": {}}"##;

    let issues = issues_of(json);

    assert_eq!(issues.len(), 3);
    assert_eq!(issues[0].issue, Issue::DuplicateActivity { id: "a".into() });
    assert_eq!(issues[1].location, "activities[1].color");
    assert_eq!(issues[1].issue, Issue::BadColor);
    assert!(issues[1].issue.to_string().contains("#RRGGBB"));
    assert_eq!(issues[2].issue, Issue::ActivityIdEmpty);
    assert!(issues[2].issue.to_string().contains("cannot be empty"));
}

#[test]
fn validation_reports_a_zero_duration() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 0}"#,
    ));

    assert_eq!(
        messages_of(&issues),
        vec!["duration must be greater than zero".to_owned()]
    );
}

#[test]
fn validation_reports_a_block_without_duration_or_pomodoro_count() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "pomodoro": {"focus": 25}}"#,
    ));

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].issue, Issue::DurationMissing);
    assert!(
        issues[0]
            .issue
            .to_string()
            .contains("needs a duration or a pomodoro plan with a count")
    );
}

#[test]
fn validation_reports_a_zero_pomodoro_count() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "pomodoro": {"count": 0}}"#,
    ));

    assert_eq!(issues[0].issue, Issue::CountNotPositive);
    assert!(
        issues[0]
            .issue
            .to_string()
            .contains("pomodoro count must be greater than zero")
    );
}

#[test]
fn validation_reports_a_bad_pomodoro_plan() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 30,
            "pomodoro": {"focus": 0, "shortBreak": -5}}"#,
    ));

    assert_eq!(
        issues
            .iter()
            .map(|issue| issue.issue.clone())
            .collect::<Vec<_>>(),
        vec![Issue::FocusNotPositive, Issue::BreakNegative]
    );
}

#[test]
fn validation_reports_blocks_crossing_midnight() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "anchored", "start": "23:30", "duration": 60}"#,
    ));

    assert_eq!(issues.len(), 1);
    assert_eq!(
        issues[0].issue,
        Issue::CrossesMidnight {
            start: time_of_day(23, 30),
            duration: Minutes::new(60)
        }
    );
    let message = issues[0].issue.to_string();
    assert!(message.contains("crosses midnight"), "{message}");
    assert!(message.contains("23:30"), "{message}");
}

#[test]
fn validation_reports_overlapping_anchored_blocks() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "anchored", "start": "09:00", "duration": 120},
           {"activity": "b", "kind": "anchored", "start": "10:00", "duration": 30}"#,
    ));

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].location, "week.mon.blocks[1]");
    assert_eq!(
        issues[0].issue,
        Issue::AnchoredOverlap {
            other: 0,
            start: time_of_day(9, 0),
            end: time_of_day(11, 0)
        }
    );
    assert!(
        issues[0]
            .issue
            .to_string()
            .contains("overlaps anchored block 0 (09:00 to 11:00)")
    );
}

#[test]
fn adjacent_anchored_blocks_do_not_overlap() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "anchored", "start": "09:00", "duration": 60},
           {"activity": "b", "kind": "anchored", "start": "10:00", "duration": 30}"#,
    ));

    assert_eq!(issues, []);
}

#[test]
fn validation_reports_an_anchored_block_without_start() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "anchored", "duration": 30}"#,
    ));

    assert_eq!(
        messages_of(&issues),
        vec!["anchored blocks need a start time".to_owned()]
    );
}

#[test]
fn validation_reports_a_soft_block_without_start() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "soft", "duration": 30}"#,
    ));

    assert_eq!(
        messages_of(&issues),
        vec!["soft blocks need a start time".to_owned()]
    );
}

#[test]
fn validation_reports_a_flexible_block_with_start() {
    let issues = issues_of(&monday_with(
        r#"{"activity": "a", "kind": "flexible", "start": "09:00", "duration": 30}"#,
    ));

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].issue, Issue::StartNotAllowed);
    assert!(
        issues[0]
            .issue
            .to_string()
            .contains("do not take a start time")
    );
}

#[test]
fn validation_reports_a_cutoff_that_is_not_after_the_day_start() {
    let issues = issues_of(&document_with(
        r#"{"activity": "a", "kind": "flexible", "duration": 30}"#,
        "08:00",
    ));

    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].location, "week.mon.dayCutoff");
    assert_eq!(issues[0].issue, Issue::CutoffBeforeStart);
    assert!(issues[0].issue.to_string().contains("later than dayStart"));
}

#[test]
fn loading_a_template_with_problems_lists_all_of_them() {
    let json = monday_with(
        r#"{"activity": "nope", "kind": "flexible", "duration": 0},
           {"activity": "a", "kind": "anchored", "start": "23:00", "duration": 120}"#,
    );

    let error = load_template(&json).expect_err("an invalid template");

    match &error {
        TemplateError::Invalid(issues) => assert_eq!(issues.len(), 3),
        TemplateError::Document(other) => panic!("expected validation issues, got {other:?}"),
    }
    let message = error.to_string();
    assert!(message.contains("template has 3 problems"), "{message}");
    assert!(
        message.contains("week.mon.blocks[0]: unknown activity id"),
        "{message}"
    );
    assert!(
        message.contains("week.mon.blocks[1]: block crosses midnight"),
        "{message}"
    );
}

#[test]
fn the_full_screen_alarm_flag_defaults_to_true_and_is_written_only_when_off() {
    let json = r##"{"version": 1,
        "activities": [{"id": "a", "name": "A", "color": "#112233"}],
        "week": {"mon": {"dayStart": "09:00", "blocks": [
            {"activity": "a", "kind": "flexible", "duration": 30},
            {"activity": "a", "kind": "flexible", "duration": 30, "fullscreenAlarm": false}]}}}"##;

    let document = load_template(json).expect("loadable");
    let blocks = &monday(&document).blocks;
    assert_eq!(blocks.len(), 2);
    assert!(blocks[0].fullscreen_alarm);
    assert!(!blocks[1].fullscreen_alarm);

    let text = serialize_template(&document).expect("serializable");
    assert!(text.contains(r#""fullscreenAlarm": false"#));
    assert_eq!(text.matches("fullscreenAlarm").count(), 1);
    assert_eq!(load_template(&text).expect("loadable"), document);
}
