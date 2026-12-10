use serde::{Deserialize, Serialize};

pub type ActivityId = String;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub id: ActivityId,
    pub name: String,
    pub color: String,
}
