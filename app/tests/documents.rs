#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_core::settings_json::{AppSettings, Scheme};
use cadence_host::Profile;
use tidelog_cadence_lib::documents::{Documents, DocumentsError, EditableTemplate};

fn documents() -> (tempfile::TempDir, Documents) {
    let dir = tempfile::tempdir().unwrap();
    let documents = Documents::new(&Profile::new(dir.path()));
    (dir, documents)
}

#[test]
fn settings_start_from_the_defaults_and_survive_a_save() {
    let (dir, documents) = documents();
    assert_eq!(documents.settings().unwrap(), AppSettings::default());
    let mut settings = AppSettings::default();
    settings.appearance.scheme = Scheme::Light;
    settings.default_reps = 25;
    documents.save_settings(&settings).unwrap();
    assert!(dir.path().join("core/settings.json").is_file());
    assert_eq!(documents.settings().unwrap(), settings);
}

#[test]
fn invalid_settings_are_refused_and_not_written() {
    let (dir, documents) = documents();
    let settings = AppSettings {
        max_snoozes: 99,
        ..AppSettings::default()
    };
    assert!(matches!(
        documents.save_settings(&settings),
        Err(DocumentsError::Document(_))
    ));
    assert!(!dir.path().join("core/settings.json").exists());
}

#[test]
fn the_bundled_template_is_used_until_one_is_saved() {
    let (dir, documents) = documents();
    let template = documents.template().unwrap();
    assert!(template.week.days.iter().any(Option::is_some));
    assert!(!dir.path().join("core/template.json").exists());
}

#[test]
fn an_editable_template_round_trips_and_saves_when_valid() {
    let (dir, documents) = documents();
    let editable = EditableTemplate::from(documents.template().unwrap());
    let json = serde_json::to_value(&editable).unwrap();
    assert!(json["days"]["mon"]["blocks"].is_array());
    assert!(json["days"]["sun"].is_null() || json["days"]["sun"].is_object());
    let back: EditableTemplate = serde_json::from_value(json).unwrap();
    assert_eq!(documents.save_template(back).unwrap(), Vec::new());
    assert!(dir.path().join("core/template.json").is_file());
}

#[test]
fn a_template_with_problems_is_not_saved() {
    let (dir, documents) = documents();
    let mut json =
        serde_json::to_value(EditableTemplate::from(documents.template().unwrap())).unwrap();
    json["days"]["mon"]["blocks"][0]["activity"] = "missing".into();
    let editable: EditableTemplate = serde_json::from_value(json).unwrap();
    let issues = documents.save_template(editable).unwrap();
    assert_eq!(issues.len(), 1);
    assert!(
        issues[0].location.starts_with("week.mon"),
        "{}",
        issues[0].location
    );
    assert!(!dir.path().join("core/template.json").exists());
}

#[test]
fn saving_the_template_waits_for_the_template_lock() {
    let dir = tempfile::tempdir().unwrap();
    let profile = Profile::new(dir.path());
    let documents = Documents::new(&profile);
    let editable = EditableTemplate::from(documents.template().unwrap());
    let held = profile.lock("template").unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    let writer = std::thread::spawn(move || {
        let issues = documents.save_template(editable).unwrap();
        sender.send(issues).unwrap();
    });
    assert!(
        receiver
            .recv_timeout(std::time::Duration::from_millis(200))
            .is_err()
    );
    assert!(!dir.path().join("core/template.json").exists());
    drop(held);
    assert_eq!(
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap(),
        Vec::new()
    );
    writer.join().unwrap();
    assert!(dir.path().join("core/template.json").is_file());
}
