use cadence_core::block::{BlockTemplate, PomodoroPlan};
use cadence_core::phase::{
    PhaseKind, PhasePause, PhaseRecord, PromptAnswer, PromptRecord, close_open_phase,
    pause_open_phase, record_events, resume_open_phase, skip_open_phase,
};
use cadence_core::planner::BlockProgress;
use cadence_core::pomodoro::{PomodoroSession, PomodoroState};
use cadence_core::time::{Date, Instant, Minutes, Seconds, TimePoint, time_of_day};

const DAY: Date = Date::constant(2026, 9, 22);

fn at(hours: i32, minutes: i32) -> Instant {
    TimePoint::new(DAY, time_of_day(hours, minutes)).instant()
}

fn sod(hours: i64, minutes: i64) -> Seconds {
    Seconds::new(hours * 3600 + minutes * 60)
}

fn pomodoro_block(count: u32) -> BlockTemplate {
    BlockTemplate {
        activity_id: "work".into(),
        pomodoro: Some(PomodoroPlan {
            count: Some(count),
            ..PomodoroPlan::default()
        }),
        pushups_on_break: true,
        ..BlockTemplate::default()
    }
}

#[test]
fn finishing_by_hand_closes_the_open_phase_and_its_open_pause() {
    let mut phases = vec![
        PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), Some(sod(9, 25))),
        PhaseRecord::new(PhaseKind::ShortBreak, 0, sod(9, 25), None),
    ];
    phases[1].pauses.push(PhasePause {
        start: sod(9, 27),
        end: None,
    });

    assert!(close_open_phase(&mut phases, sod(9, 28)));
    assert_eq!(phases[0].end, Some(sod(9, 25)));
    assert_eq!(phases[1].end, Some(sod(9, 28)));
    assert_eq!(phases[1].pauses[0].end, Some(sod(9, 28)));
    assert!(!phases[1].skipped);

    assert!(!close_open_phase(&mut phases, sod(9, 30)));
    assert_eq!(phases[1].end, Some(sod(9, 28)));
    assert!(!close_open_phase(&mut [], sod(9, 30)));
}

#[test]
fn closing_never_ends_a_phase_before_it_started() {
    let mut phases = vec![PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), None)];

    assert!(close_open_phase(&mut phases, sod(8, 59)));

    assert_eq!(phases[0].end, Some(sod(9, 0)));
}

#[test]
fn the_phase_log_records_every_phase_with_its_start_and_end() {
    let block = pomodoro_block(2);
    let mut session = PomodoroSession::from_template(&block).expect("a pomodoro block");
    let mut progress = BlockProgress::default();

    let started = session.start(at(9, 0));
    record_events(&mut progress, &started, DAY, at(9, 0));
    assert_eq!(
        progress.phases,
        vec![PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), None)]
    );

    let replayed = session.tick(at(9, 40));
    record_events(&mut progress, &replayed, DAY, at(9, 40));
    let finished = session.tick(at(10, 0));
    record_events(&mut progress, &finished, DAY, at(10, 0));

    assert_eq!(session.state(), PomodoroState::Completed);
    assert_eq!(
        progress.phases,
        vec![
            PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), Some(sod(9, 25))),
            PhaseRecord::new(PhaseKind::ShortBreak, 0, sod(9, 25), Some(sod(9, 30))),
            PhaseRecord::new(PhaseKind::Focus, 1, sod(9, 30), Some(sod(9, 55))),
        ]
    );
    assert_eq!(
        progress.prompts,
        vec![PromptRecord {
            set_index: 0,
            shown: sod(9, 40),
            answer: PromptAnswer::Pending,
        }]
    );
}

#[test]
fn pauses_and_skips_land_on_the_open_phase() {
    let mut phases = vec![PhaseRecord::new(PhaseKind::Focus, 0, sod(9, 0), None)];

    assert!(pause_open_phase(&mut phases, sod(9, 5)));
    assert!(!pause_open_phase(&mut phases, sod(9, 6)));
    assert!(resume_open_phase(&mut phases, sod(9, 8)));
    assert!(!resume_open_phase(&mut phases, sod(9, 9)));
    assert_eq!(
        phases[0].pauses,
        vec![PhasePause {
            start: sod(9, 5),
            end: Some(sod(9, 8)),
        }]
    );

    assert!(skip_open_phase(&mut phases, sod(9, 10)));
    assert!(phases[0].skipped);
    assert_eq!(phases[0].end, Some(sod(9, 10)));
    assert!(!skip_open_phase(&mut phases, sod(9, 11)));
    assert!(!pause_open_phase(&mut phases, sod(9, 12)));
}

#[test]
fn a_restart_resumes_the_running_phase_from_the_log() {
    let block = pomodoro_block(4);
    let mut live = PomodoroSession::from_template(&block).expect("a pomodoro block");
    let mut progress = BlockProgress::default();

    let events = live.start(at(9, 0));
    record_events(&mut progress, &events, DAY, at(9, 0));
    let events = live.tick(at(9, 40));
    record_events(&mut progress, &events, DAY, at(9, 40));
    let events = live.pause(at(9, 45));
    record_events(&mut progress, &events, DAY, at(9, 45));
    pause_open_phase(&mut progress.phases, sod(9, 45));

    let mut restored = PomodoroSession::restore(&block, &progress.phases, DAY, None)
        .expect("a session to restore");
    assert_eq!(restored.state(), PomodoroState::Paused);
    assert_eq!(restored.active_phase(), PomodoroState::Focus);
    assert_eq!(restored.current_index(), 1);
    assert_eq!(
        restored.remaining(at(11, 0)),
        Seconds::from(Minutes::new(10))
    );
    assert_eq!(restored.remaining(at(11, 0)), live.remaining(at(11, 0)));

    resume_open_phase(&mut progress.phases, sod(11, 0));
    restored.resume(at(11, 0));
    live.resume(at(11, 0));
    assert_eq!(restored.state(), PomodoroState::Focus);
    assert_eq!(restored.remaining(at(11, 4)), live.remaining(at(11, 4)));

    let rebuilt = PomodoroSession::restore(&block, &progress.phases, DAY, None)
        .expect("a session to restore");
    assert_eq!(rebuilt.state(), PomodoroState::Focus);
    assert_eq!(rebuilt.remaining(at(11, 4)), live.remaining(at(11, 4)));
}
