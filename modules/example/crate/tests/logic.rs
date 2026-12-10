use std::collections::BTreeMap;

use cadence_host::{CoreEvent, Phase, PomodoroEvent};
use cadence_manifest::SettingValue;
use cadence_module_example::{greeting, log_line};

fn settings(greeting: &str, shout: bool) -> BTreeMap<String, SettingValue> {
    BTreeMap::from([
        (
            "greeting".to_owned(),
            SettingValue::Text(greeting.to_owned()),
        ),
        ("shout".to_owned(), SettingValue::Toggle(shout)),
    ])
}

#[test]
fn the_greeting_follows_the_settings() {
    assert_eq!(greeting(&settings("Hello", false), "Ada"), "Hello, Ada");
    assert_eq!(greeting(&settings("Hola", true), "Ada"), "HOLA, ADA");
}

#[test]
fn a_blank_name_is_greeted_as_friend() {
    assert_eq!(greeting(&settings("Hello", false), "  "), "Hello, friend");
}

#[test]
fn missing_settings_fall_back_to_plain_hello() {
    assert_eq!(greeting(&BTreeMap::new(), "Ada"), "Hello, Ada");
}

#[test]
fn pomodoro_events_become_one_json_line_each() {
    let line = log_line(&CoreEvent::Pomodoro(PomodoroEvent::Started {
        phase: Phase::Focus,
        at: 7,
    }))
    .unwrap();
    assert_eq!(
        line.as_deref(),
        Some("{\"topic\":\"pomodoro\",\"kind\":\"started\",\"phase\":\"focus\",\"at\":7}\n")
    );
}

#[test]
fn block_events_are_not_logged() {
    let event = CoreEvent::Block(cadence_host::BlockEvent::Started {
        name: "Deep work".to_owned(),
        at: 1,
    });
    assert_eq!(log_line(&event).unwrap(), None);
}
