use cadence_core::activity::Activity;
use cadence_core::alarm::{Alarm, AlarmKind, AlarmPolicy, AlarmScheduler, record_raised};
use cadence_core::block::{BlockKind, BlockTemplate, DayTemplate};
use cadence_core::clock::Clock;
use cadence_core::phase::{
    PhaseKind, PromptAnswer, close_open_phase, pause_open_phase, record_events, resume_open_phase,
    skip_open_phase,
};
use cadence_core::planner::{
    BlockProgress, BlockState, DayPlan, DayProgress, PauseInterval, PushupSet, plan,
};
use cadence_core::pomodoro::{PomodoroEvent, PomodoroSession, PomodoroState};
use cadence_core::restore::{restore_block, restore_refusal, skip_block};
use cadence_core::summary::{summarize_activity, summary_activity, worked_minutes};
use cadence_core::template_json::TemplateDocument;
use cadence_core::time::{Date, Instant, MINUTES_PER_DAY, Minutes, Seconds, Weekday};

use crate::event::{AlarmName, DayEvent};
use crate::store::ProgressStore;
use crate::view::{
    ActionsView, BlockView, CurrentView, DayView, PomodoroView, PromptKind, PromptView, SummaryView,
};

const EPOCH: Date = Date::constant(1970, 1, 1);
const DEFAULT_REPS: u32 = 10;

#[derive(Debug, Clone)]
struct Session {
    block: usize,
    machine: PomodoroSession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Prompt {
    kind: PromptKind,
    index: usize,
    phase: Option<PhaseKind>,
}

pub struct DayController {
    clock: Box<dyn Clock + Send>,
    store: Box<dyn ProgressStore>,
    document: Option<TemplateDocument>,
    template_error: Option<String>,
    storage_error: Option<String>,
    date: Option<Date>,
    day: Option<DayTemplate>,
    progress: DayProgress,
    plan: DayPlan,
    scheduler: AlarmScheduler,
    session: Option<Session>,
    current: Option<usize>,
    now: Instant,
    warn_day_no_longer_fits: bool,
    default_reps: u32,
    prompt: Option<Prompt>,
}

fn unix(at: Instant) -> i64 {
    (at - Instant::start_of_day(EPOCH)).get()
}

fn minutes_u32(value: Minutes) -> u32 {
    u32::try_from(value.get()).unwrap_or(0)
}

fn seconds_u32(value: Seconds) -> u32 {
    u32::try_from(value.get().max(0)).unwrap_or(u32::MAX)
}

fn with_pushups(block: &BlockTemplate) -> BlockTemplate {
    BlockTemplate {
        pushups_on_break: true,
        ..block.clone()
    }
}

fn close_open_pause(progress: &mut BlockProgress, at: Minutes) {
    if let Some(pause) = progress
        .pauses
        .last_mut()
        .filter(|pause| pause.end.is_none())
    {
        pause.end = Some(at.max(pause.start));
    }
}

fn answer_pending_prompt(progress: Option<&mut BlockProgress>, answer: PromptAnswer) -> bool {
    let Some(record) = progress.and_then(|found| {
        found
            .prompts
            .iter_mut()
            .rev()
            .find(|record| record.answer == PromptAnswer::Pending)
    }) else {
        return false;
    };
    record.answer = answer;
    true
}

const fn weekday_key(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Monday => "mon",
        Weekday::Tuesday => "tue",
        Weekday::Wednesday => "wed",
        Weekday::Thursday => "thu",
        Weekday::Friday => "fri",
        Weekday::Saturday => "sat",
        Weekday::Sunday => "sun",
    }
}

const fn phase_of(state: PomodoroState) -> Option<PhaseKind> {
    match state {
        PomodoroState::Focus => Some(PhaseKind::Focus),
        PomodoroState::ShortBreak => Some(PhaseKind::ShortBreak),
        PomodoroState::LongBreak => Some(PhaseKind::LongBreak),
        PomodoroState::Idle | PomodoroState::Paused | PomodoroState::Completed => None,
    }
}

