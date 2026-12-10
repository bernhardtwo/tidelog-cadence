use cadence_core::activity::Activity;
use cadence_core::block::{DayTemplate, WeekTemplate};
use cadence_core::document::DocumentError;
use cadence_core::settings_json::{AppSettings, parse_settings, serialize_settings};
use cadence_core::template_json::{
    TemplateDocument, TemplateError, parse_template, serialize_template, validate,
};
use cadence_host::{ModuleStore, Profile, StoreError};
use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "settings.json";
const TEMPLATE_FILE: &str = "template.json";
const DEFAULT_TEMPLATE: &str = include_str!("../resources/default_template.json");

#[derive(Debug, thiserror::Error)]
pub enum DocumentsError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Document(#[from] DocumentError),
    #[error(transparent)]
    Template(#[from] TemplateError),
    #[error("{0} is not UTF-8")]
    Encoding(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeekDays {
    pub mon: Option<DayTemplate>,
    pub tue: Option<DayTemplate>,
    pub wed: Option<DayTemplate>,
    pub thu: Option<DayTemplate>,
    pub fri: Option<DayTemplate>,
    pub sat: Option<DayTemplate>,
    pub sun: Option<DayTemplate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditableTemplate {
    pub activities: Vec<Activity>,
    pub days: WeekDays,
    #[serde(
        rename = "routineExtensions",
        default,
        skip_serializing_if = "serde_json::Map::is_empty"
    )]
    pub routine_extensions: serde_json::Map<String, serde_json::Value>,
}

impl From<TemplateDocument> for EditableTemplate {
    fn from(document: TemplateDocument) -> Self {
        let [mon, tue, wed, thu, fri, sat, sun] = document.week.days;
        Self {
            activities: document.activities,
            routine_extensions: document.routine_extensions,
            days: WeekDays {
                mon,
                tue,
                wed,
                thu,
                fri,
                sat,
                sun,
            },
        }
    }
}

impl From<EditableTemplate> for TemplateDocument {
    fn from(editable: EditableTemplate) -> Self {
        let WeekDays {
            mon,
            tue,
            wed,
            thu,
            fri,
            sat,
            sun,
        } = editable.days;
        Self {
            activities: editable.activities,
            week: WeekTemplate {
                days: [mon, tue, wed, thu, fri, sat, sun],
            },
            routine_extensions: editable.routine_extensions,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TemplateIssue {
    pub location: String,
    pub message: String,
}

pub struct Documents {
    store: ModuleStore,
}

fn text(bytes: Vec<u8>, name: &'static str) -> Result<String, DocumentsError> {
    String::from_utf8(bytes).map_err(|_| DocumentsError::Encoding(name))
}

impl Documents {
    #[must_use]
    pub fn new(profile: &Profile) -> Self {
        Self {
            store: profile.core_store(),
        }
    }

    pub fn settings(&self) -> Result<AppSettings, DocumentsError> {
        match self.store.read_optional(SETTINGS_FILE)? {
            None => Ok(AppSettings::default()),
            Some(bytes) => Ok(parse_settings(&text(bytes, SETTINGS_FILE)?)?),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), DocumentsError> {
        settings.validate()?;
        self.store
            .write(SETTINGS_FILE, serialize_settings(settings)?.as_bytes())?;
        Ok(())
    }

    pub fn template(&self) -> Result<TemplateDocument, DocumentsError> {
        let source = match self.store.read_optional(TEMPLATE_FILE)? {
            None => DEFAULT_TEMPLATE.to_owned(),
            Some(bytes) => text(bytes, TEMPLATE_FILE)?,
        };
        Ok(parse_template(&source)?)
    }

    pub fn save_template(
        &self,
        editable: EditableTemplate,
    ) -> Result<Vec<TemplateIssue>, DocumentsError> {
        self.save_document(&TemplateDocument::from(editable))
    }

    pub fn save_document(
        &self,
        document: &TemplateDocument,
    ) -> Result<Vec<TemplateIssue>, DocumentsError> {
        let issues: Vec<TemplateIssue> = validate(document)
            .into_iter()
            .map(|issue| TemplateIssue {
                location: issue.location,
                message: issue.issue.to_string(),
            })
            .collect();
        if issues.is_empty() {
            self.store
                .write(TEMPLATE_FILE, serialize_template(document)?.as_bytes())?;
        }
        Ok(issues)
    }
}
