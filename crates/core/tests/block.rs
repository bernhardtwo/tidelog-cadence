use cadence_core::block::{
    BlockKind, BlockMode, BlockTemplate, DayTemplate, PomodoroPlan, WeekTemplate,
};
use cadence_core::time::{Minutes, Weekday, time_of_day};

#[test]
fn a_weekday_without_a_template_is_a_free_day() {
    let mut week = WeekTemplate::default();
    let monday = DayTemplate {
        day_start: time_of_day(8, 30),
        ..DayTemplate::default()
    };
    *week.day_mut(Weekday::Monday) = Some(monday);

    assert!(!week.is_free_day(Weekday::Monday));
    assert!(week.is_free_day(Weekday::Saturday));
    assert!(week.is_free_day(Weekday::Sunday));
    assert_eq!(WeekTemplate::index_of(Weekday::Monday), 0);
    assert_eq!(WeekTemplate::index_of(Weekday::Sunday), 6);
    assert_eq!(
        week.day(Weekday::Monday).map(|day| day.day_start),
        Some(time_of_day(8, 30))
    );
}

#[test]
fn block_duration_resolves_from_the_explicit_value_or_the_pomodoro_count() {
    let mut block = BlockTemplate::default();
    assert_eq!(block.resolved_duration(), None);

    block.pomodoro = Some(PomodoroPlan::default());
    assert_eq!(block.resolved_duration(), None);

    block.pomodoro = Some(PomodoroPlan {
        count: Some(3),
        ..PomodoroPlan::default()
    });
    assert_eq!(block.resolved_duration(), Some(Minutes::new(85)));

    block.duration = Some(Minutes::new(100));
    assert_eq!(block.resolved_duration(), Some(Minutes::new(100)));
}

#[test]
fn templates_default_to_the_documented_values() {
    let day = DayTemplate::default();
    assert_eq!(day.day_start, time_of_day(8, 0));
    assert_eq!(day.day_cutoff, time_of_day(23, 0));
    assert_eq!(day.blocks, []);

    let block = BlockTemplate::default();
    assert_eq!(block.kind, BlockKind::Flexible);
    assert_eq!(block.mode, BlockMode::Plain);
    assert!(block.fullscreen_alarm);
    assert!(!block.pushups_on_break);

    let plan = PomodoroPlan::default();
    assert_eq!(plan.focus, Minutes::new(25));
    assert_eq!(plan.short_break, Minutes::new(5));
    assert_eq!(plan.long_break, Minutes::new(15));
    assert_eq!(plan.long_break_every, 4);
    assert_eq!(plan.count, None);
}
