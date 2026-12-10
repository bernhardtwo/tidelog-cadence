use cadence_core::alarm::AlarmKind;
use cadence_core::phase::PhaseKind;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlarmName {
    BlockStart,
    BlockEndingSoon,
    SoftReminder,
    PomodoroFocusEnd,
    BreakEnd,
    DayNoLongerFits,
    UnconfirmedPending,
}

impl From<AlarmKind> for AlarmName {
    fn from(kind: AlarmKind) -> Self {
        match kind {
            AlarmKind::BlockStart => Self::BlockStart,
            AlarmKind::BlockEndingSoon => Self::BlockEndingSoon,
            AlarmKind::SoftReminder => Self::SoftReminder,
            AlarmKind::PomodoroFocusEnd => Self::PomodoroFocusEnd,
            AlarmKind::BreakEnd => Self::BreakEnd,
            AlarmKind::DayNoLongerFits => Self::DayNoLongerFits,
            AlarmKind::UnconfirmedPending => Self::UnconfirmedPending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DayEvent {
    BlockStarted {
        index: usize,
        name: String,
        at: i64,
    },
    BlockEnded {
        index: usize,
        name: String,
        at: i64,
        worked_minutes: u32,
    },
    BlockPaused {
        index: usize,
        name: String,
        at: i64,
    },
    BlockResumed {
        index: usize,
        name: String,
        at: i64,
    },
    BlockRestored {
        index: usize,
        name: String,
    },
    PhaseStarted {
        index: usize,
        phase: PhaseKind,
        at: i64,
    },
    PomodoroFinished {
        index: usize,
        at: i64,
    },
    Alarm {
        alarm: AlarmName,
        index: Option<usize>,
        title: String,
        message: String,
    },
    PushupPrompt {
        index: usize,
        set: u32,
    },
    PushupsLogged {
        index: usize,
        reps: u32,
    },
}
