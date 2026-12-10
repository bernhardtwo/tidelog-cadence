#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use cadence_module_study::fsrs::{
    CardState, Config, DEFAULT_MAXIMUM_INTERVAL_DAYS, DEFAULT_WEIGHTS, FSRS_VERSION, Memory,
    MemoryModel, MemoryState, Rating, Recall, SECONDS_PER_DAY, Scheduler, SchedulerError,
};

const NOW: i64 = 1_760_000_000;

fn scheduler() -> Scheduler {
    Scheduler::new(Config::default()).unwrap()
}

fn review_card(stability: f64, difficulty: f64, days_ago: i64) -> Memory {
    Memory {
        state: CardState::Review,
        stability,
        difficulty,
        last_review: Some(NOW - days_ago * SECONDS_PER_DAY),
        due: Some(NOW),
        reps: 3,
        ..Memory::default()
    }
}

#[test]
fn the_constants_are_fsrs_5() {
    assert_eq!(FSRS_VERSION, "FSRS-5");
    assert_eq!(DEFAULT_WEIGHTS.len(), 19);
    assert!((DEFAULT_WEIGHTS[0] - 0.402_55).abs() < f64::EPSILON);
    assert!((DEFAULT_WEIGHTS[18] - 0.6621).abs() < f64::EPSILON);
    assert!(matches!(
        Scheduler::new(Config {
            weights: vec![0.5; 20],
            ..Config::default()
        }),
        Err(SchedulerError::Weights(20))
    ));
}

#[test]
fn a_new_card_walks_the_learning_steps_and_the_intervals_are_ordered() {
    let s = scheduler();
    let fresh = Memory::default();
    let intervals = s.intervals(&fresh, NOW).unwrap();
    assert_eq!(intervals[..3], [60, 330, 600]);
    assert!(intervals[3] >= SECONDS_PER_DAY);
    assert!(intervals.windows(2).all(|pair| pair[0] < pair[1]));

    let good = s.review(&fresh, Rating::Good, NOW).unwrap();
    assert_eq!(good.state, CardState::Learning);
    assert_eq!(good.step, 1);
    assert!((good.stability - DEFAULT_WEIGHTS[2]).abs() < f64::EPSILON);
    assert_eq!(good.reps, 1);
    assert_eq!(good.due, Some(NOW + 600));

    let graduated = s.review(&good, Rating::Good, NOW + 600).unwrap();
    assert_eq!(graduated.state, CardState::Review);
    assert!(graduated.stability > good.stability);
    assert!(graduated.due.unwrap() >= NOW + 600 + SECONDS_PER_DAY);

    let easy = s.review(&fresh, Rating::Easy, NOW).unwrap();
    assert_eq!(easy.state, CardState::Review);
    assert!((easy.stability - DEFAULT_WEIGHTS[3]).abs() < f64::EPSILON);
}

#[test]
fn stability_grows_on_good_and_easy_and_shrinks_on_again() {
    let s = scheduler();
    let before = review_card(10.0, 5.0, 10);
    let hard = s.review(&before, Rating::Hard, NOW).unwrap();
    let good = s.review(&before, Rating::Good, NOW).unwrap();
    let easy = s.review(&before, Rating::Easy, NOW).unwrap();
    let again = s.review(&before, Rating::Again, NOW).unwrap();

    assert!(good.stability > before.stability);
    assert!(easy.stability > good.stability);
    assert!(hard.stability < good.stability);
    assert!(again.stability < before.stability);

    assert!(good.difficulty < before.difficulty);
    assert!(again.difficulty > before.difficulty);
    assert!(easy.difficulty < good.difficulty);

    assert_eq!(again.lapses, 1);
    assert_eq!(good.lapses, 0);
    assert_eq!(good.reps, 4);
}

