#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::collections::BTreeSet;

use cadence_core::document::DocumentError;
use cadence_core::phase::{PhaseKind, PhasePause, PhaseRecord, PromptAnswer, PromptRecord};
use cadence_core::planner::{DayProgress, PauseInterval, PushupSet, SkipInterval};
use cadence_core::progress_json::{parse_progress, serialize_progress};
use cadence_core::time::{Minutes, Seconds, time_of_day};

fn sample_progress() -> DayProgress {
    let mut progress = DayProgress {
        actual_day_start: Some(time_of_day(9, 5)),
        ..DayProgress::default()
    };
    let work = progress.block_mut(0);
    work.actual_start = Some(time_of_day(9, 5));
    work.actual_end = Some(time_of_day(14, 40));
    work.pauses.push(PauseInterval {
        start: time_of_day(10, 0),
        end: Some(time_of_day(10, 10)),
    });
    work.extended = Minutes::new(15);
    work.skips.push(SkipInterval {
        at: time_of_day(12, 5),
        restored_at: Some(time_of_day(12, 20)),
    });
    work.pomodoro_count = Some(6);
    progress.block_mut(1).skipped = true;
    progress.block_mut(1).skips.push(SkipInterval {
        at: time_of_day(11, 50),
        restored_at: None,
    });
    progress.block_mut(2).postponed = true;
    progress.block_mut(2).pauses.push(PauseInterval {
        start: time_of_day(16, 0),
        end: None,
    });
    progress.block_mut(3).confirmed = Some(false);
    progress.pushups.push(PushupSet {
        block_index: 0,
        at: time_of_day(9, 30),
        reps: 10,
    });
    progress.pushups.push(PushupSet {
        block_index: 0,
        at: time_of_day(10, 0),
        reps: 12,
    });
    progress
}

fn round_trip(progress: &DayProgress) -> (String, DayProgress) {
    let text = serialize_progress(progress).expect("serializable");
    let reloaded = parse_progress(&text).expect("parsable");
    (text, reloaded)
}

fn schema_error(json: &str) -> (String, String) {
    match parse_progress(json) {
        Err(DocumentError::Schema { path, message }) => (path, message),
        other => panic!("expected a schema error, got {other:?}"),
    }
}

