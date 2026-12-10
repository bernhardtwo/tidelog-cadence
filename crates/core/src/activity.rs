use serde::{Deserialize, Serialize};

pub type ActivityId = String;

pub const NON_WORK_ACTIVITIES: &[&str] = &[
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
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub id: ActivityId,
    pub name: String,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<bool>,
}

impl Activity {
    #[must_use]
    pub fn counts_as_work(&self) -> bool {
        self.work
            .unwrap_or_else(|| !NON_WORK_ACTIVITIES.contains(&self.id.as_str()))
    }
}
