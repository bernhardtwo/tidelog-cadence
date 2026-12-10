use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::activity::{Activity, ActivityId};
use crate::block::{BlockKind, BlockTemplate, DayTemplate, WeekTemplate};
use crate::document::{self, DocumentError};
use crate::time::{MINUTES_PER_DAY, Minutes, format_time_of_day};

pub const TEMPLATE_VERSION: u32 = 1;
pub const DEFAULT_TEMPLATE: &str = include_str!("../resources/default_template.json");

const WEEKDAY_KEYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const WORKDAYS: usize = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TemplateDocument {
    pub activities: Vec<Activity>,
    pub week: WeekTemplate,
    pub routine_extensions: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Issue {
    #[error("unknown activity id \"{id}\"")]
    UnknownActivity { id: ActivityId },
    #[error("{kind} blocks need a start time")]
    StartRequired { kind: BlockKind },
    #[error("flexible blocks are placed in sequence and do not take a start time")]
    StartNotAllowed,
    #[error("start must lie between 00:00 and 23:59")]
    StartOutOfRange,
    #[error("duration must be greater than zero")]
    DurationNotPositive,
    #[error("pomodoro focus must be greater than zero")]
    FocusNotPositive,
    #[error("pomodoro breaks cannot be negative")]
    BreakNegative,
    #[error("pomodoro count must be greater than zero")]
    CountNotPositive,
    #[error("a block needs a duration or a pomodoro plan with a count")]
    DurationMissing,
    #[error("the pomodoro plan resolves to a zero duration")]
    ZeroResolvedDuration,
    #[error(
        "block crosses midnight ({} plus {} minutes)",
        format_time_of_day(*start),
        duration.get()
    )]
    CrossesMidnight { start: Minutes, duration: Minutes },
    #[error("dayStart must lie between 00:00 and 23:59")]
    DayStartOutOfRange,
    #[error("dayCutoff must lie between 00:00 and 23:59")]
    DayCutoffOutOfRange,
    #[error("dayCutoff must be later than dayStart")]
    CutoffBeforeStart,
    #[error(
        "anchored block overlaps anchored block {other} ({} to {})",
        format_time_of_day(*start),
        format_time_of_day(*end)
    )]
    AnchoredOverlap {
        other: usize,
        start: Minutes,
        end: Minutes,
    },
    #[error("activity id cannot be empty")]
    ActivityIdEmpty,
    #[error("duplicate activity id \"{id}\"")]
    DuplicateActivity { id: ActivityId },
    #[error("expected a color formatted as #RRGGBB")]
    BadColor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub location: String,
    pub issue: Issue,
}

impl fmt::Display for ValidationIssue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.location, self.issue)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    #[error("template is not a valid document: {0}")]
    Document(#[from] DocumentError),
    #[error("{}", describe_issues(.0))]
    Invalid(Vec<ValidationIssue>),
}

fn describe_issues(issues: &[ValidationIssue]) -> String {
    let noun = if issues.len() == 1 {
        "problem"
    } else {
        "problems"
    };
    let mut message = format!("template has {} {noun}:", issues.len());
    for issue in issues {
        message.push_str("\n  ");
        message.push_str(&issue.to_string());
    }
    message
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct TemplateBody {
    activities: Vec<Activity>,
    week: WeekBody,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    routine_extensions: Map<String, Value>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WeekBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weekdays: Option<DayTemplate>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    mon: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    tue: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    wed: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    thu: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    fri: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    sat: Option<DaySlot>,
    #[serde(
        default,
        deserialize_with = "explicit",
        skip_serializing_if = "Option::is_none"
    )]
    sun: Option<DaySlot>,
}

fn explicit<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<DaySlot>, D::Error> {
    Option::<DayTemplate>::deserialize(deserializer).map(|day| Some(DaySlot(day)))
}

#[derive(Serialize)]
#[serde(transparent)]
struct DaySlot(Option<DayTemplate>);

impl WeekBody {
    fn slots(&mut self) -> [&mut Option<DaySlot>; 7] {
        [
            &mut self.mon,
            &mut self.tue,
            &mut self.wed,
            &mut self.thu,
            &mut self.fri,
            &mut self.sat,
            &mut self.sun,
        ]
    }

    fn into_week(mut self) -> WeekTemplate {
        let mut week = WeekTemplate::default();
        if let Some(shared) = &self.weekdays {
            for day in week.days.iter_mut().take(WORKDAYS) {
                *day = Some(shared.clone());
            }
        }
        for (day, slot) in week.days.iter_mut().zip(self.slots()) {
            if let Some(DaySlot(explicit)) = slot.take() {
                *day = explicit;
            }
        }
        week
    }

    fn from_week(week: &WeekTemplate) -> Self {
        let mut body = Self::default();
        let shared = week.days[0]
            .as_ref()
            .filter(|monday| {
                week.days[1..WORKDAYS]
                    .iter()
                    .all(|day| day.as_ref() == Some(*monday))
            })
            .cloned();
        let skip = if shared.is_some() { WORKDAYS } else { 0 };
        body.weekdays = shared;
        for (slot, day) in body.slots().into_iter().zip(&week.days).skip(skip) {
            *slot = day.clone().map(|day| DaySlot(Some(day)));
        }
        body
    }
}