#[test]
fn day_progress_survives_a_serialize_and_parse_round_trip() {
    let original = sample_progress();

    let (text, reloaded) = round_trip(&original);

    assert_eq!(reloaded, original);
    assert_eq!(serialize_progress(&reloaded).expect("serializable"), text);
    assert!(text.contains(r#""version": 1"#));
}

#[test]
fn empty_progress_serializes_to_a_minimal_document() {
    let (text, reloaded) = round_trip(&DayProgress::default());

    assert!(!text.contains("actualDayStart"));
    assert!(!text.contains("blocks"));
    assert!(!text.contains("pushups"));
    assert_eq!(reloaded, DayProgress::default());
}

#[test]
fn only_the_fields_that_carry_information_are_written() {
    let mut progress = DayProgress::default();
    progress.block_mut(4).skipped = true;

    let (text, _) = round_trip(&progress);

    assert!(text.contains(r#""4""#));
    assert!(text.contains(r#""skipped": true"#));
    for absent in [
        "postponed",
        "extended",
        "confirmed",
        "skips",
        "pomodoroCount",
        "phases",
        "prompts",
        "pauses",
        "null",
    ] {
        assert!(!text.contains(absent), "{absent} in {text}");
    }
}

#[test]
fn raised_state_alarms_survive_a_round_trip_and_are_left_out_when_there_are_none() {
    let progress = DayProgress {
        day_no_longer_fits_raised: true,
        unconfirmed_raised: BTreeSet::from([0, 2]),
        ..DayProgress::default()
    };

    let (text, reloaded) = round_trip(&progress);

    assert!(text.contains(r#""alarmsRaised""#));
    assert!(text.contains(r#""dayNoLongerFits": true"#));
    assert_eq!(reloaded, progress);
    assert!(
        !serialize_progress(&DayProgress::default())
            .expect("serializable")
            .contains("alarmsRaised")
    );

    let (path, _) = schema_error(r#"{"version": 1, "alarmsRaised": {"unconfirmed": [-1]}}"#);
    assert!(path.starts_with("alarmsRaised.unconfirmed"), "{path}");
}

#[test]
fn a_skip_and_its_restore_are_written_on_the_block_record() {
    let mut progress = DayProgress::default();
    progress.block_mut(0).skips.push(SkipInterval {
        at: time_of_day(12, 5),
        restored_at: Some(time_of_day(12, 20)),
    });
    progress.block_mut(0).pomodoro_count = Some(6);

    let (text, reloaded) = round_trip(&progress);

    assert!(text.contains(r#""skips""#));
    assert!(text.contains(r#""at": 725"#));
    assert!(text.contains(r#""restoredAt": 740"#));
    assert!(text.contains(r#""pomodoroCount": 6"#));
    assert_eq!(reloaded, progress);

    let (path, message) =
        schema_error(r#"{"version": 1, "blocks": {"0": {"skips": [{"restoredAt": 5}]}}}"#);
    assert_eq!(path, "blocks.0.skips[0]");
    assert!(message.contains("at"), "{message}");
    let (path, _) = schema_error(r#"{"version": 1, "blocks": {"0": {"pomodoroCount": "six"}}}"#);
    assert_eq!(path, "blocks.0.pomodoroCount");
}

#[test]
fn malformed_progress_documents_are_typed_errors() {
    assert!(matches!(
        parse_progress("nope"),
        Err(DocumentError::Syntax { .. })
    ));
    assert!(matches!(
        parse_progress("[]"),
        Err(DocumentError::NotAnObject)
    ));
    assert!(matches!(
        parse_progress(r#"{"blocks": {}}"#),
        Err(DocumentError::MissingVersion)
    ));
    assert!(matches!(
        parse_progress(r#"{"version": 7}"#),
        Err(DocumentError::UnsupportedVersion {
            found: 7,
            expected: 1
        })
    ));
}

#[test]
fn progress_schema_errors_name_the_offending_element() {
    let (path, _) = schema_error(r#"{"version": 1, "blocks": {"x": {}}}"#);
    assert!(path.starts_with("blocks"), "{path}");

    let (path, _) = schema_error(r#"{"version": 1, "blocks": {"0": {"actualStart": "09:00"}}}"#);
    assert_eq!(path, "blocks.0.actualStart");

    let (path, message) =
        schema_error(r#"{"version": 1, "blocks": {"0": {"pauses": [{"end": 5}]}}}"#);
    assert_eq!(path, "blocks.0.pauses[0]");
    assert!(message.contains("start"), "{message}");

    let (path, _) = schema_error(r#"{"version": 1, "pushups": [{"block": 0}]}"#);
    assert_eq!(path, "pushups[0]");

    let (path, message) = schema_error(r#"{"version": 1, "blocks": {"0": {"bogus": true}}}"#);
    assert!(path.starts_with("blocks.0"), "{path}");
    assert!(message.contains("bogus"), "{message}");
}

#[test]
fn phase_and_prompt_records_survive_a_round_trip() {
    let mut progress = DayProgress::default();
    let block = progress.block_mut(3);
    block.actual_start = Some(time_of_day(16, 52));
    let mut focus = PhaseRecord::new(
        PhaseKind::Focus,
        0,
        Seconds::new(60_720),
        Some(Seconds::new(62_220)),
    );
    focus.pauses.push(PhasePause {
        start: Seconds::new(60_900),
        end: Some(Seconds::new(60_960)),
    });
    block.phases.push(focus);
    let mut short_break = PhaseRecord::new(PhaseKind::ShortBreak, 0, Seconds::new(62_220), None);
    short_break.skipped = true;
    block.phases.push(short_break);
    block.prompts.push(PromptRecord {
        set_index: 0,
        shown: Seconds::new(62_221),
        answer: PromptAnswer::Logged,
    });
    block.prompts.push(PromptRecord {
        set_index: 1,
        shown: Seconds::new(64_000),
        answer: PromptAnswer::Pending,
    });

    let (text, reloaded) = round_trip(&progress);

    assert!(text.contains(r#""phases""#));
    assert!(text.contains(r#""shortBreak""#));
    assert!(text.contains(r#""answer": "logged""#));
    assert_eq!(reloaded, progress);
}

#[test]
fn a_progress_file_written_before_phases_were_recorded_still_loads() {
    let json = r#"{
      "version": 1,
      "actualDayStart": 515,
      "blocks": {
        "0": { "actualStart": 515, "actualEnd": 885 },
        "1": { "skipped": true },
        "3": { "actualStart": 1012 }
      },
      "pushups": []
    }"#;

    let progress = parse_progress(json).expect("parsable");

    let logic = progress.block(3).expect("logic progress");
    assert_eq!(logic.phases, []);
    assert_eq!(logic.prompts, []);
    let lunch = progress.block(1).expect("lunch progress");
    assert!(lunch.skipped);
    assert_eq!(lunch.skips, []);
    assert_eq!(lunch.pomodoro_count, None);
    assert_eq!(
        progress.block(0).and_then(|work| work.actual_end),
        Some(time_of_day(14, 45))
    );
    assert!(
        !serialize_progress(&progress)
            .expect("serializable")
            .contains("phases")
    );
}

#[test]
fn phase_records_report_their_problems_by_location() {
    let (path, message) = schema_error(
        r#"{"version": 1, "blocks": {"0": {"phases": [{"phase": "nap", "index": 0, "start": 1}]}}}"#,
    );
    assert_eq!(path, "blocks.0.phases[0].phase");
    assert!(message.contains("nap"), "{message}");

    let (path, _) = schema_error(r#"{"version": 1, "blocks": {"0": {"prompts": [{"set": 0}]}}}"#);
    assert_eq!(path, "blocks.0.prompts[0]");
}
