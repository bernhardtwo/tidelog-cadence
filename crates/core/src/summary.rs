use std::collections::BTreeMap;

use crate::activity::{Activity, ActivityId};
use crate::block::DayTemplate;
use crate::planner::{
    BlockProgress, BlockState, DayPlan, DayProgress, PlannedBlock, skipped_within,
};
use crate::time::Minutes;

const SUMMARY_ACTIVITY_NAME: &str = "work";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActivitySummary {
    pub done: Minutes,
    pub target: Minutes,
}

#[must_use]
pub fn summary_activity(day: &DayTemplate, activities: &[Activity]) -> Option<ActivityId> {
    let mut totals: BTreeMap<&str, Minutes> = BTreeMap::new();
    for block in &day.blocks {
        *totals.entry(block.activity_id.as_str()).or_default() +=
            block.resolved_duration().unwrap_or_default();
    }
    let is_work = |id: &str| {
        let name = activities
            .iter()
            .find(|activity| activity.id == id)
            .map_or(id, |activity| activity.name.as_str());
        name.eq_ignore_ascii_case(SUMMARY_ACTIVITY_NAME)
            || id.eq_ignore_ascii_case(SUMMARY_ACTIVITY_NAME)
    };
    let chosen = totals.keys().copied().find(|id| is_work(id)).or_else(|| {
        totals
            .iter()
            .fold(
                None,
                |best: Option<(&str, Minutes)>, (id, total)| match best {
                    Some((_, longest)) if longest >= *total => best,
                    _ => Some((id, *total)),
                },
            )
            .map(|(id, _)| id)
    });
    chosen.map(ActivityId::from)
}

#[must_use]
pub fn worked_minutes(
    planned: &PlannedBlock,
    progress: Option<&BlockProgress>,
    now: Minutes,
) -> Minutes {
    let skips_between =
        |from, to| progress.map_or(Minutes::ZERO, |found| skipped_within(found, from, to));
    match planned.state {
        BlockState::Done => {
            let paused = progress.map_or(Minutes::ZERO, |found| {
                found
                    .pauses
                    .iter()
                    .filter_map(|pause| {
                        let end = pause.end?.min(planned.end);
                        Some((end - pause.start.max(planned.start)).max(Minutes::ZERO))
                    })
                    .sum()
            });
            (planned.end - planned.start - paused - skips_between(planned.start, planned.end))
                .max(Minutes::ZERO)
        }
        BlockState::Active => {
            let until = now.clamp(planned.start, planned.end.max(planned.start));
            let paused = progress.map_or(Minutes::ZERO, |found| {
                found
                    .pauses
                    .iter()
                    .map(|pause| (pause.end.unwrap_or(now) - pause.start).max(Minutes::ZERO))
                    .sum()
            });
            (until - planned.start - paused - skips_between(planned.start, until))
                .max(Minutes::ZERO)
        }
        BlockState::Upcoming
        | BlockState::Skipped
        | BlockState::DoesNotFit
        | BlockState::Unconfirmed => Minutes::ZERO,
    }
}

#[must_use]
pub fn summarize_activity(
    day: &DayTemplate,
    plan: &DayPlan,
    progress: &DayProgress,
    activity: &str,
    now: Minutes,
) -> ActivitySummary {
    day.blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.activity_id == activity)
        .fold(ActivitySummary::default(), |mut summary, (index, block)| {
            summary.target += block.resolved_duration().unwrap_or_default();
            if let Some(planned) = plan.block(index) {
                summary.done += worked_minutes(planned, progress.block(index), now);
            }
            summary
        })
}
