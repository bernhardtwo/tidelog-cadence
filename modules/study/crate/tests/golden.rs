#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_study::fsrs::{CardState, Config, Memory, Rating, Scheduler};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Reference {
    now: i64,
    rating: u8,
    state: String,
    step: usize,
    stability: f64,
    difficulty: f64,
    interval: i64,
    reps: u32,
    lapses: u32,
}

#[derive(Debug, Default)]
struct Drift {
    steps: usize,
    states: usize,
    intervals: usize,
    stability: f64,
    difficulty: f64,
}

fn cards() -> Vec<Vec<Reference>> {
    serde_json::from_str(include_str!("fixtures/cadence_reference.json")).unwrap()
}

fn state(name: &str) -> CardState {
    CardState::parse(name).unwrap()
}

fn replay(carry_reference: bool) -> Drift {
    let scheduler = Scheduler::new(Config::default()).unwrap();
    let mut drift = Drift::default();
    for card in cards() {
        let mut memory = Memory::default();
        for expected in &card {
            let rating = Rating::from_grade(expected.rating).unwrap();
            let after = scheduler.review(&memory, rating, expected.now).unwrap();
            drift.steps += 1;
            if after.state != state(&expected.state) || after.step != expected.step {
                drift.states += 1;
            }
            assert_eq!((after.reps, after.lapses), (expected.reps, expected.lapses));
            if after.due.unwrap() - expected.now != expected.interval {
                drift.intervals += 1;
            }
            drift.stability = drift
                .stability
                .max((after.stability - expected.stability).abs() / expected.stability);
            drift.difficulty = drift
                .difficulty
                .max((after.difficulty - expected.difficulty).abs());
            memory = if carry_reference {
                Memory {
                    state: state(&expected.state),
                    stability: expected.stability,
                    difficulty: expected.difficulty,
                    due: Some(expected.now + expected.interval),
                    last_review: Some(expected.now),
                    reps: expected.reps,
                    lapses: expected.lapses,
                    step: expected.step,
                }
            } else {
                after
            };
        }
    }
    drift
}

#[test]
fn whole_histories_match_cadence() {
    let drift = replay(false);
    assert_eq!(drift.steps, 3000);
    assert_eq!(drift.states, 0);
    assert_eq!(drift.intervals, 0);
    assert!(drift.stability < 1e-12, "{drift:?}");
    assert!(drift.difficulty < 1e-12, "{drift:?}");
}

#[test]
fn single_steps_from_the_cadence_state_match_cadence() {
    let drift = replay(true);
    assert_eq!(drift.steps, 3000);
    assert_eq!(drift.states, 0);
    assert_eq!(drift.intervals, 0);
    assert!(drift.stability < 1e-12, "{drift:?}");
    assert!(drift.difficulty < 1e-12, "{drift:?}");
}