impl DayController {
    #[must_use]
    pub fn new(
        clock: Box<dyn Clock + Send>,
        store: Box<dyn ProgressStore>,
        document: Option<TemplateDocument>,
        template_error: Option<String>,
    ) -> Self {
        let now = clock.now();
        let mut controller = Self {
            clock,
            store,
            document,
            template_error,
            storage_error: None,
            date: None,
            day: None,
            progress: DayProgress::default(),
            plan: DayPlan::default(),
            scheduler: AlarmScheduler::new(AlarmPolicy::default()),
            session: None,
            current: None,
            now,
            warn_day_no_longer_fits: true,
            default_reps: DEFAULT_REPS,
            prompt: None,
        };
        controller.evaluate(false);
        controller
    }

    pub fn tick(&mut self) -> Vec<DayEvent> {
        self.evaluate(true)
    }

    pub fn set_document(
        &mut self,
        document: Option<TemplateDocument>,
        template_error: Option<String>,
    ) -> Vec<DayEvent> {
        self.document = document;
        self.template_error = template_error;
        self.day = self.template_for(self.date);
        if let Some(session) = &self.session
            && self
                .block(session.block)
                .is_none_or(|block| block.pomodoro.is_none())
        {
            self.session = None;
        }
        if let Some(prompt) = self.prompt
            && self.block(prompt.index).is_none()
        {
            self.prompt = None;
        }
        self.evaluate(true)
    }

    pub fn set_max_snoozes(&mut self, limit: u32) {
        let mut policy = self.scheduler.policy();
        policy.max_snoozes = limit;
        self.scheduler.set_policy(policy);
    }

    pub fn set_warn_day_no_longer_fits(&mut self, warn: bool) {
        self.warn_day_no_longer_fits = warn;
    }

    pub fn set_default_reps(&mut self, reps: u32) {
        self.default_reps = reps;
    }

