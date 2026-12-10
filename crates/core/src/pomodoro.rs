use crate::block::{BlockTemplate, PomodoroPlan};
use crate::phase::{PhaseKind, PhaseRecord};
use crate::time::{Date, Instant, Minutes, Seconds};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PomodoroState {
    Idle,
    Focus,
    ShortBreak,
    LongBreak,
    Paused,
    Completed,
}

impl From<PhaseKind> for PomodoroState {
    fn from(kind: PhaseKind) -> Self {
        match kind {
            PhaseKind::Focus => Self::Focus,
            PhaseKind::ShortBreak => Self::ShortBreak,
            PhaseKind::LongBreak => Self::LongBreak,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroEvent {
    PhaseStarted {
        phase: PhaseKind,
        index: u32,
        at: Instant,
    },
    PushupPrompt {
        set_index: u32,
    },
    SessionCompleted {
        at: Instant,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Running {
        phase: PhaseKind,
        ends: Instant,
    },
    Paused {
        phase: PhaseKind,
        remaining: Seconds,
    },
    Completed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PomodoroSession {
    plan: PomodoroPlan,
    count: u32,
    pushups_on_break: bool,
    stage: Stage,
    index: u32,
}

impl PomodoroSession {
    #[must_use]
    pub const fn new(plan: PomodoroPlan, count: u32, pushups_on_break: bool) -> Self {
        Self {
            plan,
            count,
            pushups_on_break,
            stage: Stage::Idle,
            index: 0,
        }
    }

    #[must_use]
    pub fn from_template(block: &BlockTemplate) -> Option<Self> {
        let plan = block.pomodoro?;
        let count = block.resolved_pomodoro_count().filter(|count| *count > 0)?;
        Some(Self::new(plan, count, block.pushups_on_break))
    }

    #[must_use]
    pub fn restore(
        block: &BlockTemplate,
        history: &[PhaseRecord],
        day: Date,
        count: Option<u32>,
    ) -> Option<Self> {
        let mut session = Self::from_template(block)?;
        let last = history.last()?;
        if let Some(count) = count.filter(|count| *count > 0) {
            session.count = count;
        }
        session.index = last.index.min(session.count.saturating_sub(1));
        let start_of_day = Instant::start_of_day(day);
        let length = Seconds::from(session.length_of(last.kind));

        if let Some(end) = last.end {
            session.stage = Stage::Running {
                phase: last.kind,
                ends: start_of_day + end,
            };
            return Some(session);
        }
        let mut paused = Seconds::ZERO;
        for pause in &last.pauses {
            let Some(end) = pause.end else {
                let elapsed = (pause.start - last.start - paused).max(Seconds::ZERO);
                session.stage = Stage::Paused {
                    phase: last.kind,
                    remaining: (length - elapsed).max(Seconds::ZERO),
                };
                return Some(session);
            };
            paused += (end - pause.start).max(Seconds::ZERO);
        }
        session.stage = Stage::Running {
            phase: last.kind,
            ends: start_of_day + last.start + length + paused,
        };
        Some(session)
    }

    pub fn start(&mut self, now: Instant) -> Vec<PomodoroEvent> {
        let mut events = Vec::new();
        if self.stage != Stage::Idle {
            return events;
        }
        if self.count == 0 {
            self.stage = Stage::Completed;
            events.push(PomodoroEvent::SessionCompleted { at: now });
            return events;
        }
        self.index = 0;
        self.begin(PhaseKind::Focus, now, &mut events);
        self.advance(now, &mut events);
        events
    }

    pub fn pause(&mut self, now: Instant) -> Vec<PomodoroEvent> {
        let mut events = Vec::new();
        self.advance(now, &mut events);
        if let Stage::Running { phase, ends } = self.stage {
            self.stage = Stage::Paused {
                phase,
                remaining: (ends - now).max(Seconds::ZERO),
            };
        }
        events
    }

    pub fn resume(&mut self, now: Instant) -> Vec<PomodoroEvent> {
        let mut events = Vec::new();
        if let Stage::Paused { phase, remaining } = self.stage {
            self.stage = Stage::Running {
                phase,
                ends: now + remaining,
            };
            self.advance(now, &mut events);
        }
        events
    }

    pub fn skip(&mut self, now: Instant) -> Vec<PomodoroEvent> {
        let mut events = Vec::new();
        let phase = match self.stage {
            Stage::Running { phase, .. } | Stage::Paused { phase, .. } => phase,
            Stage::Idle | Stage::Completed => return events,
        };
        self.finish(phase, now, &mut events);
        self.advance(now, &mut events);
        events
    }

    pub fn tick(&mut self, now: Instant) -> Vec<PomodoroEvent> {
        let mut events = Vec::new();
        self.advance(now, &mut events);
        events
    }

    #[must_use]
    pub const fn state(&self) -> PomodoroState {
        match self.stage {
            Stage::Idle => PomodoroState::Idle,
            Stage::Paused { .. } => PomodoroState::Paused,
            Stage::Completed => PomodoroState::Completed,
            Stage::Running { phase, .. } => match phase {
                PhaseKind::Focus => PomodoroState::Focus,
                PhaseKind::ShortBreak => PomodoroState::ShortBreak,
                PhaseKind::LongBreak => PomodoroState::LongBreak,
            },
        }
    }

    #[must_use]
    pub fn active_phase(&self) -> PomodoroState {
        match self.stage {
            Stage::Paused { phase, .. } => phase.into(),
            _ => self.state(),
        }
    }

    #[must_use]
    pub const fn current_index(&self) -> u32 {
        self.index
    }

    #[must_use]
    pub const fn total_count(&self) -> u32 {
        self.count
    }

    #[must_use]
    pub const fn plan(&self) -> &PomodoroPlan {
        &self.plan
    }

    #[must_use]
    pub const fn pushups_on_break(&self) -> bool {
        self.pushups_on_break
    }

    #[must_use]
    pub fn completed_sessions(&self) -> u32 {
        match self.stage {
            Stage::Idle => 0,
            Stage::Completed => self.count,
            Stage::Running { phase, .. } | Stage::Paused { phase, .. } => match phase {
                PhaseKind::Focus => self.index,
                PhaseKind::ShortBreak | PhaseKind::LongBreak => self.index + 1,
            },
        }
    }

    #[must_use]
    pub fn remaining(&self, now: Instant) -> Seconds {
        match self.stage {
            Stage::Idle => Seconds::from(self.plan.focus),
            Stage::Running { ends, .. } => (ends - now).max(Seconds::ZERO),
            Stage::Paused { remaining, .. } => remaining,
            Stage::Completed => Seconds::ZERO,
        }
    }

    const fn length_of(&self, phase: PhaseKind) -> Minutes {
        match phase {
            PhaseKind::Focus => self.plan.focus,
            PhaseKind::ShortBreak => self.plan.short_break,
            PhaseKind::LongBreak => self.plan.long_break,
        }
    }

    fn begin(&mut self, phase: PhaseKind, at: Instant, events: &mut Vec<PomodoroEvent>) {
        self.stage = Stage::Running {
            phase,
            ends: at + self.length_of(phase),
        };
        events.push(PomodoroEvent::PhaseStarted {
            phase,
            index: self.index,
            at,
        });
    }

    fn advance(&mut self, now: Instant, events: &mut Vec<PomodoroEvent>) {
        while let Stage::Running { phase, ends } = self.stage {
            if now < ends {
                break;
            }
            self.finish(phase, ends, events);
        }
    }

    fn finish(&mut self, phase: PhaseKind, at: Instant, events: &mut Vec<PomodoroEvent>) {
        if phase != PhaseKind::Focus {
            self.index += 1;
            self.begin(PhaseKind::Focus, at, events);
            return;
        }
        let finished = self.index + 1;
        if finished >= self.count {
            self.stage = Stage::Completed;
            events.push(PomodoroEvent::SessionCompleted { at });
            return;
        }
        let next = if self.plan.is_long_break_after(finished) {
            PhaseKind::LongBreak
        } else {
            PhaseKind::ShortBreak
        };
        self.begin(next, at, events);
        if self.pushups_on_break {
            events.push(PomodoroEvent::PushupPrompt {
                set_index: self.index,
            });
        }
    }
}
