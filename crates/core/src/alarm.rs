use std::collections::{BTreeMap, BTreeSet};

use crate::block::{BlockKind, DayTemplate};
use crate::phase::PhaseKind;
use crate::planner::{BlockState, DayPlan, DayProgress};
use crate::pomodoro::PomodoroEvent;
use crate::time::{Instant, Minutes, Seconds};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlarmKind {
    BlockStart,
    BlockEndingSoon,
    SoftReminder,
    PomodoroFocusEnd,
    BreakEnd,
    DayNoLongerFits,
    UnconfirmedPending,
}

impl AlarmKind {
    const fn is_timeline(self) -> bool {
        !matches!(self, Self::DayNoLongerFits | Self::UnconfirmedPending)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alarm {
    pub kind: AlarmKind,
    pub block_index: Option<usize>,
    pub at: Instant,
}

impl Alarm {
    const fn for_block(kind: AlarmKind, block: usize, at: Instant) -> Self {
        Self {
            kind,
            block_index: Some(block),
            at,
        }
    }

    const fn for_day(kind: AlarmKind, at: Instant) -> Self {
        Self {
            kind,
            block_index: None,
            at,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlarmPolicy {
    pub ending_soon_lead: Minutes,
    pub snooze_length: Minutes,
    pub max_snoozes: u32,
    pub collapse_after: Seconds,
}

impl Default for AlarmPolicy {
    fn default() -> Self {
        Self {
            ending_soon_lead: Minutes::new(5),
            snooze_length: Minutes::new(5),
            max_snoozes: 2,
            collapse_after: Seconds::new(120),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AlarmScheduler {
    policy: AlarmPolicy,
    last: Option<Instant>,
    fired: BTreeSet<(AlarmKind, usize)>,
    snoozes: BTreeMap<usize, u32>,
    snooze_until: BTreeMap<usize, Instant>,
    kinds: Vec<BlockKind>,
    raised_no_fit: bool,
}

impl AlarmScheduler {
    #[must_use]
    pub fn new(policy: AlarmPolicy) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }

    pub fn evaluate(
        &mut self,
        day: &DayTemplate,
        plan: &DayPlan,
        progress: &DayProgress,
        pomodoro_events: &[PomodoroEvent],
        now: Instant,
    ) -> Vec<Alarm> {
        let last = self.last.unwrap_or(now);
        let collapse = now - last > self.policy.collapse_after;
        let start_of_day = Instant::start_of_day(now.date());
        let instant_of = |minute: Minutes| start_of_day + minute;
        let due = |at: Instant| at > last && at <= now;

        self.kinds = day.blocks.iter().map(|block| block.kind).collect();

        let mut timeline = Vec::new();
        for planned in &plan.blocks {
            let index = planned.template_index;
            let Some(block) = day.blocks.get(index) else {
                continue;
            };
            let started = progress
                .block(index)
                .is_some_and(|block_progress| block_progress.actual_start.is_some());
            let start = instant_of(planned.start);

            if block.kind == BlockKind::Soft {
                if planned.state == BlockState::Upcoming
                    && !started
                    && !self.fired.contains(&(AlarmKind::SoftReminder, index))
                    && due(start)
                {
                    timeline.push(Alarm::for_block(AlarmKind::SoftReminder, index, start));
                }
                continue;
            }

            let pending = matches!(planned.state, BlockState::Upcoming | BlockState::Active);
            if started {
                self.snooze_until.remove(&index);
            } else if pending {
                if !self.fired.contains(&(AlarmKind::BlockStart, index)) && due(start) {
                    timeline.push(Alarm::for_block(AlarmKind::BlockStart, index, start));
                }
                if let Some(&snoozed) = self.snooze_until.get(&index)
                    && due(snoozed)
                {
                    timeline.push(Alarm::for_block(AlarmKind::BlockStart, index, snoozed));
                    self.snooze_until.remove(&index);
                }
            }

            if planned.state == BlockState::Active
                && !self.fired.contains(&(AlarmKind::BlockEndingSoon, index))
            {
                let at = instant_of(planned.end) - self.policy.ending_soon_lead;
                if at > start && due(at) {
                    timeline.push(Alarm::for_block(AlarmKind::BlockEndingSoon, index, at));
                }
            }
        }

        timeline.extend(pomodoro_events.iter().filter_map(|event| {
            let kind = match *event {
                PomodoroEvent::PhaseStarted {
                    phase: PhaseKind::ShortBreak | PhaseKind::LongBreak,
                    ..
                }
                | PomodoroEvent::SessionCompleted { .. } => AlarmKind::PomodoroFocusEnd,
                PomodoroEvent::PhaseStarted {
                    phase: PhaseKind::Focus,
                    index,
                    ..
                } if index > 0 => AlarmKind::BreakEnd,
                PomodoroEvent::PhaseStarted { .. } | PomodoroEvent::PushupPrompt { .. } => {
                    return None;
                }
            };
            Some(Alarm::for_day(kind, now))
        }));

        for alarm in &timeline {
            if let Some(index) = alarm.block_index
                && alarm.kind.is_timeline()
            {
                self.fired.insert((alarm.kind, index));
            }
        }
        if collapse {
            let kept = timeline
                .iter()
                .copied()
                .reduce(|kept, alarm| if alarm.at >= kept.at { alarm } else { kept });
            timeline = kept.into_iter().collect();
        }

        if plan.does_not_fit() && !self.raised_no_fit && !progress.day_no_longer_fits_raised {
            timeline.push(Alarm::for_day(AlarmKind::DayNoLongerFits, now));
            self.raised_no_fit = true;
        }
        for index in plan.unconfirmed_blocks() {
            if !progress.unconfirmed_raised.contains(&index)
                && self.fired.insert((AlarmKind::UnconfirmedPending, index))
            {
                timeline.push(Alarm::for_block(AlarmKind::UnconfirmedPending, index, now));
            }
        }

        self.last = Some(now);
        timeline
    }

    pub fn snooze(&mut self, block_index: usize, now: Instant) -> bool {
        if !self.can_snooze(block_index) {
            return false;
        }
        *self.snoozes.entry(block_index).or_default() += 1;
        self.snooze_until
            .insert(block_index, now + self.policy.snooze_length);
        true
    }

    #[must_use]
    pub fn can_snooze(&self, block_index: usize) -> bool {
        self.kinds
            .get(block_index)
            .is_some_and(|kind| *kind != BlockKind::Soft)
            && self.snoozes_used(block_index) < self.policy.max_snoozes
    }

    #[must_use]
    pub fn snoozes_used(&self, block_index: usize) -> u32 {
        self.snoozes.get(&block_index).copied().unwrap_or(0)
    }

    pub fn dismiss(&mut self, block_index: usize) {
        self.snooze_until.remove(&block_index);
    }

    pub fn rearm(&mut self, block_index: usize) {
        self.fired.retain(|(_, index)| *index != block_index);
        self.snoozes.remove(&block_index);
        self.snooze_until.remove(&block_index);
    }

    #[must_use]
    pub const fn policy(&self) -> AlarmPolicy {
        self.policy
    }

    pub fn set_policy(&mut self, policy: AlarmPolicy) {
        self.policy = policy;
    }

    #[must_use]
    pub const fn last_evaluation(&self) -> Option<Instant> {
        self.last
    }

    pub fn reset(&mut self) {
        self.last = None;
        self.fired.clear();
        self.snoozes.clear();
        self.snooze_until.clear();
        self.raised_no_fit = false;
    }
}

pub fn record_raised(progress: &mut DayProgress, raised: &[Alarm]) -> bool {
    let mut changed = false;
    for alarm in raised {
        match (alarm.kind, alarm.block_index) {
            (AlarmKind::DayNoLongerFits, _) if !progress.day_no_longer_fits_raised => {
                progress.day_no_longer_fits_raised = true;
                changed = true;
            }
            (AlarmKind::UnconfirmedPending, Some(index)) => {
                changed |= progress.unconfirmed_raised.insert(index);
            }
            _ => {}
        }
    }
    changed
}
