use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::activity::{Activity, Category};
use crate::block::{BlockKind, BlockMode, BlockTemplate, DayTemplate, PomodoroPlan, RoutineTag};
use crate::template_json::{Issue, TemplateDocument, validate};
use crate::time::{Minutes, clock_time, time_of_day};

pub const ROUTINE_FORMAT: &str = "tidelog-routine";
pub const ROUTINE_VERSION: u32 = 1;

const FORMAT_KEY: &str = "format";
const VERSION_KEY: &str = "version";
const CADENCE_KEY: &str = "x-cadence";
const POMODORO_KEY: &str = "pomodoro";
const UNASSIGNED_KEY: &str = "unassignedRoutines";
const MODE_KEY: &str = "mode";
const PUSHUPS_KEY: &str = "pushupsOnBreak";
const FULLSCREEN_KEY: &str = "fullscreenAlarm";
const DEFAULT_DAY_START: Minutes = time_of_day(8, 0);
const DEFAULT_DAY_END: Minutes = time_of_day(23, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Day {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Day {
    pub const ALL: [Self; 7] = [
        Self::Mon,
        Self::Tue,
        Self::Wed,
        Self::Thu,
        Self::Fri,
        Self::Sat,
        Self::Sun,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Mon => "mon",
            Self::Tue => "tue",
            Self::Wed => "wed",
            Self::Thu => "thu",
            Self::Fri => "fri",
            Self::Sat => "sat",
            Self::Sun => "sun",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Mon => "Mon",
            Self::Tue => "Tue",
            Self::Wed => "Wed",
            Self::Thu => "Thu",
            Self::Fri => "Fri",
            Self::Sat => "Sat",
            Self::Sun => "Sun",
        }
    }
}

impl fmt::Display for Day {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Placement {
    Fixed,
    Flexible,
    Soft,
}

impl Placement {
    const fn kind(self) -> BlockKind {
        match self {
            Self::Fixed => BlockKind::Anchored,
            Self::Flexible => BlockKind::Flexible,
            Self::Soft => BlockKind::Soft,
        }
    }

    const fn of(kind: BlockKind) -> Self {
        match kind {
            BlockKind::Anchored => Self::Fixed,
            BlockKind::Flexible => Self::Flexible,
            BlockKind::Soft => Self::Soft,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Flexible => "flexible",
            Self::Soft => "soft",
        }
    }
}

impl fmt::Display for Placement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutineFile {
    pub routines: Vec<Routine>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Routine {
    pub id: String,
    pub name: String,
    pub days: Vec<Day>,
    #[serde(
        default,
        with = "clock_time::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_start: Option<Minutes>,
    #[serde(
        default,
        with = "clock_time::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub day_end: Option<Minutes>,
    pub blocks: Vec<RoutineBlock>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineBlock {
    pub name: String,
    pub category: Category,
    pub placement: Placement,
    #[serde(
        default,
        with = "clock_time::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub start: Option<Minutes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    #[serde(
        default,
        with = "clock_time::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub end: Option<Minutes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pomodoro: Option<RoutinePomodoro>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutinePomodoro {
    pub focus_minutes: u32,
    pub break_minutes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_break_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long_break_every: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RoutineProblem {
    #[error("routine id cannot be empty")]
    EmptyRoutineId,
    #[error("another routine already uses the id \"{id}\"")]
    DuplicateRoutineId { id: String },
    #[error("{day} is listed twice")]
    DuplicateDay { day: Day },
    #[error("{day} already belongs to routine \"{first}\"")]
    DayClaimedTwice { day: Day, first: String },
    #[error("block name cannot be empty")]
    EmptyBlockName,
    #[error("{placement} blocks need a start time")]
    StartRequired { placement: Placement },
    #[error("end needs a start")]
    EndWithoutStart,
    #[error("end must be later than start")]
    EndBeforeStart,
    #[error("expected a color formatted as #RRGGBB")]
    BadColor,
    #[error("{0}")]
    Template(Issue),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineIssue {
    pub location: String,
    pub problem: RoutineProblem,
}

impl fmt::Display for RoutineIssue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.location, self.problem)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RoutineError {
    #[error("not valid JSON: {message}")]
    Syntax { message: String },
    #[error("expected a JSON object")]
    NotAnObject,
    #[error("not a Tidelog routine file: \"format\" is {found}")]
    WrongFormat { found: String },
    #[error("missing \"version\"")]
    MissingVersion,
    #[error("unsupported routine file version {found}, expected {ROUTINE_VERSION}")]
    UnsupportedVersion { found: i64 },
    #[error("{path}: {message}")]
    Schema { path: String, message: String },
    #[error("{}", describe_issues(.0))]
    Invalid(Vec<RoutineIssue>),
    #[error("could not write the routine file: {message}")]
    Serialize { message: String },
}

fn describe_issues(issues: &[RoutineIssue]) -> String {
    let noun = if issues.len() == 1 {
        "problem"
    } else {
        "problems"
    };
    let mut message = format!("routine file has {} {noun}:", issues.len());
    for issue in issues {
        message.push_str("\n  ");
        message.push_str(&issue.to_string());
    }
    message
}

pub fn parse_routines(text: &str) -> Result<RoutineFile, RoutineError> {
    let value: Value = serde_json::from_str(text).map_err(|error| RoutineError::Syntax {
        message: error.to_string(),
    })?;
    let Value::Object(mut object) = value else {
        return Err(RoutineError::NotAnObject);
    };
    match object.remove(FORMAT_KEY) {
        Some(Value::String(format)) if format == ROUTINE_FORMAT => {}
        Some(other) => {
            return Err(RoutineError::WrongFormat {
                found: other.to_string(),
            });
        }
        None => {
            return Err(RoutineError::WrongFormat {
                found: "nothing".to_owned(),
            });
        }
    }
    let version = object
        .remove(VERSION_KEY)
        .ok_or(RoutineError::MissingVersion)?;
    let found = version.as_i64().ok_or_else(|| RoutineError::Schema {
        path: VERSION_KEY.to_owned(),
        message: format!("expected an integer, got {version}"),
    })?;
    if found != i64::from(ROUTINE_VERSION) {
        return Err(RoutineError::UnsupportedVersion { found });
    }
    serde_path_to_error::deserialize(Value::Object(object)).map_err(|error| RoutineError::Schema {
        path: error.path().to_string(),
        message: error.into_inner().to_string(),
    })
}

#[derive(Serialize)]
struct Envelope<'a> {
    format: &'static str,
    version: u32,
    #[serde(flatten)]
    body: &'a RoutineFile,
}

pub fn serialize_routines(file: &RoutineFile) -> Result<String, RoutineError> {
    let envelope = Envelope {
        format: ROUTINE_FORMAT,
        version: ROUTINE_VERSION,
        body: file,
    };
    serde_json::to_string_pretty(&envelope)
        .map(|mut text| {
            text.push('\n');
            text
        })
        .map_err(|error| RoutineError::Serialize {
            message: error.to_string(),
        })
}

#[must_use]
pub fn export_routines(template: &TemplateDocument) -> RoutineFile {
    let activities: BTreeMap<&str, &Activity> = template
        .activities
        .iter()
        .map(|activity| (activity.id.as_str(), activity))
        .collect();
    let mut groups: Vec<(&DayTemplate, Vec<Day>)> = Vec::new();
    for day in Day::ALL {
        let Some(template_day) = template.week.days[day.index()].as_ref() else {
            continue;
        };
        match groups.iter_mut().find(|(seen, _)| *seen == template_day) {
            Some((_, days)) => days.push(day),
            None => groups.push((template_day, vec![day])),
        }
    }
    let mut extra = template.routine_extensions.clone();
    let unassigned = take_unassigned(&mut extra);
    let mut used = BTreeSet::new();
    let mut routines: Vec<Routine> = groups
        .into_iter()
        .map(|(day, days)| export_day(day, days, &activities, &mut used))
        .collect();
    routines.extend(
        unassigned
            .into_iter()
            .filter(|routine| used.insert(routine.id.clone())),
    );
    RoutineFile { routines, extra }
}

fn take_unassigned(extra: &mut Map<String, Value>) -> Vec<Routine> {
    let Some(Value::Object(cadence)) = extra.get_mut(CADENCE_KEY) else {
        return Vec::new();
    };
    let routines = cadence
        .remove(UNASSIGNED_KEY)
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    if cadence.is_empty() {
        extra.remove(CADENCE_KEY);
    }
    routines
}

fn export_day(
    day: &DayTemplate,
    days: Vec<Day>,
    activities: &BTreeMap<&str, &Activity>,
    used: &mut BTreeSet<String>,
) -> Routine {
    let generated = days
        .iter()
        .map(|day| day.key())
        .collect::<Vec<_>>()
        .join("-");
    let wanted = day.routine.as_ref().map_or(generated, |tag| tag.id.clone());
    let mut id = wanted.clone();
    let mut suffix = 2;
    while !used.insert(id.clone()) {
        id = format!("{wanted}-{suffix}");
        suffix += 1;
    }
    let name = day.routine.as_ref().map_or_else(
        || {
            days.iter()
                .map(|day| day.label())
                .collect::<Vec<_>>()
                .join(", ")
        },
        |tag| tag.name.clone(),
    );
    Routine {
        id,
        name,
        days,
        day_start: Some(day.day_start),
        day_end: Some(day.day_cutoff),
        blocks: day
            .blocks
            .iter()
            .map(|block| export_block(block, activities.get(block.activity_id.as_str()).copied()))
            .collect(),
        extra: day
            .routine
            .as_ref()
            .map_or_else(Map::new, |tag| tag.extensions.clone()),
    }
}

fn export_block(block: &BlockTemplate, activity: Option<&Activity>) -> RoutineBlock {
    let mut extra = block.extensions.clone();
    let pomodoro_extra = match extra.remove(POMODORO_KEY) {
        Some(Value::Object(fields)) => fields,
        _ => Map::new(),
    };
    let mut cadence = match extra.remove(CADENCE_KEY) {
        Some(Value::Object(fields)) => fields,
        _ => Map::new(),
    };
    if block.mode != BlockMode::Plain {
        cadence.insert(
            MODE_KEY.to_owned(),
            serde_json::to_value(block.mode).unwrap_or(Value::Null),
        );
    }
    if block.pushups_on_break {
        cadence.insert(PUSHUPS_KEY.to_owned(), Value::Bool(true));
    }
    if !block.fullscreen_alarm {
        cadence.insert(FULLSCREEN_KEY.to_owned(), Value::Bool(false));
    }
    if !cadence.is_empty() {
        extra.insert(CADENCE_KEY.to_owned(), Value::Object(cadence));
    }
    RoutineBlock {
        name: activity.map_or_else(|| block.activity_id.clone(), |found| found.name.clone()),
        category: activity.map_or(Category::Work, Activity::resolved_category),
        placement: Placement::of(block.kind),
        start: block.start,
        minutes: block
            .duration
            .and_then(|duration| u32::try_from(duration.get()).ok()),
        end: None,
        pomodoro: block.pomodoro.map(|plan| RoutinePomodoro {
            focus_minutes: whole(plan.focus),
            break_minutes: whole(plan.short_break),
            long_break_minutes: Some(whole(plan.long_break)),
            long_break_every: Some(plan.long_break_every),
            count: plan.count,
            extra: pomodoro_extra,
        }),
        activity: Some(block.activity_id.clone()),
        color: activity.map(|found| found.color.clone()),
        extra,
    }
}

fn whole(minutes: Minutes) -> u32 {
    u32::try_from(minutes.get()).unwrap_or(0)
}

pub fn import_routines(
    template: &TemplateDocument,
    file: &RoutineFile,
) -> Result<TemplateDocument, RoutineError> {
    let issues = check_file(file);
    if !issues.is_empty() {
        return Err(RoutineError::Invalid(issues));
    }
    let mut result = template.clone();
    let mut owner = [None; 7];
    let mut unassigned = Vec::new();
    for (index, routine) in file.routines.iter().enumerate() {
        let day = import_day(routine, &mut result.activities);
        if routine.days.is_empty() {
            unassigned.push(routine.clone());
        }
        for listed in &routine.days {
            result.week.days[listed.index()] = Some(day.clone());
            owner[listed.index()] = Some(index);
        }
    }
    result.routine_extensions.clone_from(&file.extra);
    if !unassigned.is_empty() {
        let cadence = result
            .routine_extensions
            .entry(CADENCE_KEY)
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(fields) = cadence {
            fields.insert(
                UNASSIGNED_KEY.to_owned(),
                serde_json::to_value(&unassigned).unwrap_or(Value::Null),
            );
        }
    }
    let template_issues: Vec<RoutineIssue> = validate(&result)
        .into_iter()
        .map(|issue| RoutineIssue {
            location: relocate(&issue.location, &owner),
            problem: RoutineProblem::Template(issue.issue),
        })
        .collect();
    if template_issues.is_empty() {
        Ok(result)
    } else {
        Err(RoutineError::Invalid(template_issues))
    }
}

fn relocate(location: &str, owner: &[Option<usize>; 7]) -> String {
    let Some(rest) = location.strip_prefix("week.") else {
        return location.to_owned();
    };
    let (key, tail) = rest.split_once('.').unwrap_or((rest, ""));
    let Some(index) = Day::ALL
        .iter()
        .find(|day| day.key() == key)
        .and_then(|day| owner[day.index()])
    else {
        return location.to_owned();
    };
    let tail = tail.replacen("dayCutoff", "dayEnd", 1);
    if tail.is_empty() {
        format!("routines[{index}]")
    } else {
        format!("routines[{index}].{tail}")
    }
}

fn check_file(file: &RoutineFile) -> Vec<RoutineIssue> {
    let mut issues = Vec::new();
    let mut push = |location: String, problem: RoutineProblem| {
        issues.push(RoutineIssue { location, problem });
    };
    let mut ids = BTreeSet::new();
    let mut claimed: BTreeMap<Day, &str> = BTreeMap::new();
    for (index, routine) in file.routines.iter().enumerate() {
        let at = format!("routines[{index}]");
        if routine.id.is_empty() {
            push(format!("{at}.id"), RoutineProblem::EmptyRoutineId);
        } else if !ids.insert(routine.id.as_str()) {
            push(
                format!("{at}.id"),
                RoutineProblem::DuplicateRoutineId {
                    id: routine.id.clone(),
                },
            );
        }
        let mut seen = BTreeSet::new();
        for (position, day) in routine.days.iter().enumerate() {
            let location = format!("{at}.days[{position}]");
            if !seen.insert(*day) {
                push(location, RoutineProblem::DuplicateDay { day: *day });
            } else if let Some(first) = claimed.get(day) {
                push(
                    location,
                    RoutineProblem::DayClaimedTwice {
                        day: *day,
                        first: (*first).to_owned(),
                    },
                );
            }
        }
        for day in &routine.days {
            claimed.entry(*day).or_insert(routine.id.as_str());
        }
        for (position, block) in routine.blocks.iter().enumerate() {
            let location = format!("{at}.blocks[{position}]");
            if block.name.trim().is_empty() {
                push(location.clone(), RoutineProblem::EmptyBlockName);
            }
            if block.placement != Placement::Flexible && block.start.is_none() {
                push(
                    location.clone(),
                    RoutineProblem::StartRequired {
                        placement: block.placement,
                    },
                );
            }
            match (block.start, block.end) {
                (None, Some(_)) => push(location.clone(), RoutineProblem::EndWithoutStart),
                (Some(start), Some(end)) if block.minutes.is_none() && end <= start => {
                    push(location.clone(), RoutineProblem::EndBeforeStart);
                }
                _ => {}
            }
            if block
                .color
                .as_deref()
                .is_some_and(|color| !is_hex_color(color))
            {
                push(format!("{location}.color"), RoutineProblem::BadColor);
            }
        }
    }
    issues
}

fn is_hex_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

fn import_day(routine: &Routine, activities: &mut Vec<Activity>) -> DayTemplate {
    let first_fixed = routine
        .blocks
        .iter()
        .filter(|block| block.placement == Placement::Fixed)
        .filter_map(|block| block.start)
        .min();
    DayTemplate {
        day_start: routine
            .day_start
            .or(first_fixed)
            .unwrap_or(DEFAULT_DAY_START),
        day_cutoff: routine.day_end.unwrap_or(DEFAULT_DAY_END),
        blocks: routine
            .blocks
            .iter()
            .map(|block| import_block(block, activities))
            .collect(),
        routine: Some(RoutineTag {
            id: routine.id.clone(),
            name: routine.name.clone(),
            extensions: routine.extra.clone(),
        }),
    }
}

fn import_block(block: &RoutineBlock, activities: &mut Vec<Activity>) -> BlockTemplate {
    let id = block.activity.clone().unwrap_or_else(|| slug(&block.name));
    upsert_activity(activities, &id, block);
    let mut extensions = block.extra.clone();
    let mut mode = BlockMode::Plain;
    let mut pushups_on_break = false;
    let mut fullscreen_alarm = true;
    if let Some(Value::Object(mut cadence)) = extensions.remove(CADENCE_KEY) {
        if let Some(found) = cadence
            .get(MODE_KEY)
            .and_then(|value| serde_json::from_value::<BlockMode>(value.clone()).ok())
        {
            mode = found;
            cadence.remove(MODE_KEY);
        }
        if let Some(Value::Bool(found)) = cadence.get(PUSHUPS_KEY) {
            pushups_on_break = *found;
            cadence.remove(PUSHUPS_KEY);
        }
        if let Some(Value::Bool(found)) = cadence.get(FULLSCREEN_KEY) {
            fullscreen_alarm = *found;
            cadence.remove(FULLSCREEN_KEY);
        }
        if !cadence.is_empty() {
            extensions.insert(CADENCE_KEY.to_owned(), Value::Object(cadence));
        }
    }
    if let Some(plan) = block
        .pomodoro
        .as_ref()
        .filter(|plan| !plan.extra.is_empty())
    {
        extensions.insert(POMODORO_KEY.to_owned(), Value::Object(plan.extra.clone()));
    }
    let duration = block.minutes.map(minutes).or_else(|| {
        let (start, end) = (block.start?, block.end?);
        Some(end - start)
    });
    BlockTemplate {
        activity_id: id,
        kind: block.placement.kind(),
        start: block
            .start
            .filter(|_| block.placement != Placement::Flexible),
        duration,
        pomodoro: block.pomodoro.as_ref().map(|plan| PomodoroPlan {
            focus: minutes(plan.focus_minutes),
            short_break: minutes(plan.break_minutes),
            long_break: minutes(plan.long_break_minutes.unwrap_or(plan.break_minutes)),
            long_break_every: plan.long_break_every.unwrap_or(0),
            count: plan.count,
        }),
        pushups_on_break,
        fullscreen_alarm,
        mode,
        extensions,
    }
}

fn minutes(value: u32) -> Minutes {
    Minutes::new(i32::try_from(value).unwrap_or(i32::MAX))
}

fn upsert_activity(activities: &mut Vec<Activity>, id: &str, block: &RoutineBlock) {
    let probe = Activity {
        id: id.to_owned(),
        ..Activity::default()
    };
    let category = (probe.resolved_category() != block.category).then_some(block.category);
    match activities.iter_mut().find(|activity| activity.id == id) {
        Some(activity) => {
            activity.name.clone_from(&block.name);
            if let Some(color) = &block.color {
                activity.color.clone_from(color);
            }
            activity.category = category;
        }
        None => activities.push(Activity {
            id: id.to_owned(),
            name: block.name.clone(),
            color: block
                .color
                .clone()
                .unwrap_or_else(|| default_color(block.category).to_owned()),
            category,
        }),
    }
}

const fn default_color(category: Category) -> &'static str {
    match category {
        Category::Work => "#3FE0C5",
        Category::Meal => "#FF6B3D",
        Category::Rest => "#7FB8FF",
        Category::Personal => "#C9A0FF",
    }
}

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for character in name.trim().chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            slug.push(character);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "activity".to_owned()
    } else {
        slug
    }
}