    pub fn start(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.current.filter(|_| self.can_start()) else {
            return events;
        };
        let minute = self.now.minute_of_day();
        if self.progress.actual_day_start.is_none()
            && self.day.as_ref().is_some_and(|day| minute > day.day_start)
        {
            self.progress.actual_day_start = Some(minute);
        }
        self.progress.block_mut(index).actual_start = Some(minute);
        self.scheduler.dismiss(index);
        self.clear_prompt(PromptKind::BlockStart, None);
        events.push(DayEvent::BlockStarted {
            index,
            name: self.block_name(index),
            at: unix(self.now),
        });

        self.session = self
            .block(index)
            .and_then(|block| PomodoroSession::from_template(&with_pushups(block)))
            .map(|machine| Session {
                block: index,
                machine,
            });
        let started = self
            .session
            .as_mut()
            .map_or_default(|session| session.machine.start(self.now));
        self.apply_pomodoro(&started, &mut events);
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn pause(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.running_index().filter(|_| self.can_pause()) else {
            return events;
        };
        self.progress.block_mut(index).pauses.push(PauseInterval {
            start: self.now.minute_of_day(),
            end: None,
        });
        let produced = self
            .session
            .as_mut()
            .map_or_default(|session| session.machine.pause(self.now));
        self.apply_pomodoro(&produced, &mut events);
        if let Some(session) = &self.session
            && session.machine.state() == PomodoroState::Paused
        {
            pause_open_phase(
                &mut self.progress.block_mut(session.block).phases,
                self.now.second_of_day(),
            );
        }
        events.push(DayEvent::BlockPaused {
            index,
            name: self.block_name(index),
            at: unix(self.now),
        });
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn resume(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.running_index().filter(|_| self.is_paused()) else {
            return events;
        };
        close_open_pause(self.progress.block_mut(index), self.now.minute_of_day());
        if let Some(session) = &self.session {
            resume_open_phase(
                &mut self.progress.block_mut(session.block).phases,
                self.now.second_of_day(),
            );
        }
        let produced = self
            .session
            .as_mut()
            .map_or_default(|session| session.machine.resume(self.now));
        self.apply_pomodoro(&produced, &mut events);
        events.push(DayEvent::BlockResumed {
            index,
            name: self.block_name(index),
            at: unix(self.now),
        });
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn skip(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.current else {
            return events;
        };
        let was_running = self.running_index() == Some(index);
        let worked = if was_running {
            self.worked_now(index)
        } else {
            0
        };
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.block == index)
        {
            self.session = None;
        }
        skip_block(self.progress.block_mut(index), self.now);
        self.scheduler.dismiss(index);
        self.clear_prompt(PromptKind::BlockStart, Some(index));
        self.persist();
        if was_running {
            events.push(DayEvent::BlockEnded {
                index,
                name: self.block_name(index),
                at: unix(self.now),
                worked_minutes: worked,
            });
        }
        events.extend(self.evaluate(true));
        events
    }

    pub fn skip_phase(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(session) = self.session.as_mut() else {
            return events;
        };
        skip_open_phase(
            &mut self.progress.block_mut(session.block).phases,
            self.now.second_of_day(),
        );
        let produced = session.machine.skip(self.now);
        self.apply_pomodoro(&produced, &mut events);
        self.clear_prompt(PromptKind::Break, None);
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn postpone(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.current.filter(|_| self.can_postpone()) else {
            return events;
        };
        self.progress.block_mut(index).postponed = true;
        self.scheduler.dismiss(index);
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn extend(&mut self, minutes: u32) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.current.filter(|_| minutes > 0) else {
            return events;
        };
        let added = i32::try_from(minutes).map_or(MINUTES_PER_DAY, Minutes::new);
        self.progress.block_mut(index).extended += added.min(MINUTES_PER_DAY);
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn finish(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(index) = self.running_index() else {
            return events;
        };
        let worked = self.worked_now(index);
        let minute = self.now.minute_of_day();
        let progress = self.progress.block_mut(index);
        close_open_pause(progress, minute);
        close_open_phase(&mut progress.phases, self.now.second_of_day());
        progress.actual_end = Some(minute);
        self.session = None;
        self.persist();
        events.push(DayEvent::BlockEnded {
            index,
            name: self.block_name(index),
            at: unix(self.now),
            worked_minutes: worked,
        });
        events.extend(self.evaluate(true));
        events
    }

    pub fn confirm(&mut self, index: usize, happened: bool) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        if self.block(index).is_none() {
            return events;
        }
        self.progress.block_mut(index).confirmed = Some(happened);
        self.clear_prompt(PromptKind::Unconfirmed, Some(index));
        self.persist();
        events.extend(self.evaluate(true));
        events
    }

    pub fn restore(&mut self, index: usize) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(day) = self.day.as_ref().filter(|_| self.can_restore(index)) else {
            return events;
        };
        let Ok(result) = restore_block(day, &mut self.progress, index, self.now) else {
            return events;
        };
        let plan = day.blocks.get(index).and_then(|block| block.pomodoro);
        if self.session.as_ref().is_some_and(|session| {
            session.block == index || result.displaced == Some(session.block)
        }) {
            self.session = None;
        }
        self.scheduler.rearm(index);
        self.progress.unconfirmed_raised.remove(&index);
        if let Some(displaced) = result.displaced {
            self.scheduler.rearm(displaced);
            self.progress.unconfirmed_raised.remove(&displaced);
        }
        if let Some((plan, count)) = plan.zip(result.pomodoro_count) {
            let mut machine = PomodoroSession::new(plan, count, true);
            let started = machine.start(self.now);
            self.session = Some(Session {
                block: index,
                machine,
            });
            self.apply_pomodoro(&started, &mut events);
        }
        self.persist();
        events.push(DayEvent::BlockRestored {
            index,
            name: self.block_name(index),
        });
        events.extend(self.evaluate(true));
        events
    }

    pub fn log_pushups(&mut self, reps: u32) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        if reps == 0 {
            return events;
        }
        let index = self.pushup_block();
        self.progress.pushups.push(PushupSet {
            block_index: index,
            at: self.now.minute_of_day(),
            reps,
        });
        answer_pending_prompt(self.progress.blocks.get_mut(&index), PromptAnswer::Logged);
        self.clear_prompt(PromptKind::Break, None);
        self.persist();
        events.push(DayEvent::PushupsLogged { index, reps });
        events.extend(self.evaluate(true));
        events
    }

    pub fn dismiss_prompt(&mut self) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        let Some(prompt) = self.prompt.take() else {
            return events;
        };
        if prompt.kind == PromptKind::Break
            && answer_pending_prompt(
                self.progress.blocks.get_mut(&prompt.index),
                PromptAnswer::Skipped,
            )
        {
            self.persist();
        }
        events.extend(self.evaluate(true));
        events
    }

