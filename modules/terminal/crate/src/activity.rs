use serde::Serialize;

pub const WORK_AFTER_MS: i64 = 1_500;
pub const QUIET_MS: i64 = 3_000;
pub const ECHO_MS: i64 = 400;
const LONG_AGO: i64 = -1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityState {
    Idle,
    Working,
    Finished,
}

#[derive(Debug, Clone)]
pub struct Activity {
    state: ActivityState,
    since: i64,
    last_input: i64,
    last_output: i64,
    burst_start: Option<i64>,
    exited: bool,
}

impl Activity {
    #[must_use]
    pub fn new(now: i64) -> Self {
        Self {
            state: ActivityState::Idle,
            since: now,
            last_input: LONG_AGO,
            last_output: LONG_AGO,
            burst_start: None,
            exited: false,
        }
    }

    #[must_use]
    pub fn state(&self) -> ActivityState {
        self.state
    }

    #[must_use]
    pub fn since(&self) -> i64 {
        self.since
    }

    #[must_use]
    pub fn is_exited(&self) -> bool {
        self.exited
    }

    fn set(&mut self, state: ActivityState, now: i64) {
        if state != self.state {
            self.state = state;
            self.since = now;
        }
    }

    pub fn input(&mut self, now: i64) {
        self.last_input = now;
        self.burst_start = None;
        if !self.exited && self.state == ActivityState::Finished {
            self.set(ActivityState::Idle, now);
        }
    }

    pub fn output(&mut self, now: i64) {
        let echo = now - self.last_input < ECHO_MS;
        if now - self.last_output > QUIET_MS {
            self.burst_start = None;
        }
        self.last_output = now;
        if echo || self.exited {
            return;
        }
        let start = *self.burst_start.get_or_insert(now);
        if now - start >= WORK_AFTER_MS {
            self.set(ActivityState::Working, now);
        }
    }

    pub fn exited(&mut self, now: i64) {
        self.exited = true;
        self.set(ActivityState::Finished, now);
    }

    pub fn tick(&mut self, now: i64) -> bool {
        let before = self.state;
        if now - self.last_output > QUIET_MS {
            self.burst_start = None;
        }
        if !self.exited
            && self.state == ActivityState::Working
            && now - self.last_output >= QUIET_MS
        {
            self.set(ActivityState::Finished, now);
        }
        before != self.state
    }
}
