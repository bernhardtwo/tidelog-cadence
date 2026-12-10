#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use cadence_mcp::{ToolError, Tools};
use cadence_profile::{Instance, Problem, Profile, Reply, Request};
use serde_json::{Value, json};

fn template_bytes(profile: &Path) -> Option<Vec<u8>> {
    fs::read(profile.join("core/template.json")).ok()
}

fn sunday() -> Value {
    json!({
        "id": "sunday",
        "name": "Slow Sunday",
        "days": ["sun"],
        "blocks": [
            {"name": "Garden", "category": "personal", "placement": "fixed", "start": "10:00", "minutes": 90},
            {"name": "Read", "category": "work", "placement": "flexible", "minutes": 45}
        ]
    })
}

fn file(routines: &Value) -> String {
    json!({"format": "tidelog-routine", "version": 1, "routines": routines}).to_string()
}

#[test]
fn list_shows_the_default_week_before_anything_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let tools = Tools::new(Profile::new(dir.path()));
    let listed: Value = serde_json::from_str(&tools.list_routines().unwrap()).unwrap();
    let ids: Vec<&str> = listed["routines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|routine| routine["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["mon-wed-fri", "tue-thu", "sat"]);
    assert_eq!(listed["routines"][0]["days"], json!(["mon", "wed", "fri"]));
    assert_eq!(
        listed["routines"][0]["blocks"][0],
        json!("Work 08:30 390 min")
    );
    assert_eq!(template_bytes(dir.path()), None);
}

#[test]
fn create_writes_the_template_atomically_when_the_app_is_not_running() {
    let dir = tempfile::tempdir().unwrap();
    let tools = Tools::new(Profile::new(dir.path()));
    let message = tools.create_routine(sunday()).unwrap();
    assert_eq!(message, "Saved routine \"Slow Sunday\" for sun.");
    let written = fs::read_to_string(dir.path().join("core/template.json")).unwrap();
    assert!(written.contains("\"Slow Sunday\""));
    assert!(!dir.path().join("core/.template.json.tmp").exists());
    let listed: Value = serde_json::from_str(&tools.list_routines().unwrap()).unwrap();
    assert!(
        listed["routines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|routine| routine["id"] == "sunday")
    );
}

#[test]
fn an_invalid_routine_is_rejected_without_touching_the_template() {
    let dir = tempfile::tempdir().unwrap();
    let tools = Tools::new(Profile::new(dir.path()));
    tools.create_routine(sunday()).unwrap();
    let before = template_bytes(dir.path()).unwrap();

    let error = tools
        .create_routine(json!({"id": "x", "name": "X", "days": ["mon"], "blocks": [
            {"name": "Desk", "category": "work", "placement": "fixed", "minutes": 30}
        ]}))
        .unwrap_err();
    assert_eq!(
        error,
        ToolError::Rejected(vec![Problem {
            location: "routines[0].blocks[0]".to_owned(),
            message: "fixed blocks need a start time".to_owned()
        }])
    );
    assert_eq!(
        error.to_string(),
        "the routine was not saved:\n  routines[0].blocks[0]: fixed blocks need a start time"
    );
    assert!(matches!(
        tools.create_routine(json!({"id": "x"})).unwrap_err(),
        ToolError::Routine(_)
    ));
    assert!(matches!(
        tools
            .import_routine(Some("{".to_owned()), None)
            .unwrap_err(),
        ToolError::Routine(_)
    ));
    assert_eq!(
        tools.import_routine(None, None).unwrap_err(),
        ToolError::NeedsOneSource
    );
    assert_eq!(template_bytes(dir.path()).unwrap(), before);
}

#[test]
fn import_takes_a_whole_file_from_text_or_from_a_path() {
    let dir = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let tools = Tools::new(Profile::new(dir.path()));
    let message = tools
        .import_routine(Some(file(&json!([sunday()]))), None)
        .unwrap();
    assert_eq!(message, "Imported 1 routine for sun.");

    let path = source.path().join("weekend.json");
    let mut saturday = sunday();
    saturday["id"] = json!("saturday");
    saturday["days"] = json!(["sat"]);
    fs::write(&path, file(&json!([saturday]))).unwrap();
    let message = tools
        .import_routine(None, Some(path.display().to_string()))
        .unwrap();
    assert_eq!(message, "Imported 1 routine for sat.");

    fs::write(&path, vec![b' '; 1024 * 1024 + 1]).unwrap();
    assert!(matches!(
        tools.import_routine(None, Some(path.display().to_string())),
        Err(ToolError::TooLarge { .. })
    ));
}

#[test]
fn export_returns_one_routine_or_all_and_can_write_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let tools = Tools::new(Profile::new(dir.path()));
    tools.create_routine(sunday()).unwrap();

    let one: Value = serde_json::from_str(
        &tools
            .export_routine(Some("sunday".to_owned()), None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(one["format"], json!("tidelog-routine"));
    assert_eq!(one["routines"].as_array().unwrap().len(), 1);
    assert_eq!(one["routines"][0]["name"], json!("Slow Sunday"));

    let all: Value = serde_json::from_str(&tools.export_routine(None, None).unwrap()).unwrap();
    assert_eq!(all["routines"].as_array().unwrap().len(), 4);

    assert_eq!(
        tools
            .export_routine(Some("nope".to_owned()), None)
            .unwrap_err(),
        ToolError::UnknownRoutine {
            id: "nope".to_owned()
        }
    );

    let target = out.path().join("sunday.tidelog-routine.json");
    let message = tools
        .export_routine(
            Some("sunday".to_owned()),
            Some(target.display().to_string()),
        )
        .unwrap();
    assert_eq!(message, format!("Wrote 1 routine to {}.", target.display()));
    let written: Value = serde_json::from_str(&fs::read_to_string(&target).unwrap()).unwrap();
    assert_eq!(written, one);
}

#[test]
fn a_running_app_applies_the_change_and_the_server_never_writes() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let Instance::Primary(mut app) = Instance::acquire(&profile).unwrap() else {
        panic!("expected to own the profile");
    };
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&seen);
    app.serve(move |request| {
        let Request::ImportRoutines { routines } = request else {
            return Reply::Done;
        };
        record.lock().unwrap().push(routines);
        Reply::Imported {
            days: vec!["sun".to_owned()],
        }
    });
    let tools = Tools::new(profile.clone());
    assert_eq!(
        tools.create_routine(sunday()).unwrap(),
        "Saved routine \"Slow Sunday\" for sun in the running app."
    );
    let sent: Value = serde_json::from_str(&seen.lock().unwrap()[0]).unwrap();
    assert_eq!(sent["routines"][0]["id"], json!("sunday"));
    assert_eq!(template_bytes(dir.path()), None);
}

#[test]
fn a_running_app_that_refuses_the_change_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let Instance::Primary(mut app) = Instance::acquire(&profile).unwrap() else {
        panic!("expected to own the profile");
    };
    app.serve(|_| Reply::Rejected {
        issues: vec![Problem {
            location: "routines[0].blocks[1]".to_owned(),
            message: "anchored block overlaps".to_owned(),
        }],
    });
    let tools = Tools::new(profile);
    assert!(matches!(
        tools.create_routine(sunday()).unwrap_err(),
        ToolError::Rejected(issues) if issues.len() == 1
    ));
    assert_eq!(template_bytes(dir.path()), None);
}