    pub fn snooze(&mut self, index: usize) -> Vec<DayEvent> {
        let mut events = self.evaluate(true);
        if self.scheduler.snooze(index, self.now) {
            self.clear_prompt(PromptKind::BlockStart, Some(index));
            events.extend(self.evaluate(true));
        }
        events
    }

    #[must_use]
    pub fn can_snooze(&self, index: usize) -> bool {
        self.scheduler.can_snooze(index)
    }

    #[must_use]
    pub fn can_restore(&self, index: usize) -> bool {
        self.day.as_ref().is_some_and(|day| {
            restore_refusal(day, &self.progress, index, self.now.time_point()).is_none()
        })
    }

    #[must_use]
    pub fn view(&self) -> DayView {
        let date = self.date.unwrap_or_else(|| self.now.date());
        DayView {
            date: date.to_string(),
            weekday: weekday_key(date.weekday()).to_owned(),
            now: minutes_u32(self.now.minute_of_day()),
            free_day: self.day.is_none(),
            template_error: self.template_error.clone(),
            storage_error: self.storage_error.clone(),
            blocks: self
                .plan
                .blocks
                .iter()
                .filter_map(|planned| self.block_view(planned.template_index))
                .collect(),
            current: self.current.and_then(|index| self.current_view(index)),
            actions: ActionsView {
                can_start: self.can_start(),
                can_pause: self.can_pause(),
                can_resume: self.is_paused(),
                can_skip: self.current.is_some(),
                can_postpone: self.can_postpone(),
                can_finish: self.running_index().is_some(),
                can_extend: self.can_extend(),
                can_skip_phase: self.can_skip_phase(),
            },
            summary: self.summary_view(),
            does_not_fit: self.plan.does_not_fit(),
            prompt: self.prompt.and_then(|prompt| self.prompt_view(prompt)),
        }
    }

    fn evaluate(&mut self, with_alarms: bool) -> Vec<DayEvent> {
        let now = self.clock.now();
        self.now = now;
        let point = now.time_point();
        if self.date != Some(point.date) {
            self.load_day(point.date);
        }

        let mut events = Vec::new();
        let produced = self
            .session
            .as_mut()
            .map_or_default(|session| session.machine.tick(now));
        self.apply_pomodoro(&produced, &mut events);

        let Some(day) = self.day.as_ref() else {
            self.plan = DayPlan::default();
            self.current = None;
            return events;
        };
        self.plan = plan(day, &self.progress, point);
        self.current = self.pick_current();
        if with_alarms {
            let raised = self
                .scheduler
                .evaluate(day, &self.plan, &self.progress, &produced, now);
            for alarm in &raised {
                self.raise(alarm, &mut events);
            }
            if record_raised(&mut self.progress, &raised) {
                self.persist();
            }
        }
        events
    }

    fn template_for(&self, date: Option<Date>) -> Option<DayTemplate> {
        let date = date?;
        self.document.as_ref()?.week.day(date.weekday()).cloned()
    }

    fn load_day(&mut self, date: Date) {
        if self.date.is_some() {
            self.persist();
        }
        self.date = Some(date);
        self.session = None;
        self.prompt = None;
        self.scheduler.reset();
        self.progress = DayProgress::default();
        self.storage_error = None;
        self.day = self.template_for(Some(date));
        if self.day.is_none() {
            return;
        }
        match self.store.load(date) {
            Ok(Some(progress)) => self.progress = progress,
            Ok(None) => {}
            Err(error) => self.storage_error = Some(error.to_string()),
        }
        self.restore_session(date);
    }

    fn restore_session(&mut self, date: Date) {
        let Some(index) = self.running_index() else {
            return;
        };
        let Some((block, progress)) = self.block(index).zip(self.progress.block(index)) else {
            return;
        };
        self.session = PomodoroSession::restore(
            &with_pushups(block),
            &progress.phases,
            date,
            progress.pomodoro_count,
        )
        .map(|machine| Session {
            block: index,
            machine,
        });
    }

    fn persist(&mut self) {
        let (Some(date), Some(_)) = (self.date, &self.day) else {
            return;
        };
        self.storage_error = self
            .store
            .save(date, &self.progress)
            .err()
            .map(|error| error.to_string());
    }

