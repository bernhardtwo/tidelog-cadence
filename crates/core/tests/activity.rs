#![allow(clippy::unwrap_used, reason = "test helpers fail loudly")]

use cadence_core::activity::{Activity, Category, NON_WORK_ACTIVITIES};
use cadence_core::template_json::{parse_template, serialize_template};

fn activity(id: &str, category: Option<Category>) -> Activity {
    Activity {
        id: id.to_owned(),
        name: id.to_owned(),
        color: "#112233".to_owned(),
        category,
    }
}

#[test]
fn meals_rest_and_personal_time_do_not_count_as_work() {
    let cases = [
        ("lunch", Category::Meal),
        ("meal", Category::Meal),
        ("breakfast", Category::Meal),
        ("dinner", Category::Meal),
        ("rest", Category::Rest),
        ("break", Category::Rest),
        ("personal", Category::Personal),
        ("comida", Category::Meal),
        ("almuerzo", Category::Meal),
        ("cena", Category::Meal),
        ("desayuno", Category::Meal),
        ("descanso", Category::Rest),
    ];
    assert_eq!(
        NON_WORK_ACTIVITIES
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>(),
        cases.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    );
    for (id, category) in cases {
        assert!(!activity(id, None).counts_as_work(), "{id}");
        assert_eq!(activity(id, None).resolved_category(), category, "{id}");
    }
}

#[test]
fn work_study_french_logic_and_anything_else_count_as_work() {
    for id in [
        "work", "study", "french", "logic", "reading", "review", "gym",
    ] {
        assert!(activity(id, None).counts_as_work(), "{id}");
        assert_eq!(activity(id, None).resolved_category(), Category::Work);
    }
}

#[test]
fn an_explicit_category_wins_over_the_id() {
    assert!(activity("lunch", Some(Category::Work)).counts_as_work());
    assert!(!activity("work", Some(Category::Personal)).counts_as_work());
    assert!(!activity("work", Some(Category::Meal)).counts_as_work());
    assert!(!activity("work", Some(Category::Rest)).counts_as_work());
}

#[test]
fn the_category_is_optional_in_the_template_and_round_trips_only_when_set() {
    let text = r##"{"version": 1,
        "activities": [
            {"id": "work", "name": "Work", "color": "#112233"},
            {"id": "walk", "name": "Walk", "color": "#445566", "category": "personal"}
        ],
        "week": {}}"##;
    let document = parse_template(text).unwrap();
    assert_eq!(document.activities[0].category, None);
    assert_eq!(document.activities[1].category, Some(Category::Personal));
    let written = serialize_template(&document).unwrap();
    assert_eq!(written.matches("\"category\":").count(), 1);
    assert!(written.contains("\"category\": \"personal\""));
    assert_eq!(parse_template(&written).unwrap(), document);
}
