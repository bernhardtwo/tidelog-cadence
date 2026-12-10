use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::activity::ActivityId;
use crate::document::{is_default, is_true};
use crate::time::{Minutes, Weekday, clock_time, time_of_day};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    Anchored,
    #[default]
    Flexible,
    Soft,
}

impl BlockKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Anchored => "anchored",
            Self::Flexible => "flexible",
            Self::Soft => "soft",
        }
    }
}

impl fmt::Display for BlockKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockMode {
    #[default]
    Plain,
    Study,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PomodoroPlan {
    pub focus: Minutes,
    pub short_break: Minutes,
    pub long_break: Minutes,
    pub long_break_every: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

impl Default for PomodoroPlan {
    fn default() -> Self {
        Self {
            focus: Minutes::new(25),
            short_break: Minutes::new(5),
            long_break: Minutes::new(15),
            long_break_every: 4,
            count: None,
        }
    }
}

impl PomodoroPlan {
    #[must_use]
    pub const fn is_long_break_after(&self, session: u32) -> bool {
        self.long_break_every > 0 && session.is_multiple_of(self.long_break_every)
    }

    #[must_use]
    pub const fn break_after(&self, session: u32) -> Minutes {
        if self.is_long_break_after(session) {
            self.long_break
        } else {
            self.short_break
        }
    }
}

#[must_use]
pub fn pomodoro_duration(plan: &PomodoroPlan, count: u32) -> Minutes {
    (1..=count)
        .map(|session| {
            if session < count {
                plan.focus + plan.break_after(session)
            } else {
                plan.focus
            }
        })
        .sum()
}

#[must_use]
pub fn derive_pomodoro_count(plan: &PomodoroPlan, duration: Minutes) -> u32 {
    if plan.focus <= Minutes::ZERO || duration <= Minutes::ZERO {
        return 0;
    }
    let mut count = 0;
    while pomodoro_duration(plan, count + 1) <= duration {
        count += 1;
    }
    count
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockTemplate {
    #[serde(rename = "activity")]
    pub activity_id: ActivityId,
    pub kind: BlockKind,
    #[serde(
        default,
        with = "clock_time::optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub start: Option<Minutes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<Minutes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pomodoro: Option<PomodoroPlan>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub pushups_on_break: bool,
    #[serde(default = "full_screen_by_default", skip_serializing_if = "is_true")]
    pub fullscreen_alarm: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub mode: BlockMode,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Map<String, Value>,
}

const fn full_screen_by_default() -> bool {
    true
}

impl Default for BlockTemplate {
    fn default() -> Self {
        Self {
            activity_id: ActivityId::new(),
            kind: BlockKind::Flexible,
            start: None,
            duration: None,
            pomodoro: None,
            pushups_on_break: false,
            fullscreen_alarm: true,
            mode: BlockMode::Plain,
            extensions: Map::new(),
        }
    }
}

impl BlockTemplate {
    #[must_use]
    pub fn resolved_duration(&self) -> Option<Minutes> {
        self.duration.or_else(|| {
            let plan = self.pomodoro.as_ref()?;
            Some(pomodoro_duration(plan, plan.count?))
        })
    }

    #[must_use]
    pub fn resolved_pomodoro_count(&self) -> Option<u32> {
        let plan = self.pomodoro.as_ref()?;
        plan.count
            .or_else(|| Some(derive_pomodoro_count(plan, self.duration?)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DayTemplate {
    #[serde(with = "clock_time")]
    pub day_start: Minutes,
    #[serde(default = "default_cutoff", with = "clock_time")]
    pub day_cutoff: Minutes,
    pub blocks: Vec<BlockTemplate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routine: Option<RoutineTag>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoutineTag {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Map<String, Value>,
}

const fn default_cutoff() -> Minutes {
    time_of_day(23, 0)
}

impl Default for DayTemplate {
    fn default() -> Self {
        Self {
            day_start: time_of_day(8, 0),
            day_cutoff: default_cutoff(),
            blocks: Vec::new(),
            routine: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeekTemplate {
    pub days: [Option<DayTemplate>; 7],
}

impl WeekTemplate {
    #[must_use]
    pub fn index_of(weekday: Weekday) -> usize {
        usize::from(weekday.to_monday_zero_offset().unsigned_abs())
    }

    #[must_use]
    pub fn day(&self, weekday: Weekday) -> Option<&DayTemplate> {
        self.days[Self::index_of(weekday)].as_ref()
    }

    pub fn day_mut(&mut self, weekday: Weekday) -> &mut Option<DayTemplate> {
        &mut self.days[Self::index_of(weekday)]
    }

    #[must_use]
    pub fn is_free_day(&self, weekday: Weekday) -> bool {
        self.day(weekday).is_none()
    }
}
