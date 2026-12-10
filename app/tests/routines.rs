#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

mod support;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use support::{Fakes, app_with, invoke, window};

fn routine_file(routines: &Value) -> String {
    json!({"format": "tidelog-routine", "version": 1, "routines": routines}).to_string()
}

fn sunday() -> Value {
    json!([{
        "id": "sunday",
        "name": "Slow Sunday",
        "days": ["sun", "sat"],
        "blocks": [
            {"name": "Garden", "category": "personal", "placement": "fixed", "start": "10:00", "minutes": 90},
            {"name": "Work", "category": "work", "placement": "flexible", "minutes": 60}
        ]
    }])
}

fn template_bytes(profile: &Path) -> Option<Vec<u8>> {
    fs::read(profile.join("core/template.json")).ok()
}

#[test]
fn export_writes_the_week_as_a_routine_file_where_the_user_chooses() {
    let profile = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);

    assert_eq!(
        invoke(&window, "routine_export", json!({})).unwrap(),
        Value::Null
    );

    let target = out.path().join("week.tidelog-routine.json");
    *fakes.files.save.lock().unwrap() = Some(target.clone());
    assert_eq!(
        invoke(&window, "routine_export", json!({})).unwrap(),
        json!("week.tidelog-routine.json")
    );
    assert_eq!(
        fakes.files.suggested.lock().unwrap().as_slice(),
        [
            "routines.tidelog-routine.json",
            "routines.tidelog-routine.json"
        ]
    );
    let written: Value = serde_json::from_str(&fs::read_to_string(&target).unwrap()).unwrap();
    assert_eq!(written["format"], json!("tidelog-routine"));
    assert_eq!(written["version"], json!(1));
    assert_eq!(written["routines"][0]["id"], json!("mon-wed-fri"));
    assert_eq!(template_bytes(profile.path()), None);
}

#[test]
fn import_previews_first_and_changes_the_template_only_on_confirm() {
    let profile = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);

    assert_eq!(
        invoke(&window, "routine_import_pick", json!({})).unwrap(),
        Value::Null
    );

    let path = source.path().join("sunday.json");
    fs::write(&path, routine_file(&sunday())).unwrap();
    *fakes.files.open.lock().unwrap() = Some(path);
    let preview = invoke(&window, "routine_import_pick", json!({})).unwrap();
    assert_eq!(
        preview,
        json!({
            "fileName": "sunday.json",
            "routines": [{"id": "sunday", "name": "Slow Sunday", "days": ["sun", "sat"], "blocks": 2}],
            "replacedDays": ["sat"],
            "newActivities": ["Garden"],
            "issues": []
        })
    );
    assert_eq!(template_bytes(profile.path()), None);
    assert_eq!(
        invoke(&window, "template_get", json!({})).unwrap()["days"]["sun"],
        Value::Null
    );

    assert_eq!(
        invoke(&window, "routine_import_confirm", json!({})).unwrap(),
        json!([])
    );
    let template = invoke(&window, "template_get", json!({})).unwrap();
    assert_eq!(
        template["days"]["sun"]["routine"]["name"],
        json!("Slow Sunday")
    );
    assert_eq!(
        template["days"]["sun"]["blocks"][0]["activity"],
        json!("garden")
    );
    assert!(template_bytes(profile.path()).is_some());
    assert!(
        invoke(&window, "routine_import_confirm", json!({}))
            .unwrap_err()
            .contains("no routine file")
    );
}

#[test]
fn an_invalid_file_is_shown_with_its_problems_and_never_touches_the_template() {
    let profile = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);
    invoke(&window, "routine_import_cancel", json!({})).unwrap();
    let saved = invoke(&window, "template_get", json!({})).unwrap();
    invoke(&window, "template_save", json!({ "template": saved })).unwrap();
    let before = template_bytes(profile.path()).unwrap();

    let path = source.path().join("bad.json");
    fs::write(
        &path,
        routine_file(
            &json!([{"id": "a", "name": "A", "days": ["mon"], "blocks": [
                {"name": "Desk", "category": "work", "placement": "fixed", "minutes": 30}
            ]}]),
        ),
    )
    .unwrap();
    *fakes.files.open.lock().unwrap() = Some(path.clone());
    let preview = invoke(&window, "routine_import_pick", json!({})).unwrap();
    assert_eq!(
        preview["issues"],
        json!([{"location": "routines[0].blocks[0]", "message": "fixed blocks need a start time"}])
    );
    assert_eq!(preview["replacedDays"], json!(["mon"]));
    let issues = invoke(&window, "routine_import_confirm", json!({})).unwrap();
    assert_eq!(issues, preview["issues"]);
    assert_eq!(template_bytes(profile.path()).unwrap(), before);

    fs::write(&path, r#"{"format": "something-else", "version": 1}"#).unwrap();
    let error = invoke(&window, "routine_import_pick", json!({})).unwrap_err();
    assert!(error.contains("not a Tidelog routine file"), "{error}");
    assert!(
        invoke(&window, "routine_import_confirm", json!({}))
            .unwrap_err()
            .contains("no routine file")
    );

    fs::write(&path, vec![b' '; 1024 * 1024 + 1]).unwrap();
    let error = invoke(&window, "routine_import_pick", json!({})).unwrap_err();
    assert!(error.contains("larger than"), "{error}");
    assert_eq!(template_bytes(profile.path()).unwrap(), before);
}

#[test]
fn cancel_forgets_the_file_waiting_for_confirmation() {
    let profile = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);
    let path = source.path().join("sunday.json");
    fs::write(&path, routine_file(&sunday())).unwrap();
    *fakes.files.open.lock().unwrap() = Some(path);
    invoke(&window, "routine_import_pick", json!({})).unwrap();
    invoke(&window, "routine_import_cancel", json!({})).unwrap();
    assert!(invoke(&window, "routine_import_confirm", json!({})).is_err());
    assert_eq!(template_bytes(profile.path()), None);
}

#[test]
fn a_routine_file_from_the_mcp_server_is_applied_by_the_running_app() {
    use cadence_profile::{Problem, Reply};
    use tidelog_cadence_lib::routines::remote_import;
    let profile = tempfile::tempdir().unwrap();
    let fakes = Fakes::default();
    let app = app_with(profile.path(), &fakes);
    let window = window(&app);

    let reply = remote_import(app.handle(), &routine_file(&sunday()));
    assert_eq!(
        reply,
        Reply::Imported {
            days: vec!["sat".to_owned(), "sun".to_owned()]
        }
    );
    let template = invoke(&window, "template_get", json!({})).unwrap();
    assert_eq!(template["days"]["sat"]["routine"]["id"], json!("sunday"));
    let before = template_bytes(profile.path()).unwrap();

    let bad = routine_file(
        &json!([{"id": "x", "name": "X", "days": ["mon"], "blocks": [
            {"name": "Desk", "category": "work", "placement": "soft", "minutes": 30}
        ]}]),
    );
    assert_eq!(
        remote_import(app.handle(), &bad),
        Reply::Rejected {
            issues: vec![Problem {
                location: "routines[0].blocks[0]".to_owned(),
                message: "soft blocks need a start time".to_owned()
            }]
        }
    );
    assert!(matches!(
        remote_import(app.handle(), "{"),
        Reply::Failed { .. }
    ));
    assert_eq!(template_bytes(profile.path()).unwrap(), before);
}
