use cadence_module_terminal::{Activity, ActivityState};

#[test]
fn sustained_output_counts_as_work_and_quiet_after_it_as_finished() {
    let mut activity = Activity::new(0);
    assert_eq!(activity.state(), ActivityState::Idle);
    activity.output(10_000);
    activity.output(10_500);
    assert_eq!(activity.state(), ActivityState::Idle);
    activity.output(11_600);
    assert_eq!(activity.state(), ActivityState::Working);
    assert_eq!(activity.since(), 11_600);
    assert!(!activity.tick(13_000));
    assert!(activity.tick(14_700));
    assert_eq!(activity.state(), ActivityState::Finished);
    activity.input(20_000);
    assert_eq!(activity.state(), ActivityState::Idle);
}

#[test]
fn the_echo_of_typing_is_not_work() {
    let mut activity = Activity::new(0);
    let mut time = 1_000;
    while time < 6_000 {
        activity.input(time);
        activity.output(time + 50);
        time += 500;
    }
    assert_eq!(activity.state(), ActivityState::Idle);
}

#[test]
fn a_long_pause_starts_a_new_burst() {
    let mut activity = Activity::new(0);
    activity.output(1_000);
    activity.output(5_000);
    activity.output(5_500);
    assert_eq!(activity.state(), ActivityState::Idle);
}

#[test]
fn an_exit_is_final() {
    let mut activity = Activity::new(0);
    activity.exited(1_000);
    assert_eq!(activity.state(), ActivityState::Finished);
    activity.output(3_000);
    activity.output(6_000);
    activity.input(7_000);
    assert!(!activity.tick(20_000));
    assert_eq!(activity.state(), ActivityState::Finished);
    assert_eq!(activity.since(), 1_000);
}