    fn apply_pomodoro(&mut self, produced: &[PomodoroEvent], events: &mut Vec<DayEvent>) {
        let (Some(index), Some(date)) = (self.session.as_ref().map(|s| s.block), self.date) else {
            return;
        };
        if produced.is_empty() {
            return;
        }
        let worked = self.worked_now(index);
        let name = self.block_name(index);
        let now = self.now;
        let progress = self.progress.block_mut(index);
        record_events(progress, produced, date, now);
        for event in produced {
            match *event {
                PomodoroEvent::PhaseStarted { phase, at, .. } => {
                    events.push(DayEvent::PhaseStarted {
                        index,
                        phase,
                        at: unix(at),
                    });
                }
                PomodoroEvent::PushupPrompt { set_index } => events.push(DayEvent::PushupPrompt {
                    index,
                    set: set_index,
                }),
                PomodoroEvent::SessionCompleted { at } => {
                    events.push(DayEvent::PomodoroFinished {
                        index,
                        at: unix(at),
                    });
                    if progress.actual_start.is_some() && progress.actual_end.is_none() {
                        close_open_pause(progress, now.minute_of_day());
                        progress.actual_end = Some(now.minute_of_day());
                        events.push(DayEvent::BlockEnded {
                            index,
                            name: name.clone(),
                            at: unix(now),
                            worked_minutes: worked,
                        });
                    }
                }
            }
        }
        self.persist();
    }

    fn raise(&mut self, alarm: &Alarm, events: &mut Vec<DayEvent>) {
        if alarm.kind == AlarmKind::DayNoLongerFits && !self.warn_day_no_longer_fits {
            return;
        }
        let session = self
            .session
            .as_ref()
            .map(|session| (session.block, session.machine.state()));
        let index = match alarm.kind {
            AlarmKind::PomodoroFocusEnd | AlarmKind::BreakEnd => {
                alarm.block_index.or(session.map(|(block, _)| block))
            }
            _ => alarm.block_index,
        };
        let name = index.map_or_default(|index| self.block_name(index));
        let (title, message) = match alarm.kind {
            AlarmKind::BlockStart => (name, "Block starts now".to_owned()),
            AlarmKind::BlockEndingSoon => {
                let lead = self.scheduler.policy().ending_soon_lead.get();
                let unit = if lead == 1 { "minute" } else { "minutes" };
                (name, format!("Ends in {lead} {unit}"))
            }
            AlarmKind::SoftReminder => (name, "Whenever you are ready".to_owned()),
            AlarmKind::PomodoroFocusEnd => {
                let finished = session.is_none_or(|(_, state)| state == PomodoroState::Completed);
                let message = if finished {
                    "Last pomodoro finished"
                } else {
                    "Take a break"
                };
                ("Focus done".to_owned(), message.to_owned())
            }
            AlarmKind::BreakEnd => ("Break over".to_owned(), "Back to focus".to_owned()),
            AlarmKind::DayNoLongerFits => (
                "The day no longer fits".to_owned(),
                "Some blocks end after the cutoff".to_owned(),
            ),
            AlarmKind::UnconfirmedPending => (name, "Did you do this?".to_owned()),
        };
        events.push(DayEvent::Alarm {
            alarm: AlarmName::from(alarm.kind),
            index,
            title,
            message,
        });
        if let Some(index) = index
            && let Some(prompt) = self.prompt_for(alarm.kind, index, session.map(|(_, s)| s))
        {
            self.prompt = Some(prompt);
        }
    }

    fn prompt_for(
        &self,
        kind: AlarmKind,
        index: usize,
        state: Option<PomodoroState>,
    ) -> Option<Prompt> {
        let prompt = |kind, phase| Prompt { kind, index, phase };
        match kind {
            AlarmKind::BlockStart => self
                .block(index)
                .filter(|block| block.fullscreen_alarm)
                .map(|_| prompt(PromptKind::BlockStart, None)),
            AlarmKind::PomodoroFocusEnd => match state? {
                PomodoroState::Completed => Some(prompt(PromptKind::BlockDone, None)),
                running => phase_of(running)
                    .filter(|phase| *phase != PhaseKind::Focus)
                    .map(|phase| prompt(PromptKind::Break, Some(phase))),
            },
            AlarmKind::UnconfirmedPending => Some(prompt(PromptKind::Unconfirmed, None)),
            AlarmKind::BlockEndingSoon
            | AlarmKind::SoftReminder
            | AlarmKind::BreakEnd
            | AlarmKind::DayNoLongerFits => None,
        }
    }

