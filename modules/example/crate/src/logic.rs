use std::collections::BTreeMap;

use cadence_host::CoreEvent;
use cadence_manifest::SettingValue;

#[must_use]
pub fn greeting(settings: &BTreeMap<String, SettingValue>, name: &str) -> String {
    let salutation = match settings.get("greeting") {
        Some(SettingValue::Text(text)) => text.as_str(),
        _ => "Hello",
    };
    let shout = matches!(settings.get("shout"), Some(SettingValue::Toggle(true)));
    let name = match name.trim() {
        "" => "friend",
        trimmed => trimmed,
    };
    let text = format!("{salutation}, {name}");
    if shout { text.to_uppercase() } else { text }
}

pub fn log_line(event: &CoreEvent) -> Result<Option<String>, serde_json::Error> {
    match event {
        CoreEvent::Pomodoro(_) => Ok(Some(format!("{}\n", serde_json::to_string(event)?))),
        CoreEvent::Block(_) => Ok(None),
    }
}
