#![allow(clippy::unwrap_used, reason = "test helpers fail loudly")]

use cadence_core::activity::{Activity, NON_WORK_ACTIVITIES};
use cadence_core::template_json::{parse_template, serialize_template};

fn activity(id: &str, work: Option<bool>) -> Activity {
    Activity {
        id: id.to_owned(),
        name: id.to_owned(),
        color: "#112233".to_owned(),
        work,
    }
}

#[test]
fn meals_rest_and_personal_time_do_not_count_as_work() {
    for id in [
        "lunch",
        "meal",
        "breakfast",
        "dinner",
        "rest",
        "break",
        "personal",
        "comida",
        "almuerzo",
        "cena",
        "desayuno",
        "descanso",
    ] {
        assert!(NON_WORK_ACTIVITIES.contains(&id), "{id}");
        assert!(!activity(id, None).counts_as_work(), "{id}");
    }
}

#[test]
fn work_study_french_logic_and_anything_else_count_as_work() {
    for id in [
        "work", "study", "french", "logic", "reading", "review", "gym",
    ] {
        assert!(activity(id, None).counts_as_work(), "{id}");
    }
}

#[test]
fn an_explicit_flag_wins_over_the_id() {
    assert!(activity("lunch", Some(true)).counts_as_work());
    assert!(!activity("work", Some(false)).counts_as_work());
}

#[test]
fn the_flag_is_optional_in_the_template_and_round_trips_only_when_set() {
    let text = r##"{"version": 1,
        "activities": [
            {"id": "work", "name": "Work", "color": "#112233"},
            {"id": "walk", "name": "Walk", "color": "#445566", "work": false}
        ],
        "week": {}}"##;
    let document = parse_template(text).unwrap();
    assert_eq!(document.activities[0].work, None);
    assert_eq!(document.activities[1].work, Some(false));
    let written = serialize_template(&document).unwrap();
    assert_eq!(written.matches("\"work\":").count(), 1);
    assert!(written.contains("\"work\": false"));
    assert_eq!(parse_template(&written).unwrap(), document);
}