    fn clear_prompt(&mut self, kind: PromptKind, index: Option<usize>) {
        if self
            .prompt
            .is_some_and(|prompt| prompt.kind == kind && index.is_none_or(|i| i == prompt.index))
        {
            self.prompt = None;
        }
    }

    fn block(&self, index: usize) -> Option<&BlockTemplate> {
        self.day.as_ref()?.blocks.get(index)
    }

    fn block_name(&self, index: usize) -> String {
        let Some(block) = self.block(index) else {
            return String::new();
        };
        self.document
            .as_ref()
            .and_then(|document| {
                document
                    .activities
                    .iter()
                    .find(|activity| activity.id == block.activity_id)
            })
            .map_or_else(
                || block.activity_id.clone(),
                |activity| activity.name.clone(),
            )
    }

    fn running_index(&self) -> Option<usize> {
        self.progress
            .blocks
            .iter()
            .find(|(_, progress)| {
                progress.actual_start.is_some()
                    && progress.actual_end.is_none()
                    && !progress.skipped
            })
            .map(|(index, _)| *index)
    }

    fn pick_current(&self) -> Option<usize> {
        if let Some(running) = self.running_index() {
            return Some(running);
        }
        let mut next: Option<(usize, Minutes)> = None;
        for planned in &self.plan.blocks {
            if planned.state == BlockState::Active {
                return Some(planned.template_index);
            }
            let pending = matches!(planned.state, BlockState::Upcoming | BlockState::DoesNotFit);
            if pending && next.is_none_or(|(_, start)| planned.start < start) {
                next = Some((planned.template_index, planned.start));
            }
        }
        next.map(|(index, _)| index)
    }

    fn pushup_block(&self) -> usize {
        self.session
            .as_ref()
            .map(|session| session.block)
            .or(self.current)
            .unwrap_or(0)
    }

    fn worked_now(&self, index: usize) -> u32 {
        let Some(day) = self.day.as_ref() else {
            return 0;
        };
        let fresh = plan(day, &self.progress, self.now.time_point());
        fresh.block(index).map_or(0, |planned| {
            minutes_u32(worked_minutes(
                planned,
                self.progress.block(index),
                self.now.minute_of_day(),
            ))
        })
    }

    fn is_paused(&self) -> bool {
        self.running_index()
            .and_then(|index| self.progress.block(index))
            .and_then(|progress| progress.pauses.last())
            .is_some_and(|pause| pause.end.is_none())
    }

    fn can_start(&self) -> bool {
        self.current.is_some() && self.running_index().is_none()
    }

    fn can_pause(&self) -> bool {
        self.running_index().is_some() && !self.is_paused()
    }

    fn can_postpone(&self) -> bool {
        self.current
            .and_then(|index| self.block(index))
            .is_some_and(|block| block.kind == BlockKind::Flexible)
            && self.running_index().is_none()
    }

    fn can_extend(&self) -> bool {
        self.current
            .and_then(|index| self.plan.block(index))
            .is_some_and(|planned| {
                matches!(planned.state, BlockState::Active | BlockState::Upcoming)
            })
    }

    fn current_session(&self) -> Option<&PomodoroSession> {
        self.session
            .as_ref()
            .filter(|session| Some(session.block) == self.current)
            .map(|session| &session.machine)
    }

    fn can_skip_phase(&self) -> bool {
        self.current_session().is_some_and(|machine| {
            !matches!(
                machine.state(),
                PomodoroState::Idle | PomodoroState::Completed
            )
        })
    }

