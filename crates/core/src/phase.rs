use serde::{Deserialize, Serialize};

use crate::document::is_default;
use crate::planner::BlockProgress;
use crate::pomodoro::PomodoroEvent;
use crate::time::{Date, Instant, Seconds};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PhaseKind {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhasePause {
    pub start: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Seconds>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseRecord {
    #[serde(rename = "phase")]
    pub kind: PhaseKind,
    pub index: u32,
    pub start: Seconds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Seconds>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub skipped: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pauses: Vec<PhasePause>,
}

impl PhaseRecord {
    #[must_use]
    pub const fn new(kind: PhaseKind, index: u32, start: Seconds, end: Option<Seconds>) -> Self {
        Self {
            kind,
            index,
            start,
            end,
            skipped: false,
            pauses: Vec::new(),
        }
    }

    fn open_pause(&mut self) -> Option<&mut PhasePause> {
        self.pauses.last_mut().filter(|pause| pause.end.is_none())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PromptAnswer {
    #[default]
    Pending,
    Logged,
    Skipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromptRecord {
    #[serde(rename = "set")]
    pub set_index: u32,
    pub shown: Seconds,
    #[serde(default)]
    pub answer: PromptAnswer,
}

fn open_phase(phases: &mut [PhaseRecord]) -> Option<&mut PhaseRecord> {
    phases.last_mut().filter(|phase| phase.end.is_none())
}

pub fn close_open_phase(phases: &mut [PhaseRecord], at: Seconds) -> bool {
    let Some(open) = open_phase(phases) else {
        return false;
    };
    if let Some(pause) = open.open_pause() {
        pause.end = Some(at.max(pause.start));
    }
    open.end = Some(at.max(open.start));
    true
}

pub fn skip_open_phase(phases: &mut [PhaseRecord], at: Seconds) -> bool {
    let closed = close_open_phase(phases, at);
    if closed && let Some(last) = phases.last_mut() {
        last.skipped = true;
    }
    closed
}

pub fn pause_open_phase(phases: &mut [PhaseRecord], at: Seconds) -> bool {
    let Some(open) = open_phase(phases) else {
        return false;
    };
    if open.open_pause().is_some() {
        return false;
    }
    open.pauses.push(PhasePause {
        start: at,
        end: None,
    });
    true
}

pub fn resume_open_phase(phases: &mut [PhaseRecord], at: Seconds) -> bool {
    let Some(pause) = open_phase(phases).and_then(PhaseRecord::open_pause) else {
        return false;
    };
    pause.end = Some(at.max(pause.start));
    true
}

pub fn record_events(
    progress: &mut BlockProgress,
    events: &[PomodoroEvent],
    day: Date,
    now: Instant,
) {
    let start_of_day = Instant::start_of_day(day);
    for event in events {
        match *event {
            PomodoroEvent::PhaseStarted { phase, index, at } => {
                let start = at - start_of_day;
                close_open_phase(&mut progress.phases, start);
                progress
                    .phases
                    .push(PhaseRecord::new(phase, index, start, None));
            }
            PomodoroEvent::PushupPrompt { set_index } => progress.prompts.push(PromptRecord {
                set_index,
                shown: now - start_of_day,
                answer: PromptAnswer::Pending,
            }),
            PomodoroEvent::SessionCompleted { at } => {
                close_open_phase(&mut progress.phases, at - start_of_day);
            }
        }
    }
}