pub fn parse_template(text: &str) -> Result<TemplateDocument, TemplateError> {
    let body: TemplateBody = document::parse(text, TEMPLATE_VERSION)?;
    Ok(TemplateDocument {
        activities: body.activities,
        week: body.week.into_week(),
        routine_extensions: body.routine_extensions,
    })
}

pub fn serialize_template(template: &TemplateDocument) -> Result<String, DocumentError> {
    let body = TemplateBody {
        activities: template.activities.clone(),
        week: WeekBody::from_week(&template.week),
        routine_extensions: template.routine_extensions.clone(),
    };
    document::serialize(&body, TEMPLATE_VERSION)
}

pub fn load_template(text: &str) -> Result<TemplateDocument, TemplateError> {
    let template = parse_template(text)?;
    let issues = validate(&template);
    if issues.is_empty() {
        Ok(template)
    } else {
        Err(TemplateError::Invalid(issues))
    }
}

#[must_use]
pub fn validate(template: &TemplateDocument) -> Vec<ValidationIssue> {
    let mut issues = Issues::default();
    let mut known = BTreeSet::new();
    for (index, activity) in template.activities.iter().enumerate() {
        let location = format!("activities[{index}]");
        if activity.id.is_empty() {
            issues.push(&location, Issue::ActivityIdEmpty);
        } else if !known.insert(activity.id.as_str()) {
            issues.push(
                &location,
                Issue::DuplicateActivity {
                    id: activity.id.clone(),
                },
            );
        }
        if !is_hex_color(&activity.color) {
            issues.push(&format!("{location}.color"), Issue::BadColor);
        }
    }

    let days = &template.week.days;
    for (index, day) in days.iter().enumerate() {
        let Some(day) = day else {
            continue;
        };
        let repeated = days[..index]
            .iter()
            .any(|earlier| earlier.as_ref() == Some(day));
        if !repeated {
            validate_day(
                day,
                &known,
                &format!("week.{}", WEEKDAY_KEYS[index]),
                &mut issues,
            );
        }
    }
    issues.0
}

#[derive(Default)]
struct Issues(Vec<ValidationIssue>);

impl Issues {
    fn push(&mut self, location: &str, issue: Issue) {
        self.0.push(ValidationIssue {
            location: location.to_owned(),
            issue,
        });
    }
}

fn is_hex_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn validate_day(day: &DayTemplate, known: &BTreeSet<&str>, location: &str, issues: &mut Issues) {
    if !day.day_start.is_valid_time_of_day() {
        issues.push(&format!("{location}.dayStart"), Issue::DayStartOutOfRange);
    }
    if !day.day_cutoff.is_valid_time_of_day() {
        issues.push(&format!("{location}.dayCutoff"), Issue::DayCutoffOutOfRange);
    }
    if day.day_cutoff <= day.day_start {
        issues.push(&format!("{location}.dayCutoff"), Issue::CutoffBeforeStart);
    }

    let mut anchored = Vec::new();
    for (index, block) in day.blocks.iter().enumerate() {
        validate_block(block, known, &format!("{location}.blocks[{index}]"), issues);
        if block.kind == BlockKind::Anchored
            && let Some(start) = block.start
            && let Some(duration) = block
                .resolved_duration()
                .filter(|duration| *duration > Minutes::ZERO)
        {
            anchored.push((start, index, start + duration));
        }
    }
    anchored.sort_unstable();
    for pair in anchored.windows(2) {
        let [(start, other, end), (current_start, current, _)] = [pair[0], pair[1]];
        if current_start < end {
            issues.push(
                &format!("{location}.blocks[{current}]"),
                Issue::AnchoredOverlap { other, start, end },
            );
        }
    }
}

fn validate_block(
    block: &BlockTemplate,
    known: &BTreeSet<&str>,
    location: &str,
    issues: &mut Issues,
) {
    if !known.contains(block.activity_id.as_str()) {
        issues.push(
            location,
            Issue::UnknownActivity {
                id: block.activity_id.clone(),
            },
        );
    }
    let needs_start = block.kind != BlockKind::Flexible;
    match (needs_start, block.start) {
        (true, None) => issues.push(location, Issue::StartRequired { kind: block.kind }),
        (false, Some(_)) => issues.push(location, Issue::StartNotAllowed),
        _ => {}
    }
    if block
        .start
        .is_some_and(|start| !start.is_valid_time_of_day())
    {
        issues.push(location, Issue::StartOutOfRange);
    }
    if block
        .duration
        .is_some_and(|duration| duration <= Minutes::ZERO)
    {
        issues.push(location, Issue::DurationNotPositive);
    }
    if let Some(plan) = &block.pomodoro {
        if plan.focus <= Minutes::ZERO {
            issues.push(location, Issue::FocusNotPositive);
        }
        if plan.short_break < Minutes::ZERO || plan.long_break < Minutes::ZERO {
            issues.push(location, Issue::BreakNegative);
        }
        if plan.count == Some(0) {
            issues.push(location, Issue::CountNotPositive);
        }
    }

    match block.resolved_duration() {
        None => issues.push(location, Issue::DurationMissing),
        Some(duration) if duration <= Minutes::ZERO => {
            if block.duration.is_none() {
                issues.push(location, Issue::ZeroResolvedDuration);
            }
        }
        Some(duration) => {
            if let Some(start) = block.start.filter(|start| start.is_valid_time_of_day())
                && start + duration > MINUTES_PER_DAY
            {
                issues.push(location, Issue::CrossesMidnight { start, duration });
            }
        }
    }
}
