use serde::{Deserialize, Serialize};

pub type ActivityId = String;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    #[default]
    Work,
    Meal,
    Rest,
    Personal,
}

impl Category {
    #[must_use]
    pub const fn is_work(self) -> bool {
        matches!(self, Self::Work)
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Meal => "meal",
            Self::Rest => "rest",
            Self::Personal => "personal",
        }
    }
}

pub const NON_WORK_ACTIVITIES: &[(&str, Category)] = &[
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub id: ActivityId,
    pub name: String,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,
}

impl Activity {
    #[must_use]
    pub fn resolved_category(&self) -> Category {
        self.category.unwrap_or_else(|| {
            NON_WORK_ACTIVITIES
                .iter()
                .find(|(id, _)| *id == self.id)
                .map_or(Category::Work, |(_, category)| *category)
        })
    }

    #[must_use]
    pub fn counts_as_work(&self) -> bool {
        self.resolved_category().is_work()
    }
}
