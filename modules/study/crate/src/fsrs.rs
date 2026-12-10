pub const FSRS_VERSION: &str = "FSRS-5";
pub const SECONDS_PER_DAY: i64 = 86_400;
pub const DEFAULT_RETENTION: f64 = 0.9;
pub const DEFAULT_MAXIMUM_INTERVAL_DAYS: i64 = 36_500;
pub const DEFAULT_WEIGHTS: [f64; 19] = [
    0.402_55, 1.183_85, 3.173, 15.691_05, 7.1949, 0.5345, 1.4604, 0.0046, 1.545_75, 0.1192,
    1.019_25, 1.9395, 0.11, 0.296_05, 2.2698, 0.2315, 2.9898, 0.516_55, 0.6621,
];

const DECAY: f64 = -0.5;
const FACTOR: f64 = 19.0 / 81.0;
const MINIMUM_STABILITY: f64 = 0.01;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SchedulerError {
    #[error("FSRS-5 needs 19 weights, got {0}")]
    Weights(usize),
    #[error("a review at {now} comes before the last review at {last}")]
    TimeWentBack { now: i64, last: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    pub const ALL: [Self; 4] = [Self::Again, Self::Hard, Self::Good, Self::Easy];

    #[must_use]
    pub fn from_grade(grade: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|rating| rating.grade() == grade)
    }

    #[must_use]
    pub fn grade(self) -> u8 {
        self as u8
    }

    fn value(self) -> f64 {
        f64::from(self.grade())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardState {
    #[default]
    New,
    Learning,
    Review,
    Relearning,
}

impl CardState {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Learning => "learning",
            Self::Review => "review",
            Self::Relearning => "relearning",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::New, Self::Learning, Self::Review, Self::Relearning]
            .into_iter()
            .find(|state| state.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Memory {
    pub state: CardState,
    pub stability: f64,
    pub difficulty: f64,
    pub due: Option<i64>,
    pub last_review: Option<i64>,
    pub reps: u32,
    pub lapses: u32,
    pub step: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryState {
    pub stability: f64,
    pub difficulty: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Recall {
    SameDay,
    After { retrievability: f64 },
}

pub trait MemoryModel {
    fn next(&self, before: Option<MemoryState>, rating: Rating, recall: Recall) -> MemoryState;
    fn interval_days(&self, stability: f64, desired_retention: f64) -> f64;
    fn retrievability(&self, stability: f64, elapsed_days: u32) -> f64;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fsrs {
    w: [f64; 19],
}

impl Fsrs {
    pub fn new(weights: &[f64]) -> Result<Self, SchedulerError> {
        let w = weights
            .try_into()
            .map_err(|_| SchedulerError::Weights(weights.len()))?;
        Ok(Self { w })
    }

    fn initial_difficulty(&self, rating: Rating) -> f64 {
        (self.w[4] - (self.w[5] * (rating.value() - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
    }

    fn next_difficulty(&self, difficulty: f64, rating: Rating) -> f64 {
        let delta = -(self.w[6] * (rating.value() - 3.0));
        let damped = difficulty + (10.0 - difficulty) * delta / 9.0;
        let reverted =
            self.w[7] * self.initial_difficulty(Rating::Easy) + (1.0 - self.w[7]) * damped;
        reverted.clamp(1.0, 10.0)
    }

    fn short_term_stability(&self, stability: f64, rating: Rating) -> f64 {
        stability * (self.w[17] * (rating.value() - 3.0 + self.w[18])).exp()
    }

    fn recall_stability(&self, before: MemoryState, retrievability: f64, rating: Rating) -> f64 {
        let w = &self.w;
        let hard_penalty = if rating == Rating::Hard { w[15] } else { 1.0 };
        let easy_bonus = if rating == Rating::Easy { w[16] } else { 1.0 };
        let growth = w[8].exp()
            * (11.0 - before.difficulty)
            * before.stability.powf(-w[9])
            * ((w[10] * (1.0 - retrievability)).exp() - 1.0)
            * hard_penalty
            * easy_bonus;
        before.stability * (growth + 1.0)
    }

    fn forget_stability(&self, before: MemoryState, retrievability: f64) -> f64 {
        let w = &self.w;
        w[11]
            * before.difficulty.powf(-w[12])
            * ((before.stability + 1.0).powf(w[13]) - 1.0)
            * ((1.0 - retrievability) * w[14]).exp()
    }
}

impl MemoryModel for Fsrs {
    fn next(&self, before: Option<MemoryState>, rating: Rating, recall: Recall) -> MemoryState {
        let Some(before) = before else {
            return MemoryState {
                stability: self.w[usize::from(rating.grade() - 1)].max(MINIMUM_STABILITY),
                difficulty: self.initial_difficulty(rating),
            };
        };
        let stability = match recall {
            Recall::SameDay => self.short_term_stability(before.stability, rating),
            Recall::After { retrievability } if rating == Rating::Again => {
                self.forget_stability(before, retrievability)
            }
            Recall::After { retrievability } => {
                self.recall_stability(before, retrievability, rating)
            }
        };
        MemoryState {
            stability: stability.max(MINIMUM_STABILITY),
            difficulty: self.next_difficulty(before.difficulty, rating),
        }
    }

    fn interval_days(&self, stability: f64, desired_retention: f64) -> f64 {
        stability / FACTOR * (desired_retention.powf(1.0 / DECAY) - 1.0)
    }

    fn retrievability(&self, stability: f64, elapsed_days: u32) -> f64 {
        (1.0 + FACTOR * f64::from(elapsed_days) / stability).powf(DECAY)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub weights: Vec<f64>,
    pub desired_retention: f64,
    pub learning_steps_minutes: Vec<f64>,
    pub relearning_steps_minutes: Vec<f64>,
    pub maximum_interval_days: i64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            weights: DEFAULT_WEIGHTS.to_vec(),
            desired_retention: DEFAULT_RETENTION,
            learning_steps_minutes: vec![1.0, 10.0],
            relearning_steps_minutes: vec![10.0],
            maximum_interval_days: DEFAULT_MAXIMUM_INTERVAL_DAYS,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Scheduler<M = Fsrs> {
    model: M,
    config: Config,
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "the value is rounded and clamped to the i64 range first"
)]
fn round_to_i64(value: f64) -> i64 {
    if value.is_nan() {
        return 0;
    }
    value.round().clamp(-9.0e18, 9.0e18) as i64
}

fn minutes_to_seconds(minutes: f64) -> i64 {
    round_to_i64(minutes * 60.0)
}

fn whole_days_between(from: i64, to: i64) -> u32 {
    if to <= from {
        0
    } else {
        u32::try_from((to - from) / SECONDS_PER_DAY).unwrap_or(u32::MAX)
    }
}

fn step_interval(steps: &[f64], step: &mut usize, rating: Rating) -> Option<i64> {
    let first = *steps.first()?;
    let count = steps.len();
    match rating {
        Rating::Again => {
            *step = 0;
            Some(minutes_to_seconds(first))
        }
        Rating::Hard if *step == 0 && count == 1 => Some(minutes_to_seconds(first * 1.5)),
        Rating::Hard if *step == 0 => Some(minutes_to_seconds(f64::midpoint(first, steps[1]))),
        Rating::Hard => Some(minutes_to_seconds(steps[(*step).min(count - 1)])),
        Rating::Good if *step + 1 >= count => None,
        Rating::Good => {
            *step += 1;
            Some(minutes_to_seconds(steps[*step]))
        }
        Rating::Easy => None,
    }
}

impl Scheduler<Fsrs> {
    pub fn new(config: Config) -> Result<Self, SchedulerError> {
        Ok(Self {
            model: Fsrs::new(&config.weights)?,
            config,
        })
    }
}

impl<M: MemoryModel> Scheduler<M> {
    pub fn with_model(model: M, config: Config) -> Self {
        Self { model, config }
    }

    #[must_use]
    pub fn retrievability(&self, memory: &Memory, now: i64) -> f64 {
        match memory.last_review {
            Some(last) if memory.stability > 0.0 => self
                .model
                .retrievability(memory.stability, whole_days_between(last, now)),
            _ => 0.0,
        }
    }

    #[must_use]
    pub fn next_interval_days(&self, stability: f64) -> i64 {
        let days = self
            .model
            .interval_days(stability, self.config.desired_retention);
        round_to_i64(days).clamp(1, self.config.maximum_interval_days.max(1))
    }

    fn review_interval(&self, stability: f64) -> i64 {
        self.next_interval_days(stability) * SECONDS_PER_DAY
    }

    pub fn review(
        &self,
        before: &Memory,
        rating: Rating,
        now: i64,
    ) -> Result<Memory, SchedulerError> {
        if let Some(last) = before.last_review.filter(|last| now < *last) {
            return Err(SchedulerError::TimeWentBack { now, last });
        }
        let mut after = before.clone();
        after.last_review = Some(now);
        after.reps = before.reps + 1;
        if before.state == CardState::New {
            let next = self.model.next(None, rating, Recall::SameDay);
            after.stability = next.stability;
            after.difficulty = next.difficulty;
            after.state = CardState::Learning;
            after.step = 0;
        } else {
            let same_day = before
                .last_review
                .is_some_and(|last| whole_days_between(last, now) < 1);
            let recall = if same_day {
                Recall::SameDay
            } else {
                Recall::After {
                    retrievability: self.retrievability(before, now),
                }
            };
            let current = MemoryState {
                stability: before.stability,
                difficulty: before.difficulty,
            };
            let next = self.model.next(Some(current), rating, recall);
            after.stability = next.stability;
            after.difficulty = next.difficulty;
        }

        let interval = match after.state {
            CardState::Learning | CardState::Relearning => {
                let steps = if after.state == CardState::Learning {
                    &self.config.learning_steps_minutes
                } else {
                    &self.config.relearning_steps_minutes
                };
                let past_steps = after.step >= steps.len() && rating != Rating::Again;
                let stepped = if past_steps {
                    None
                } else {
                    step_interval(steps, &mut after.step, rating)
                };
                if let Some(seconds) = stepped {
                    seconds
                } else {
                    after.state = CardState::Review;
                    after.step = 0;
                    self.review_interval(after.stability)
                }
            }
            CardState::Review | CardState::New => {
                if rating == Rating::Again {
                    after.lapses = before.lapses + 1;
                    if let Some(first) = self.config.relearning_steps_minutes.first() {
                        after.state = CardState::Relearning;
                        after.step = 0;
                        minutes_to_seconds(*first)
                    } else {
                        self.review_interval(after.stability)
                    }
                } else {
                    after.state = CardState::Review;
                    after.step = 0;
                    self.review_interval(after.stability)
                }
            }
        };
        after.due = Some(now + interval);
        Ok(after)
    }

    pub fn intervals(&self, before: &Memory, now: i64) -> Result<[i64; 4], SchedulerError> {
        let mut out = [0; 4];
        for (slot, rating) in out.iter_mut().zip(Rating::ALL) {
            let after = self.review(before, rating, now)?;
            *slot = after.due.unwrap_or(now) - now;
        }
        Ok(out)
    }
}
