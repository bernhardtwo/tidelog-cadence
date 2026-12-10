use std::iter::Sum;
use std::ops::{Add, AddAssign, Sub, SubAssign};

use jiff::SignedDuration;
pub use jiff::civil::{Date, Weekday};
use serde::{Deserialize, Serialize};

const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_DAY: i64 = 86_400;
const EPOCH: Date = Date::constant(1970, 1, 1);

pub const MINUTES_PER_DAY: Minutes = Minutes(24 * 60);

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Minutes(i32);

impl Minutes {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn new(value: i32) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }

    #[must_use]
    pub const fn is_valid_time_of_day(self) -> bool {
        self.0 >= 0 && self.0 < MINUTES_PER_DAY.0
    }
}

impl Add for Minutes {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl AddAssign for Minutes {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Sub for Minutes {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl SubAssign for Minutes {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl Sum for Minutes {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Seconds(i64);

impl Seconds {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    #[must_use]
    pub fn whole_minutes(self) -> Minutes {
        let minutes = self.0.div_euclid(SECONDS_PER_MINUTE);
        Minutes(i32::try_from(minutes).unwrap_or(if minutes < 0 { i32::MIN } else { i32::MAX }))
    }
}

impl From<Minutes> for Seconds {
    fn from(minutes: Minutes) -> Self {
        Self(i64::from(minutes.0) * SECONDS_PER_MINUTE)
    }
}

impl Add for Seconds {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl AddAssign for Seconds {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Sub for Seconds {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

#[must_use]
pub const fn time_of_day(hours: i32, minutes: i32) -> Minutes {
    Minutes(hours * 60 + minutes)
}

#[must_use]
pub fn parse_time_of_day(text: &str) -> Option<Minutes> {
    let (hours, minutes) = text.split_once(':')?;
    let hours = two_digits(hours)?;
    let minutes = two_digits(minutes)?;
    (hours < 24 && minutes < 60).then(|| time_of_day(hours, minutes))
}

fn two_digits(text: &str) -> Option<i32> {
    match text.as_bytes() {
        [tens @ b'0'..=b'9', units @ b'0'..=b'9'] => {
            Some(i32::from(tens - b'0') * 10 + i32::from(units - b'0'))
        }
        _ => None,
    }
}

#[must_use]
pub fn format_time_of_day(value: Minutes) -> String {
    let total = value.get();
    format!("{:02}:{:02}", total.div_euclid(60), total.rem_euclid(60))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimePoint {
    pub date: Date,
    pub minute_of_day: Minutes,
}

impl TimePoint {
    #[must_use]
    pub const fn new(date: Date, minute_of_day: Minutes) -> Self {
        Self {
            date,
            minute_of_day,
        }
    }

    #[must_use]
    pub fn instant(self) -> Instant {
        Instant::start_of_day(self.date) + self.minute_of_day
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(i64);

impl Instant {
    #[must_use]
    pub fn start_of_day(date: Date) -> Self {
        Self(date.duration_since(EPOCH).as_secs())
    }

    #[must_use]
    pub fn date(self) -> Date {
        let days = self.0.div_euclid(SECONDS_PER_DAY);
        EPOCH.saturating_add(SignedDuration::from_secs(days * SECONDS_PER_DAY))
    }

    #[must_use]
    pub const fn second_of_day(self) -> Seconds {
        Seconds(self.0.rem_euclid(SECONDS_PER_DAY))
    }

    #[must_use]
    pub fn minute_of_day(self) -> Minutes {
        self.second_of_day().whole_minutes()
    }

    #[must_use]
    pub fn time_point(self) -> TimePoint {
        TimePoint::new(self.date(), self.minute_of_day())
    }
}

impl Add<Seconds> for Instant {
    type Output = Self;

    fn add(self, other: Seconds) -> Self {
        Self(self.0 + other.0)
    }
}

impl AddAssign<Seconds> for Instant {
    fn add_assign(&mut self, other: Seconds) {
        self.0 += other.0;
    }
}

impl Sub<Seconds> for Instant {
    type Output = Self;

    fn sub(self, other: Seconds) -> Self {
        Self(self.0 - other.0)
    }
}

impl Add<Minutes> for Instant {
    type Output = Self;

    fn add(self, other: Minutes) -> Self {
        self + Seconds::from(other)
    }
}

impl Sub<Minutes> for Instant {
    type Output = Self;

    fn sub(self, other: Minutes) -> Self {
        self - Seconds::from(other)
    }
}

impl Sub for Instant {
    type Output = Seconds;

    fn sub(self, other: Self) -> Seconds {
        Seconds(self.0 - other.0)
    }
}

pub(crate) mod clock_time {
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    use super::{Minutes, format_time_of_day, parse_time_of_day};

    pub fn serialize<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: Copy + Into<Minutes>,
        S: Serializer,
    {
        serializer.serialize_str(&format_time_of_day((*value).into()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Minutes, D::Error> {
        let text = String::deserialize(deserializer)?;
        parse_time_of_day(&text).ok_or_else(|| {
            D::Error::custom(format!(
                "expected a time formatted as HH:MM, got \"{text}\""
            ))
        })
    }

    pub mod optional {
        use serde::{Deserialize, Deserializer, Serializer};

        use super::Minutes;

        pub fn serialize<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
        where
            T: Copy + Into<Option<Minutes>>,
            S: Serializer,
        {
            match (*value).into() {
                Some(minutes) => super::serialize(&minutes, serializer),
                None => serializer.serialize_none(),
            }
        }

        pub fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<Minutes>, D::Error> {
            #[derive(Deserialize)]
            struct Wrapped(#[serde(with = "super")] Minutes);
            Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|Wrapped(minutes)| minutes))
        }
    }
}