    fn block_view(&self, index: usize) -> Option<BlockView> {
        let block = self.block(index)?;
        let planned = self.plan.block(index)?;
        let progress = self.progress.block(index);
        Some(BlockView {
            index,
            name: self.block_name(index),
            activity_id: block.activity_id.clone(),
            kind: block.kind,
            mode: block.mode,
            start: minutes_u32(planned.start),
            end: minutes_u32(planned.end),
            duration_minutes: minutes_u32((planned.end - planned.start).max(Minutes::ZERO)),
            state: planned.state.into(),
            current: self.current == Some(index),
            overruns_cutoff: planned.overruns_cutoff,
            pomodoro_count: progress
                .and_then(|found| found.pomodoro_count)
                .or_else(|| block.resolved_pomodoro_count())
                .unwrap_or(0),
            can_restore: self.can_restore(index),
            skipped_at: progress
                .filter(|found| found.skipped)
                .and_then(|found| found.skips.last())
                .map(|skip| minutes_u32(skip.at)),
            worked_minutes: minutes_u32(worked_minutes(
                planned,
                progress,
                self.now.minute_of_day(),
            )),
            pushups: block.pushups_on_break,
            work: self.counts_as_work(&block.activity_id),
        })
    }

    fn counts_as_work(&self, activity_id: &str) -> bool {
        self.document
            .as_ref()
            .and_then(|document| {
                document
                    .activities
                    .iter()
                    .find(|activity| activity.id == activity_id)
            })
            .map_or_else(
                || {
                    Activity {
                        id: activity_id.to_owned(),
                        ..Activity::default()
                    }
                    .counts_as_work()
                },
                Activity::counts_as_work,
            )
    }

    fn current_view(&self, index: usize) -> Option<CurrentView> {
        let planned = self.plan.block(index)?;
        let running = self.running_index() == Some(index);
        let edge = if planned.state == BlockState::Active {
            planned.end
        } else {
            planned.start
        };
        let date = self.date?;
        Some(CurrentView {
            index,
            name: self.block_name(index),
            start: minutes_u32(planned.start),
            end: minutes_u32(planned.end),
            running,
            paused: running && self.is_paused(),
            remaining_seconds: seconds_u32(Instant::start_of_day(date) + edge - self.now),
            pomodoro: self.pomodoro_view(),
        })
    }

    fn pomodoro_view(&self) -> Option<PomodoroView> {
        let machine = self.current_session()?;
        let phase = phase_of(machine.active_phase())?;
        let plan = machine.plan();
        let length = match phase {
            PhaseKind::Focus => plan.focus,
            PhaseKind::ShortBreak => plan.short_break,
            PhaseKind::LongBreak => plan.long_break,
        };
        let remaining = machine.remaining(self.now);
        let done = machine.completed_sessions();
        let next_break_at = (phase == PhaseKind::Focus && done + 1 < machine.total_count())
            .then(|| minutes_u32((self.now + remaining).minute_of_day()));
        Some(PomodoroView {
            index: machine.current_index() + 1,
            total: machine.total_count(),
            phase,
            phase_seconds: seconds_u32(Seconds::from(length)),
            remaining_seconds: seconds_u32(remaining),
            done,
            on_break: phase != PhaseKind::Focus,
            next_break_at,
        })
    }

    fn summary_view(&self) -> SummaryView {
        let pushups_today = self.progress.pushups.iter().map(|set| set.reps).sum();
        let Some(day) = self.day.as_ref() else {
            return SummaryView {
                pushups_today,
                ..SummaryView::default()
            };
        };
        let activities = self
            .document
            .as_ref()
            .map_or(&[][..], |document| document.activities.as_slice());
        let summary = summary_activity(day, activities).map_or_default(|activity| {
            summarize_activity(
                day,
                &self.plan,
                &self.progress,
                &activity,
                self.now.minute_of_day(),
            )
        });
        SummaryView {
            done_minutes: minutes_u32(summary.done),
            target_minutes: minutes_u32(summary.target),
            pushups_today,
        }
    }

    fn prompt_view(&self, prompt: Prompt) -> Option<PromptView> {
        let planned = self.plan.block(prompt.index)?;
        Some(PromptView {
            kind: prompt.kind,
            index: prompt.index,
            name: self.block_name(prompt.index),
            start: minutes_u32(planned.start),
            end: minutes_u32(planned.end),
            phase: prompt.phase,
            pushups: prompt.kind == PromptKind::Break,
            default_reps: self.default_reps,
            snoozable: prompt.kind == PromptKind::BlockStart
                && self.scheduler.can_snooze(prompt.index),
        })
    }
}
