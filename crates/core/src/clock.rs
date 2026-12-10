use crate::time::{Instant, Seconds};

pub trait Clock {
    fn now(&self) -> Instant;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        let local = jiff::ZonedDateTime::now().datetime();
        let second_of_day = i64::from(local.hour()) * 3600
            + i64::from(local.minute()) * 60
            + i64::from(local.second());
        Instant::start_of_day(local.date()) + Seconds::new(second_of_day)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManualClock {
    now: Instant,
}

impl ManualClock {
    #[must_use]
    pub const fn new(start: Instant) -> Self {
        Self { now: start }
    }

    pub fn set(&mut self, value: Instant) {
        self.now = value;
    }

    pub fn advance(&mut self, delta: Seconds) {
        self.now += delta;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Instant {
        self.now
    }
}
