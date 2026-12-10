use cadence_core::block::{BlockKind, BlockMode};
use cadence_core::phase::PhaseKind;
use cadence_core::planner::BlockState;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BlockStateName {
    Done,
    Active,
    Upcoming,
    Skipped,
    DoesNotFit,
    Unconfirmed,
}

impl From<BlockState> for BlockStateName {
    fn from(state: BlockState) -> Self {
        match state {
            BlockState::Done => Self::Done,
            BlockState::Active => Self::Active,
            BlockState::Upcoming => Self::Upcoming,
            BlockState::Skipped => Self::Skipped,
            BlockState::DoesNotFit => Self::DoesNotFit,
            BlockState::Unconfirmed => Self::Unconfirmed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PromptKind {
    BlockStart,
    Break,
    BlockDone,
    Unconfirmed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub date: String,
    pub weekday: String,
    pub now: u32,
    pub free_day: bool,
    pub template_error: Option<String>,
    pub storage_error: Option<String>,
    pub blocks: Vec<BlockView>,
    pub current: Option<CurrentView>,
    pub actions: ActionsView,
    pub summary: SummaryView,
    pub does_not_fit: bool,
    pub prompt: Option<PromptView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the UI contract reads each flag by name"
)]
pub struct BlockView {
    pub index: usize,
    pub name: String,
    pub activity_id: String,
    pub kind: BlockKind,
    pub mode: BlockMode,
    pub start: u32,
    pub end: u32,
    pub duration_minutes: u32,
    pub state: BlockStateName,
    pub current: bool,
    pub overruns_cutoff: bool,
    pub pomodoro_count: u32,
    pub can_restore: bool,
    pub skipped_at: Option<u32>,
    pub worked_minutes: u32,
    pub pushups: bool,
    pub work: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentView {
    pub index: usize,
    pub name: String,
    pub start: u32,
    pub end: u32,
    pub running: bool,
    pub paused: bool,
    pub remaining_seconds: u32,
    pub pomodoro: Option<PomodoroView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PomodoroView {
    pub index: u32,
    pub total: u32,
    pub phase: PhaseKind,
    pub phase_seconds: u32,
    pub remaining_seconds: u32,
    pub done: u32,
    pub on_break: bool,
    pub next_break_at: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the UI reads one flag per action"
)]
pub struct ActionsView {
    pub can_start: bool,
    pub can_pause: bool,
    pub can_resume: bool,
    pub can_skip: bool,
    pub can_postpone: bool,
    pub can_finish: bool,
    pub can_extend: bool,
    pub can_skip_phase: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryView {
    pub done_minutes: u32,
    pub target_minutes: u32,
    pub pushups_today: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptView {
    pub kind: PromptKind,
    pub index: usize,
    pub name: String,
    pub start: u32,
    pub end: u32,
    pub phase: Option<PhaseKind>,
    pub pushups: bool,
    pub default_reps: u32,
    pub snoozable: bool,
}
