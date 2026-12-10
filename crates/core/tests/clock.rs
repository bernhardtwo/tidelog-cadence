use cadence_core::clock::{Clock, ManualClock, SystemClock};
use cadence_core::time::{Date, Instant, Seconds, TimePoint, time_of_day};

#[test]
fn manual_clock_advances_on_demand_only() {
    let start = TimePoint::new(Date::constant(2026, 1, 5), time_of_day(9, 0));
    let mut clock = ManualClock::new(start.instant());

    assert_eq!(clock.now(), start.instant());
    assert_eq!(clock.now(), start.instant());
    clock.advance(Seconds::new(90));
    assert_eq!(clock.now().minute_of_day(), time_of_day(9, 1));
    clock.set(TimePoint::new(start.date, time_of_day(12, 0)).instant());
    assert_eq!(clock.now().minute_of_day(), time_of_day(12, 0));
}

#[test]
fn logic_reads_time_through_the_clock_trait() {
    fn minute_of(clock: &dyn Clock) -> i32 {
        clock.now().minute_of_day().get()
    }
    let clock =
        ManualClock::new(TimePoint::new(Date::constant(2026, 1, 5), time_of_day(10, 30)).instant());
    assert_eq!(minute_of(&clock), 630);
}

#[test]
fn system_clock_reads_the_local_wall_clock() {
    let before = jiff::ZonedDateTime::now().datetime();
    let now = SystemClock.now();
    let after = jiff::ZonedDateTime::now().datetime();

    let from = Instant::start_of_day(before.date());
    let to = Instant::start_of_day(after.date()) + Seconds::new(86_400);
    assert!(now >= from && now < to);
    assert!(now.date() == before.date() || now.date() == after.date());
}
