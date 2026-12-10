#![allow(clippy::unwrap_used, reason = "test helpers fail loudly")]

use cadence_core::activity::Category;
use cadence_core::block::{BlockKind, BlockMode, DayTemplate};
use cadence_core::routine::{
    Day, Placement, RoutineError, RoutineProblem, export_routines, import_routines, parse_routines,
    serialize_routines,
};
use cadence_core::template_json::{TemplateDocument, parse_template};
use cadence_core::time::{Minutes, time_of_day};
use serde_json::{Value, json};

const DEFAULT_TEMPLATE: &str = include_str!("fixtures/default_template.json");
const FORMAT_DOC: &str = include_str!("../../../docs/formats/tidelog-routine-v1.md");

fn template() -> TemplateDocument {
    parse_template(DEFAULT_TEMPLATE).unwrap()
}

fn file(routines: &Value) -> String {
    json!({"format": "tidelog-routine", "version": 1, "routines": routines}).to_string()
}

fn problems(error: RoutineError) -> Vec<(String, RoutineProblem)> {
    let RoutineError::Invalid(issues) = error else {
        return vec![(error.to_string(), RoutineProblem::EmptyRoutineId)];
    };
    issues
        .into_iter()
        .map(|issue| (issue.location, issue.problem))
        .collect()
}

fn strip_tags(mut document: TemplateDocument) -> TemplateDocument {
    for day in document.week.days.iter_mut().flatten() {
        day.routine = None;
    }
    document
}

#[test]
fn the_example_in_the_format_document_parses() {
    let start = FORMAT_DOC.find("```json\n").unwrap() + "```json\n".len();
    let end = start + FORMAT_DOC[start..].find("```").unwrap();
    let parsed = parse_routines(&FORMAT_DOC[start..end]).unwrap();
    assert_eq!(parsed.routines.len(), 1);
    let routine = &parsed.routines[0];
    assert_eq!(
        routine.days,
        vec![Day::Mon, Day::Tue, Day::Wed, Day::Thu, Day::Fri]
    );
    assert_eq!(routine.blocks[0].placement, Placement::Fixed);
    assert_eq!(routine.blocks[1].category, Category::Meal);
    let imported = import_routines(&TemplateDocument::default(), &parsed).unwrap();
    assert_eq!(imported.week.days[0].as_ref().unwrap().blocks.len(), 3);
}

