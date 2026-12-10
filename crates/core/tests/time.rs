use cadence_core::time::{
    Date, Instant, MINUTES_PER_DAY, Minutes, Seconds, TimePoint, format_time_of_day,
    parse_time_of_day, time_of_day,
};

#[test]
fn time_of_day_parses_hh_mm() {
    assert_eq!(parse_time_of_day("08:30"), Some(time_of_day(8, 30)));
    assert_eq!(parse_time_of_day("00:00"), Some(Minutes::ZERO));
    assert_eq!(parse_time_of_day("23:59"), Some(Minutes::new(1439)));
}

#[test]
fn time_of_day_rejects_anything_but_a_24_hour_hh_mm() {
    for text in [
        "24:00", "08:60", "8:30", "08-30", "ab:cd", "", "08:300", "+8:30",
    ] {
        assert_eq!(parse_time_of_day(text), None, "{text}");
    }
}

#[test]
fn time_of_day_formats_hh_mm() {
    assert_eq!(format_time_of_day(time_of_day(8, 30)), "08:30");
    assert_eq!(format_time_of_day(Minutes::ZERO), "00:00");
    assert_eq!(format_time_of_day(Minutes::new(1439)), "23:59");
}

#[test]
fn valid_times_of_day_lie_within_one_day() {
    assert!(Minutes::ZERO.is_valid_time_of_day());
    assert!(Minutes::new(1439).is_valid_time_of_day());
    assert!(!MINUTES_PER_DAY.is_valid_time_of_day());
    assert!(!Minutes::new(-1).is_valid_time_of_day());
}

#[test]
fn time_points_convert_to_instants_and_back() {
    let point = TimePoint::new(Date::constant(2026, 3, 1), time_of_day(21, 15));
    let instant = point.instant();

    assert_eq!(instant.time_point(), point);
    assert_eq!((instant + Seconds::new(59)).time_point(), point);
    assert_eq!(
        (instant + Seconds::new(60)).time_point().minute_of_day,
        time_of_day(21, 16)
    );
    assert!(point < TimePoint::new(point.date, time_of_day(21, 16)));
}

#[test]
fn instants_know_their_date_and_second_of_day() {
    let date = Date::constant(2026, 12, 31);
    let instant = Instant::start_of_day(date) + Seconds::new(23 * 3600 + 59 * 60 + 30);

    assert_eq!(instant.date(), date);
    assert_eq!(instant.second_of_day(), Seconds::new(86_370));
    assert_eq!(instant.minute_of_day(), time_of_day(23, 59));
    assert_eq!(
        (instant + Seconds::new(30)).date(),
        Date::constant(2027, 1, 1)
    );
}

#[test]
fn instants_before_the_epoch_floor_to_their_day() {
    let date = Date::constant(1969, 7, 20);
    let instant = Instant::start_of_day(date) + Minutes::new(20 * 60 + 17);

    assert_eq!(instant.date(), date);
    assert_eq!(instant.minute_of_day(), time_of_day(20, 17));
}

#[test]
fn instant_arithmetic_works_in_seconds_and_minutes() {
    let start = TimePoint::new(Date::constant(2026, 9, 22), time_of_day(9, 0)).instant();
    let later = start + Minutes::new(25);

    assert_eq!(later - start, Seconds::new(25 * 60));
    assert_eq!(later - Minutes::new(25), start);
    assert_eq!(Seconds::from(Minutes::new(2)), Seconds::new(120));
}