#[test]
fn intervals_of_a_review_card_are_ordered() {
    let s = scheduler();
    let intervals = s.intervals(&review_card(10.0, 5.0, 10), NOW).unwrap();
    assert_eq!(intervals[0], 600);
    assert!(intervals.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(intervals[1] % SECONDS_PER_DAY, 0);
}

#[test]
fn at_90_percent_retention_the_interval_equals_the_stability() {
    let s = scheduler();
    assert_eq!(s.next_interval_days(10.0), 10);
    assert_eq!(s.next_interval_days(3.4), 3);
    assert_eq!(s.next_interval_days(0.2), 1);
    assert_eq!(s.next_interval_days(1e9), DEFAULT_MAXIMUM_INTERVAL_DAYS);

    let eager = Scheduler::new(Config {
        desired_retention: 0.8,
        ..Config::default()
    })
    .unwrap();
    assert!(eager.next_interval_days(10.0) > 10);
    let strict = Scheduler::new(Config {
        desired_retention: 0.95,
        ..Config::default()
    })
    .unwrap();
    assert!(strict.next_interval_days(10.0) < 10);
}

#[test]
fn retrievability_falls_with_the_days_since_the_last_review() {
    let s = scheduler();
    assert!((s.retrievability(&review_card(10.0, 5.0, 0), NOW) - 1.0).abs() < f64::EPSILON);
    let later = s.retrievability(&review_card(10.0, 5.0, 10), NOW);
    assert!(later < 1.0);
    assert!(later > 0.85);
    assert!(s.retrievability(&Memory::default(), NOW).abs() < f64::EPSILON);
}

#[test]
fn a_lapse_goes_through_relearning_and_back_to_review() {
    let s = scheduler();
    let before = review_card(10.0, 5.0, 10);
    let lapsed = s.review(&before, Rating::Again, NOW).unwrap();
    assert_eq!(lapsed.state, CardState::Relearning);
    assert_eq!(lapsed.step, 0);
    assert_eq!(lapsed.due, Some(NOW + 600));

    let recovered = s.review(&lapsed, Rating::Good, NOW + 600).unwrap();
    assert_eq!(recovered.state, CardState::Review);
    assert!(recovered.stability > lapsed.stability);
    assert!(recovered.due.unwrap() >= NOW + 600 + SECONDS_PER_DAY);

    let stuck = s.review(&lapsed, Rating::Again, NOW + 600).unwrap();
    assert_eq!(stuck.state, CardState::Relearning);
    assert_eq!(stuck.due, Some(NOW + 600 + 600));
    assert_eq!(stuck.lapses, 1);
}

#[test]
fn the_scheduler_is_pure() {
    let s = scheduler();
    let before = review_card(4.0, 7.0, 5);
    assert_eq!(
        s.review(&before, Rating::Good, NOW).unwrap(),
        s.review(&before, Rating::Good, NOW).unwrap()
    );
}

#[test]
fn hard_the_same_day_may_shrink_stability_as_fsrs_5_does() {
    let s = scheduler();
    let hard = s
        .review(&review_card(10.0, 5.0, 0), Rating::Hard, NOW)
        .unwrap();
    assert!(hard.stability < 10.0);
}

#[test]
fn a_review_before_the_last_one_is_refused() {
    let s = scheduler();
    let before = review_card(10.0, 5.0, 0);
    assert!(matches!(
        s.review(&before, Rating::Good, NOW - 1),
        Err(SchedulerError::TimeWentBack { now, last }) if now == NOW - 1 && last == NOW
    ));
}

#[test]
fn ratings_come_from_grades_one_to_four() {
    assert_eq!(Rating::from_grade(1), Some(Rating::Again));
    assert_eq!(Rating::from_grade(4), Some(Rating::Easy));
    assert_eq!(Rating::from_grade(0), None);
    assert_eq!(Rating::from_grade(5), None);
    assert_eq!(Rating::Good.grade(), 3);
}

struct Fixed;

impl MemoryModel for Fixed {
    fn next(&self, _before: Option<MemoryState>, _rating: Rating, _recall: Recall) -> MemoryState {
        MemoryState {
            stability: 4.0,
            difficulty: 5.0,
        }
    }

    fn interval_days(&self, stability: f64, _desired_retention: f64) -> f64 {
        stability * 2.0
    }

    fn retrievability(&self, _stability: f64, _elapsed_days: u32) -> f64 {
        0.5
    }
}

#[test]
fn another_memory_model_plugs_in_behind_the_trait() {
    let s = Scheduler::with_model(Fixed, Config::default());
    let after = s
        .review(&review_card(10.0, 5.0, 3), Rating::Good, NOW)
        .unwrap();
    assert_eq!(after.due, Some(NOW + 8 * SECONDS_PER_DAY));
    assert!((s.retrievability(&after, NOW) - 0.5).abs() < f64::EPSILON);
}

#[test]
fn card_states_round_trip_through_their_names() {
    for state in [
        CardState::New,
        CardState::Learning,
        CardState::Review,
        CardState::Relearning,
    ] {
        assert_eq!(CardState::parse(state.name()), Some(state));
    }
    assert_eq!(CardState::parse("lost"), None);
}
