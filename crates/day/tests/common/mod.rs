#![allow(
    dead_code,
    reason = "each test file uses its own subset of the helpers"
)]

use std::sync::{Arc, Mutex, PoisonError};

use cadence_core::clock::Clock;
use cadence_core::template_json::{TemplateDocument, load_template};
use cadence_core::time::{Date, Instant, Seconds, TimePoint, time_of_day};
use cadence_day::{DayController, DayEvent, MemoryProgressStore, ProgressStore};

pub const MONDAY: Date = Date::constant(2026, 12, 7);
pub const TUESDAY: Date = Date::constant(2026, 12, 8);
pub const SATURDAY: Date = Date::constant(2026, 12, 12);

#[derive(Debug, Clone)]
pub struct TestClock(Arc<Mutex<Instant>>);

impl TestClock {
    pub fn at(date: Date, hours: i32, minutes: i32, seconds: i64) -> Self {
        Self(Arc::new(Mutex::new(instant(date, hours, minutes, seconds))))
    }

    pub fn set(&self, value: Instant) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = value;
    }

    pub fn now(&self) -> Instant {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Clock for TestClock {
    fn now(&self) -> Instant {
        Self::now(self)
    }
}

pub fn instant(date: Date, hours: i32, minutes: i32, seconds: i64) -> Instant {
    TimePoint::new(date, time_of_day(hours, minutes)).instant() + Seconds::new(seconds)
}

pub fn monday(hours: i32, minutes: i32) -> Instant {
    instant(MONDAY, hours, minutes, 0)
}

pub fn unix(at: Instant) -> i64 {
    (at - Instant::start_of_day(Date::constant(1970, 1, 1))).get()
}

pub fn document(monday: &str, tuesday: &str) -> TemplateDocument {
    let text = format!(
        r##"{{
  "version": 1,
  "activities": [
    {{ "id": "work", "name": "Work", "color": "#3366ff" }},
    {{ "id": "lunch", "name": "Lunch", "color": "#33aa66" }},
    {{ "id": "french", "name": "French", "color": "#aa3366" }},
    {{ "id": "reading", "name": "Reading", "color": "#666666" }}
  ],
  "week": {{ "mon": {monday}, "tue": {tuesday} }}
}}"##
    );
    load_template(&text).expect("test template is valid")
}

pub fn day(blocks: &str) -> String {
    format!(r#"{{ "dayStart": "08:00", "dayCutoff": "23:00", "blocks": [{blocks}] }}"#)
}

pub fn monday_only(blocks: &str) -> TemplateDocument {
    document(&day(blocks), "null")
}

pub fn flexible(activity: &str, duration: i32) -> String {
    format!(r#"{{ "activity": "{activity}", "kind": "flexible", "duration": {duration} }}"#)
}

pub fn anchored(activity: &str, start: &str, duration: i32) -> String {
    format!(
        r#"{{ "activity": "{activity}", "kind": "anchored", "start": "{start}", "duration": {duration} }}"#
    )
}

pub fn pomodoro_block(activity: &str, count: u32) -> String {
    format!(
        r#"{{ "activity": "{activity}", "kind": "flexible", "pomodoro": {{ "focus": 25, "shortBreak": 5, "longBreak": 15, "longBreakEvery": 4, "count": {count} }} }}"#
    )
}

pub struct Harness {
    pub clock: TestClock,
    pub store: MemoryProgressStore,
    pub controller: DayController,
}

impl Harness {
    pub fn new(clock: TestClock, document: TemplateDocument) -> Self {
        Self::with_store(clock, MemoryProgressStore::default(), Some(document))
    }

    pub fn with_store(
        clock: TestClock,
        store: MemoryProgressStore,
        document: Option<TemplateDocument>,
    ) -> Self {
        let controller = DayController::new(
            Box::new(clock.clone()),
            Box::new(store.clone()),
            document,
            None,
        );
        Self {
            clock,
            store,
            controller,
        }
    }

    pub fn jump(&mut self, to: Instant) -> Vec<DayEvent> {
        self.clock.set(to);
        self.controller.tick()
    }

    pub fn run_until(&mut self, to: Instant) -> Vec<DayEvent> {
        let mut events = Vec::new();
        while self.clock.now() < to {
            self.clock.set(self.clock.now() + Seconds::new(1));
            events.extend(self.controller.tick());
        }
        events
    }

    pub fn stored(&self, date: Date) -> cadence_core::planner::DayProgress {
        self.store
            .load(date)
            .expect("memory store never fails")
            .expect("progress was saved")
    }
}

pub fn alarms(events: &[DayEvent]) -> Vec<cadence_day::AlarmName> {
    events
        .iter()
        .filter_map(|event| match event {
            DayEvent::Alarm { alarm, .. } => Some(*alarm),
            _ => None,
        })
        .collect()
}
