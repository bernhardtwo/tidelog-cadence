use crate::block::{BlockKind, DayTemplate, derive_pomodoro_count};
use crate::phase::close_open_phase;
use crate::planner::{BlockProgress, DayProgress, SkipInterval, nominal_end};
use crate::time::{Instant, TimePoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum RestoreRefusal {
    #[error("the block is not skipped")]
    NotSkipped,
    #[error("the window of the block is over")]
    WindowClosed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RestoreResult {
    pub displaced: Option<usize>,
    pub pomodoro_count: Option<u32>,
}

pub fn skip_block(progress: &mut BlockProgress, now: Instant) {
    let minute = now.minute_of_day();
    progress.close_open_pause(minute);
    close_open_phase(&mut progress.phases, now.second_of_day());
    progress.skipped = true;
    progress.skips.push(SkipInterval {
        at: minute,
        restored_at: None,
    });
}

fn end_run(progress: &mut BlockProgress, now: Instant) {
    progress.close_open_pause(now.minute_of_day());
    close_open_phase(&mut progress.phases, now.second_of_day());
    progress.actual_start = None;
    progress.pauses.clear();
}

#[must_use]
pub fn restore_refusal(
    day: &DayTemplate,
    progress: &DayProgress,
    index: usize,
    now: TimePoint,
) -> Option<RestoreRefusal> {
    let Some((block, block_progress)) = day.blocks.get(index).zip(progress.block(index)) else {
        return Some(RestoreRefusal::NotSkipped);
    };
    if !block_progress.skipped {
        return Some(if block_progress.confirmed == Some(false) {
            RestoreRefusal::WindowClosed
        } else {
            RestoreRefusal::NotSkipped
        });
    }
    let minute = now.minute_of_day;
    let anchored_window_over = block.kind == BlockKind::Anchored
        && minute >= nominal_end(block.start.unwrap_or(day.day_start), block, block_progress);
    (minute >= day.day_cutoff || anchored_window_over).then_some(RestoreRefusal::WindowClosed)
}

pub fn restore_block(
    day: &DayTemplate,
    progress: &mut DayProgress,
    index: usize,
    now: Instant,
) -> Result<RestoreResult, RestoreRefusal> {
    if let Some(refusal) = restore_refusal(day, progress, index, now.time_point()) {
        return Err(refusal);
    }
    let Some(block) = day.blocks.get(index) else {
        return Err(RestoreRefusal::NotSkipped);
    };
    let minute = now.minute_of_day();
    let restored = progress.block_mut(index);
    restored.skipped = false;
    if let Some(skip) = restored
        .skips
        .last_mut()
        .filter(|skip| skip.restored_at.is_none())
    {
        skip.restored_at = Some(minute);
    }

    let mut result = RestoreResult::default();
    if block.kind != BlockKind::Anchored {
        end_run(restored, now);
        restored.postponed = false;
        restored.pomodoro_count = None;
        return Ok(result);
    }

    let start = block.start.unwrap_or(day.day_start);
    if minute < start {
        return Ok(result);
    }
    for (other, other_progress) in &mut progress.blocks {
        let is_flexible = day
            .blocks
            .get(*other)
            .is_some_and(|other_block| other_block.kind == BlockKind::Flexible);
        let running = other_progress.actual_start.is_some()
            && other_progress.actual_end.is_none()
            && !other_progress.skipped;
        if *other != index && is_flexible && running {
            end_run(other_progress, now);
            result.displaced = Some(*other);
        }
    }

    let restored = progress.block_mut(index);
    restored.actual_start.get_or_insert(minute);
    restored.pomodoro_count = block
        .pomodoro
        .map(|plan| derive_pomodoro_count(&plan, nominal_end(start, block, restored) - minute))
        .filter(|count| *count > 0);
    result.pomodoro_count = restored.pomodoro_count;
    Ok(result)
}
