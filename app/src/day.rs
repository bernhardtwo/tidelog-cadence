use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use cadence_core::clock::SystemClock;
use cadence_core::phase::PhaseKind;
use cadence_core::settings_json::AppSettings;
use cadence_day::{DayController, DayEvent, DayView, FileProgressStore};
use cadence_host::{BlockEvent, CoreEvent, ModuleHost, Phase, PomodoroEvent, Profile};
use serde::Deserialize;
use tauri::{AppHandle, Manager, Runtime};

use crate::documents::Documents;
use crate::platform::Platform;

const TICK: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum DayAction {
    Start,
    Pause,
    Resume,
    Skip,
    SkipPhase,
    Postpone,
    Extend { minutes: u32 },
    Finish,
    Confirm { index: usize, happened: bool },
    Restore { index: usize },
    Snooze { index: usize },
    LogPushups { reps: u32 },
    DismissPrompt,
}

pub fn apply(controller: &mut DayController, action: DayAction) -> Vec<DayEvent> {
    match action {
        DayAction::Start => controller.start(),
        DayAction::Pause => controller.pause(),
        DayAction::Resume => controller.resume(),
        DayAction::Skip => controller.skip(),
        DayAction::SkipPhase => controller.skip_phase(),
        DayAction::Postpone => controller.postpone(),
        DayAction::Extend { minutes } => controller.extend(minutes),
        DayAction::Finish => controller.finish(),
        DayAction::Confirm { index, happened } => controller.confirm(index, happened),
        DayAction::Restore { index } => controller.restore(index),
        DayAction::Snooze { index } => controller.snooze(index),
        DayAction::LogPushups { reps } => controller.log_pushups(reps),
        DayAction::DismissPrompt => controller.dismiss_prompt(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Routed {
    Bus(CoreEvent),
    Notify { title: String, body: String },
}

#[derive(Debug, Default)]
pub struct EventRouter {
    phase: Option<Phase>,
}

const fn phase(kind: PhaseKind) -> Phase {
    match kind {
        PhaseKind::Focus => Phase::Focus,
        PhaseKind::ShortBreak => Phase::ShortBreak,
        PhaseKind::LongBreak => Phase::LongBreak,
    }
}

impl EventRouter {
    pub fn route(&mut self, events: Vec<DayEvent>) -> Vec<Routed> {
        events
            .into_iter()
            .filter_map(|event| self.route_one(event))
            .collect()
    }

    fn route_one(&mut self, event: DayEvent) -> Option<Routed> {
        let core = match event {
            DayEvent::BlockStarted { name, at, .. } => {
                self.phase = None;
                CoreEvent::Block(BlockEvent::Started { name, at })
            }
            DayEvent::BlockPaused { name, at, .. } => {
                CoreEvent::Block(BlockEvent::Paused { name, at })
            }
            DayEvent::BlockResumed { name, at, .. } => {
                CoreEvent::Block(BlockEvent::Resumed { name, at })
            }
            DayEvent::BlockEnded { name, at, .. } => {
                self.phase = None;
                CoreEvent::Block(BlockEvent::Ended { name, at })
            }
            DayEvent::PhaseStarted {
                phase: kind, at, ..
            } => {
                let to = phase(kind);
                let event = match self.phase.replace(to) {
                    None => PomodoroEvent::Started { phase: to, at },
                    Some(from) => PomodoroEvent::PhaseChanged { from, to, at },
                };
                CoreEvent::Pomodoro(event)
            }
            DayEvent::PomodoroFinished { at, .. } => CoreEvent::Pomodoro(PomodoroEvent::Finished {
                phase: self.phase.take().unwrap_or(Phase::Focus),
                at,
            }),
            DayEvent::Alarm { title, message, .. } => {
                return Some(Routed::Notify {
                    title,
                    body: message,
                });
            }
            DayEvent::BlockRestored { .. }
            | DayEvent::PushupPrompt { .. }
            | DayEvent::PushupsLogged { .. } => return None,
        };
        Some(Routed::Bus(core))
    }
}

pub struct Day {
    controller: Mutex<DayController>,
    router: Mutex<EventRouter>,
}

impl Day {
    #[must_use]
    pub fn new(profile: &Profile, documents: &Documents) -> Self {
        let (document, error) = match documents.template() {
            Ok(document) => (Some(document), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let store = FileProgressStore::new(profile.core_dir().join("progress"));
        let mut controller =
            DayController::new(Box::new(SystemClock), Box::new(store), document, error);
        apply_settings(&mut controller, &documents.settings().unwrap_or_default());
        Self {
            controller: Mutex::new(controller),
            router: Mutex::new(EventRouter::default()),
        }
    }

    pub fn with<T>(&self, change: impl FnOnce(&mut DayController) -> T) -> T {
        let mut controller = self
            .controller
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        change(&mut controller)
    }

    #[must_use]
    pub fn view(&self) -> DayView {
        self.with(|controller| controller.view())
    }

    pub fn dispatch<R: Runtime>(&self, app: &AppHandle<R>, events: Vec<DayEvent>) {
        if events.is_empty() {
            return;
        }
        let routed = self
            .router
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .route(events);
        for item in routed {
            match item {
                Routed::Bus(event) => app.state::<ModuleHost>().publish(event),
                Routed::Notify { title, body } => {
                    let _ = app.state::<Platform>().notifier.notify(&title, &body);
                }
            }
        }
    }
}

pub fn apply_settings(controller: &mut DayController, settings: &AppSettings) {
    controller.set_max_snoozes(settings.max_snoozes);
    controller.set_warn_day_no_longer_fits(settings.warn_day_no_longer_fits);
    controller.set_default_reps(settings.default_reps);
}

pub fn start_ticker<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(TICK);
            let day = app.state::<Day>();
            let events = day.with(DayController::tick);
            day.dispatch(&app, events);
            crate::tray::refresh(&app);
        }
    });
}
