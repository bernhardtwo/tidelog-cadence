use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::block::{BlockKind, BlockTemplate, DayTemplate, WeekTemplate};
use crate::document::is_default;
use crate::phase::{PhaseRecord, PromptRecord};
use crate::time::{Minutes, TimePoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockState {
    Done,
    Active,
    Upcoming,
    Skipped,
    DoesNotFit,
    Unconfirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PauseInterval {
    pub start: Minutes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Minutes>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkipInterval {
    pub at: Minutes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_at: Option<Minutes>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockProgress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_start: Option<Minutes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual_end: Option<Minutes>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pauses: Vec<PauseInterval>,
    #[serde(skip_serializing_if = "is_default")]
    pub skipped: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub postponed: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub extended: Minutes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub phases: Vec<PhaseRecord>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub prompts: Vec<PromptRecord>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skips: Vec<SkipInterval>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pomodoro_count: Option<u32>,
}

static NO_PROGRESS: BlockProgress = BlockProgress {
    actual_start: None,
    actual_end: None,
    pauses: Vec::new(),
    skipped: false,
    postponed: false,
    extended: Minutes::ZERO,
    confirmed: None,
    phases: Vec::new(),
    prompts: Vec::new(),
    skips: Vec::new(),
    pomodoro_count: None,
};

impl BlockProgress {
    fn leaves_chain(&self) -> bool {
        self.skipped || self.confirmed == Some(false)
    }

    fn paused_until(&self, now: Minutes) -> Minutes {
        self.pauses
            .iter()
            .map(|pause| {
                (pause.end.unwrap_or(now.max(pause.start)) - pause.start).max(Minutes::ZERO)
            })
            .sum()
    }

    pub(crate) fn close_open_pause(&mut self, at: Minutes) {
        if let Some(pause) = self.pauses.last_mut().filter(|pause| pause.end.is_none()) {
            pause.end = Some(at.max(pause.start));
        }
    }
}

#[must_use]
pub fn skipped_within(progress: &BlockProgress, start: Minutes, end: Minutes) -> Minutes {
    progress
        .skips
        .iter()
        .filter_map(|skip| {
            let restored = skip.restored_at?;
            Some((end.min(restored) - start.max(skip.at)).max(Minutes::ZERO))
        })
        .sum()
}

#[must_use]
pub fn nominal_end(start: Minutes, block: &BlockTemplate, progress: &BlockProgress) -> Minutes {
    let paused: Minutes = progress
        .pauses
        .iter()
        .filter_map(|pause| Some((pause.end? - pause.start).max(Minutes::ZERO)))
        .sum();
    start + block.resolved_duration().unwrap_or_default() + progress.extended + paused
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PushupSet {
    #[serde(rename = "block")]
    pub block_index: usize,
    pub at: Minutes,
    pub reps: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayProgress {
    pub actual_day_start: Option<Minutes>,
    pub blocks: BTreeMap<usize, BlockProgress>,
    pub pushups: Vec<PushupSet>,
    pub day_no_longer_fits_raised: bool,
    pub unconfirmed_raised: BTreeSet<usize>,
}

impl DayProgress {
    #[must_use]
    pub fn block(&self, index: usize) -> Option<&BlockProgress> {
        self.blocks.get(&index)
    }

    pub fn block_mut(&mut self, index: usize) -> &mut BlockProgress {
        self.blocks.entry(index).or_default()
    }

    fn block_or_none(&self, index: usize) -> &BlockProgress {
        self.block(index).unwrap_or(&NO_PROGRESS)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlannedBlock {
    pub template_index: usize,
    pub start: Minutes,
    pub end: Minutes,
    pub state: BlockState,
    pub overruns_cutoff: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DayPlan {
    pub blocks: Vec<PlannedBlock>,
}

impl DayPlan {
    #[must_use]
    pub fn block(&self, index: usize) -> Option<&PlannedBlock> {
        self.blocks.get(index)
    }

    #[must_use]
    pub fn does_not_fit(&self) -> bool {
        self.blocks
            .iter()
            .any(|block| block.state == BlockState::DoesNotFit)
    }

    #[must_use]
    pub fn unconfirmed_blocks(&self) -> Vec<usize> {
        self.indices_where(|block| block.state == BlockState::Unconfirmed)
    }

    #[must_use]
    pub fn overruns_cutoff(&self) -> Vec<usize> {
        self.indices_where(|block| block.overruns_cutoff)
    }

    #[must_use]
    pub fn completed_minutes(&self, progress: &DayProgress) -> Minutes {
        self.blocks
            .iter()
            .filter(|block| block.state == BlockState::Done)
            .map(|block| {
                (block.end - block.start).max(Minutes::ZERO)
                    - skipped_within(
                        progress.block_or_none(block.template_index),
                        block.start,
                        block.end,
                    )
            })
            .sum()
    }

    fn indices_where(&self, keep: impl Fn(&PlannedBlock) -> bool) -> Vec<usize> {
        self.blocks
            .iter()
            .filter(|block| keep(block))
            .map(|block| block.template_index)
            .collect()
    }
}

#[derive(Debug, Clone, Copy)]
struct Interval {
    start: Minutes,
    end: Minutes,
}

impl Interval {
    const fn at(point: Minutes) -> Self {
        Self {
            start: point,
            end: point,
        }
    }

    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && self.end > other.start
    }
}

fn end_of(
    start: Minutes,
    block: &BlockTemplate,
    progress: &BlockProgress,
    now: Minutes,
) -> Minutes {
    if let Some(end) = progress.actual_end {
        return end;
    }
    let end = start
        + block.resolved_duration().unwrap_or_default()
        + progress.extended
        + progress.paused_until(now);
    if progress.actual_start.is_some() {
        end.max(now)
    } else {
        end
    }
}

fn state_of(
    block: &BlockTemplate,
    progress: &BlockProgress,
    placed: Interval,
    now: Minutes,
    cutoff: Minutes,
) -> BlockState {
    if progress.leaves_chain() {
        return BlockState::Skipped;
    }
    if progress.actual_end.is_some() {
        return BlockState::Done;
    }
    if progress.actual_start.is_some() {
        return BlockState::Active;
    }
    if progress.confirmed == Some(true) {
        return BlockState::Done;
    }
    if block.kind == BlockKind::Anchored {
        if placed.end <= now {
            return BlockState::Unconfirmed;
        }
        if placed.start <= now {
            return BlockState::Active;
        }
    }
    if placed.end > cutoff {
        BlockState::DoesNotFit
    } else {
        BlockState::Upcoming
    }
}

fn place_after_anchored(
    mut start: Minutes,
    block: &BlockTemplate,
    progress: &BlockProgress,
    now: Minutes,
    anchored: &[Interval],
) -> Interval {
    let mut placed = Interval {
        start,
        end: end_of(start, block, progress, now),
    };
    while let Some(fixed) = anchored.iter().find(|fixed| placed.overlaps(**fixed)) {
        start = fixed.end;
        placed = Interval {
            start,
            end: end_of(start, block, progress, now),
        };
    }
    placed
}

#[must_use]
pub fn plan(day: &DayTemplate, progress: &DayProgress, now: TimePoint) -> DayPlan {
    let now = now.minute_of_day;
    let count = day.blocks.len();
    let progress_of = |index: usize| progress.block_or_none(index);
    let mut placed = vec![Interval::at(day.day_start); count];

    let mut anchored = Vec::new();
    for (index, block) in day.blocks.iter().enumerate() {
        let block_progress = progress_of(index);
        if block.kind != BlockKind::Anchored || block_progress.leaves_chain() {
            continue;
        }
        let start = block.start.unwrap_or(day.day_start);
        placed[index] = Interval {
            start,
            end: end_of(start, block, block_progress, now),
        };
        anchored.push(placed[index]);
    }
    anchored.sort_by_key(|interval| interval.start);

    let in_chain = |index: &usize| {
        day.blocks[*index].kind != BlockKind::Soft && !progress_of(*index).leaves_chain()
    };
    let postponed = |index: &usize| {
        day.blocks[*index].kind == BlockKind::Flexible && progress_of(*index).postponed
    };
    let (moved, mut chain): (Vec<usize>, Vec<usize>) =
        (0..count).filter(in_chain).partition(postponed);
    chain.extend(moved);

    let mut cursor = day
        .day_start
        .max(progress.actual_day_start.unwrap_or(day.day_start));
    for index in chain {
        let block = &day.blocks[index];
        let block_progress = progress_of(index);
        if block.kind == BlockKind::Anchored {
            cursor = cursor.max(placed[index].end);
            continue;
        }
        placed[index] = match (block_progress.actual_start, block_progress.actual_end) {
            (Some(start), _) => Interval {
                start,
                end: end_of(start, block, block_progress, now),
            },
            (None, Some(end)) => Interval { start: cursor, end },
            (None, None) => {
                place_after_anchored(cursor.max(now), block, block_progress, now, &anchored)
            }
        };
        cursor = cursor.max(placed[index].end);
    }

    for (index, block) in day.blocks.iter().enumerate() {
        let block_progress = progress_of(index);
        if block_progress.leaves_chain() {
            placed[index] = Interval::at(block.start.unwrap_or(cursor));
        } else if block.kind == BlockKind::Soft {
            let earliest = block.start.unwrap_or(day.day_start);
            let start = block_progress
                .actual_start
                .unwrap_or_else(|| earliest.max(cursor).max(now));
            placed[index] = Interval {
                start,
                end: end_of(start, block, block_progress, now),
            };
        }
    }

    let blocks = day
        .blocks
        .iter()
        .enumerate()
        .map(|(index, block)| {
            let interval = placed[index];
            let state = state_of(block, progress_of(index), interval, now, day.day_cutoff);
            PlannedBlock {
                template_index: index,
                start: interval.start,
                end: interval.end,
                state,
                overruns_cutoff: state == BlockState::Active && interval.end > day.day_cutoff,
            }
        })
        .collect();
    DayPlan { blocks }
}

#[must_use]
pub fn plan_date(week: &WeekTemplate, progress: &DayProgress, now: TimePoint) -> DayPlan {
    week.day(now.date.weekday())
        .map_or_else(DayPlan::default, |day| plan(day, progress, now))
}