#[test]
fn a_file_that_is_not_a_routine_file_is_a_typed_error() {
    assert!(matches!(
        parse_routines("{"),
        Err(RoutineError::Syntax { .. })
    ));
    assert_eq!(parse_routines("[]"), Err(RoutineError::NotAnObject));
    assert_eq!(
        parse_routines(r#"{"format": "other", "version": 1, "routines": []}"#),
        Err(RoutineError::WrongFormat {
            found: "\"other\"".to_owned()
        })
    );
    assert_eq!(
        parse_routines(r#"{"version": 1, "routines": []}"#),
        Err(RoutineError::WrongFormat {
            found: "nothing".to_owned()
        })
    );
    assert_eq!(
        parse_routines(r#"{"format": "tidelog-routine", "routines": []}"#),
        Err(RoutineError::MissingVersion)
    );
    assert_eq!(
        parse_routines(r#"{"format": "tidelog-routine", "version": 2, "routines": []}"#),
        Err(RoutineError::UnsupportedVersion { found: 2 })
    );
    let schema = parse_routines(&file(
        &json!([{"id": "a", "name": "A", "days": ["someday"], "blocks": []}]),
    ));
    assert!(
        matches!(schema, Err(RoutineError::Schema { ref path, .. }) if path == "routines[0].days[0]")
    );
}

#[test]
fn the_template_round_trips_through_a_routine_file() {
    let original = template();
    let text = serialize_routines(&export_routines(&original)).unwrap();
    let exported = parse_routines(&text).unwrap();
    let onto_itself = import_routines(&original, &exported).unwrap();
    assert_eq!(strip_tags(onto_itself), original);

    let onto_empty = import_routines(&TemplateDocument::default(), &exported).unwrap();
    assert_eq!(strip_tags(onto_empty.clone()).week, original.week);
    let mut ids: Vec<_> = onto_empty.activities.iter().map(|a| a.id.clone()).collect();
    let mut expected: Vec<_> = original.activities.iter().map(|a| a.id.clone()).collect();
    ids.sort();
    expected.sort();
    assert_eq!(ids, expected);
    assert_eq!(
        onto_empty
            .activities
            .iter()
            .filter(|a| a.category.is_some())
            .count(),
        0
    );

    let again = serialize_routines(&export_routines(&onto_empty)).unwrap();
    assert_eq!(again, text);
}

#[test]
fn export_groups_identical_days_and_leaves_free_days_out() {
    let exported = export_routines(&template());
    let days: Vec<Vec<Day>> = exported.routines.iter().map(|r| r.days.clone()).collect();
    assert!(days.contains(&vec![Day::Mon, Day::Wed, Day::Fri]));
    assert!(days.iter().all(|group| !group.contains(&Day::Sun)));
    let ids: Vec<&str> = exported.routines.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["mon-wed-fri", "tue-thu", "sat"]);
    let work = &exported.routines[0].blocks[0];
    assert_eq!(work.name, "Work");
    assert_eq!(work.category, Category::Work);
    assert_eq!(work.placement, Placement::Fixed);
    assert_eq!(work.minutes, Some(390));
    assert_eq!(work.color.as_deref(), Some("#D6FF3F"));
    assert_eq!(work.extra["x-cadence"], json!({"pushupsOnBreak": true}));
    assert_eq!(exported.routines[0].blocks[1].category, Category::Meal);
}

#[test]
fn unknown_fields_survive_an_import_and_an_export_at_every_level() {
    let text = json!({
        "format": "tidelog-routine",
        "version": 1,
        "x-teams": {"exportedBy": "teams"},
        "routines": [{
            "id": "deep",
            "name": "Deep days",
            "days": ["sat"],
            "color": "blue",
            "blocks": [{
                "name": "Write",
                "category": "work",
                "placement": "flexible",
                "minutes": 50,
                "part": "first",
                "pomodoro": {"focusMinutes": 25, "breakMinutes": 0, "sound": "bell"},
                "x-cadence": {"mode": "study", "theme": "dark"}
            }]
        }]
    })
    .to_string();
    let parsed = parse_routines(&text).unwrap();
    assert_eq!(parsed.extra["x-teams"], json!({"exportedBy": "teams"}));
    let reserialized: Value = serde_json::from_str(&serialize_routines(&parsed).unwrap()).unwrap();
    assert_eq!(reserialized, serde_json::from_str::<Value>(&text).unwrap());

    let imported = import_routines(&template(), &parsed).unwrap();
    let saturday = imported.week.days[5].as_ref().unwrap();
    assert_eq!(saturday.routine.as_ref().unwrap().id, "deep");
    assert_eq!(saturday.blocks[0].mode, BlockMode::Study);
    let reloaded =
        parse_template(&cadence_core::template_json::serialize_template(&imported).unwrap())
            .unwrap();
    assert_eq!(reloaded, imported);

    let exported = export_routines(&reloaded);
    assert_eq!(exported.extra["x-teams"], json!({"exportedBy": "teams"}));
    let deep = exported.routines.iter().find(|r| r.id == "deep").unwrap();
    assert_eq!(deep.name, "Deep days");
    assert_eq!(deep.extra["color"], json!("blue"));
    let block = &deep.blocks[0];
    assert_eq!(block.extra["part"], json!("first"));
    assert_eq!(
        block.extra["x-cadence"],
        json!({"mode": "study", "theme": "dark"})
    );
    let pomodoro = serde_json::to_value(block.pomodoro.as_ref().unwrap()).unwrap();
    assert_eq!(pomodoro["sound"], json!("bell"));
    assert_eq!(pomodoro["breakMinutes"], json!(0));
}

#[test]
fn a_minimal_routine_like_the_ones_teams_keeps_imports() {
    let parsed = parse_routines(&file(&json!([{
        "id": "r1",
        "name": "Office",
        "days": ["mon", "tue"],
        "blocks": [
            {"name": "Focus", "category": "work", "placement": "fixed", "start": "09:00", "end": "12:00",
             "pomodoro": {"focusMinutes": 50, "breakMinutes": 10}},
            {"name": "Lunch", "category": "meal", "placement": "flexible", "start": "12:00", "end": "13:00"},
            {"name": "Errands", "category": "personal", "placement": "flexible", "minutes": 30}
        ]
    }])))
    .unwrap();
    let imported = import_routines(&TemplateDocument::default(), &parsed).unwrap();
    let monday = imported.week.days[0].as_ref().unwrap();
    assert_eq!(imported.week.days[1], imported.week.days[0]);
    assert_eq!(imported.week.days[2], None);
    assert_eq!(monday.day_start, time_of_day(9, 0));
    assert_eq!(monday.day_cutoff, time_of_day(23, 0));
    let focus = &monday.blocks[0];
    assert_eq!(focus.kind, BlockKind::Anchored);
    assert_eq!(focus.duration, Some(Minutes::new(180)));
    let plan = focus.pomodoro.unwrap();
    assert_eq!(
        (
            plan.focus,
            plan.short_break,
            plan.long_break,
            plan.long_break_every
        ),
        (Minutes::new(50), Minutes::new(10), Minutes::new(10), 0)
    );
    let lunch = &monday.blocks[1];
    assert_eq!(
        (lunch.kind, lunch.start, lunch.duration),
        (BlockKind::Flexible, None, Some(Minutes::new(60)))
    );
    let ids: Vec<_> = imported
        .activities
        .iter()
        .map(|a| (a.id.as_str(), a.category))
        .collect();
    assert_eq!(
        ids,
        vec![
            ("focus", None),
            ("lunch", None),
            ("errands", Some(Category::Personal))
        ]
    );
    assert!(imported.activities.iter().all(|a| a.color.starts_with('#')));
}

#[test]
fn import_only_replaces_the_days_the_file_names_and_updates_named_activities() {
    let parsed = parse_routines(&file(&json!([{
        "id": "sunday",
        "name": "Sunday",
        "days": ["sun"],
        "blocks": [{"name": "Long read", "activity": "reading", "color": "#123456", "category": "work",
                    "placement": "soft", "start": "10:00", "minutes": 60}]
    }])))
    .unwrap();
    let original = template();
    let imported = import_routines(&original, &parsed).unwrap();
    assert_eq!(imported.week.days[..6], original.week.days[..6]);
    let sunday = imported.week.days[6].as_ref().unwrap();
    assert_eq!(sunday.blocks[0].activity_id, "reading");
    let reading = imported
        .activities
        .iter()
        .find(|a| a.id == "reading")
        .unwrap();
    assert_eq!(
        (reading.name.as_str(), reading.color.as_str()),
        ("Long read", "#123456")
    );
    assert_eq!(imported.activities.len(), original.activities.len());
}

#[test]
fn routines_without_days_are_kept_and_exported_again() {
    let parsed = parse_routines(&file(&json!([
        {"id": "spare", "name": "Spare", "days": [], "blocks": [{"name": "Walk", "category": "personal", "placement": "flexible", "minutes": 20}]}
    ])))
    .unwrap();
    let imported = import_routines(&template(), &parsed).unwrap();
    assert_eq!(strip_tags(imported.clone()).week, template().week);
    let exported = export_routines(&imported);
    let spare = exported.routines.iter().find(|r| r.id == "spare").unwrap();
    assert_eq!(spare.days, Vec::<Day>::new());
    assert_eq!(spare.blocks[0].name, "Walk");
}

#[test]
fn an_invalid_file_names_every_problem_by_its_place_in_the_file() {
    let parsed = parse_routines(&file(&json!([
        {"id": "a", "name": "A", "days": ["mon", "mon"], "dayStart": "09:00", "dayEnd": "08:00", "blocks": [
            {"name": "", "category": "work", "placement": "fixed", "minutes": 30},
            {"name": "Late", "category": "work", "placement": "flexible", "end": "10:00"},
            {"name": "Back", "category": "work", "placement": "fixed", "start": "11:00", "end": "10:00"},
            {"name": "Paint", "category": "work", "placement": "flexible", "minutes": 30, "color": "red"},
            {"name": "Nothing", "category": "work", "placement": "flexible"}
        ]},
        {"id": "a", "name": "Again", "days": ["mon"], "blocks": []},
        {"id": "", "name": "Empty", "days": ["tue"], "blocks": []}
    ])))
    .unwrap();
    let found = problems(import_routines(&template(), &parsed).unwrap_err());
    let expected = vec![
        (
            "routines[0].days[1]".to_owned(),
            RoutineProblem::DuplicateDay { day: Day::Mon },
        ),
        (
            "routines[0].blocks[0]".to_owned(),
            RoutineProblem::EmptyBlockName,
        ),
        (
            "routines[0].blocks[0]".to_owned(),
            RoutineProblem::StartRequired {
                placement: Placement::Fixed,
            },
        ),
        (
            "routines[0].blocks[1]".to_owned(),
            RoutineProblem::EndWithoutStart,
        ),
        (
            "routines[0].blocks[2]".to_owned(),
            RoutineProblem::EndBeforeStart,
        ),
        (
            "routines[0].blocks[3].color".to_owned(),
            RoutineProblem::BadColor,
        ),
        (
            "routines[1].id".to_owned(),
            RoutineProblem::DuplicateRoutineId { id: "a".to_owned() },
        ),
        (
            "routines[1].days[0]".to_owned(),
            RoutineProblem::DayClaimedTwice {
                day: Day::Mon,
                first: "a".to_owned(),
            },
        ),
        ("routines[2].id".to_owned(), RoutineProblem::EmptyRoutineId),
    ];
    assert_eq!(found, expected);
}

#[test]
fn template_rules_are_reported_against_the_routine_that_breaks_them() {
    let parsed = parse_routines(&file(&json!([
        {"id": "ok", "name": "Ok", "days": ["mon"], "blocks": [
            {"name": "Work", "category": "work", "placement": "flexible", "minutes": 30}
        ]},
        {"id": "bad", "name": "Bad", "days": ["tue", "wed"], "dayStart": "09:00", "dayEnd": "08:00", "blocks": [
            {"name": "Work", "category": "work", "placement": "flexible", "minutes": 30},
            {"name": "Nothing", "category": "work", "placement": "flexible"},
            {"name": "Night", "category": "work", "placement": "fixed", "start": "23:30", "minutes": 60}
        ]}
    ])))
    .unwrap();
    let found = problems(import_routines(&template(), &parsed).unwrap_err());
    let locations: Vec<&str> = found
        .iter()
        .map(|(location, _)| location.as_str())
        .collect();
    assert_eq!(
        locations,
        vec![
            "routines[1].dayEnd",
            "routines[1].blocks[1]",
            "routines[1].blocks[2]"
        ]
    );
    assert!(
        found
            .iter()
            .all(|(_, problem)| matches!(problem, RoutineProblem::Template(_)))
    );
    let messages: Vec<String> = found
        .iter()
        .map(|(_, problem)| problem.to_string())
        .collect();
    assert_eq!(
        messages[1],
        "a block needs a duration or a pomodoro plan with a count"
    );
}

#[test]
fn the_import_leaves_the_template_untouched_when_it_fails() {
    let original = template();
    let parsed = parse_routines(&file(&json!([
        {"id": "a", "name": "A", "days": ["mon"], "blocks": [{"name": "X", "category": "work", "placement": "flexible"}]}
    ])))
    .unwrap();
    assert!(import_routines(&original, &parsed).is_err());
    assert_eq!(original, template());
}

#[test]
fn days_keep_their_cutoff_and_tag_when_exported() {
    let mut document = template();
    let monday: &mut DayTemplate = document.week.days[0].as_mut().unwrap();
    monday.day_cutoff = time_of_day(22, 0);
    let exported = export_routines(&document);
    let routine = exported
        .routines
        .iter()
        .find(|r| r.days == vec![Day::Mon])
        .unwrap();
    assert_eq!(routine.day_end, Some(time_of_day(22, 0)));
    assert_eq!(routine.day_start, Some(time_of_day(8, 30)));
    assert_eq!(routine.name, "Mon");
}
