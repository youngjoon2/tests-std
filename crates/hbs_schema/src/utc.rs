//! The civil date and time of a UTC time counted in seconds (`ux.md` 13.2): the one place that
//! counts days, months and years. This crate reads no clock; the caller gives the seconds.

use std::fmt;

const SECONDS_PER_DAY: i128 = 86_400;

/// A date of the proleptic Gregorian calendar with a time of its day, in UTC.
///
/// `Display` is `YYYY-MM-DD hh:mm:ss`, a longer or negative year as wide as it is. A text for a
/// person has ` UTC` after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtcTime {
    pub year: i128,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl UtcTime {
    /// The time `seconds` after 1970-01-01 00:00:00 UTC, before it when negative; every count
    /// has one. By the arithmetic of 400-year eras that start on March 1 (the "civil from days"
    /// method H. Hinnant describes; written here from the method, no code copied).
    pub fn from_unix(seconds: impl Into<i128>) -> Self {
        let seconds = seconds.into();
        let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
        let shifted = seconds.div_euclid(SECONDS_PER_DAY) + 719_468;
        let era = shifted.div_euclid(146_097);
        let of_era = shifted.rem_euclid(146_097);
        let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        // Every field below the year is under 60.
        Self {
            year: year_of_era + era * 400 + i128::from(month <= 2),
            month: month as u8,
            day: day as u8,
            hour: (of_day / 3_600) as u8,
            minute: (of_day / 60 % 60) as u8,
            second: (of_day % 60) as u8,
        }
    }
}

impl fmt::Display for UtcTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        } = self;
        write!(
            f,
            "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hand values, the seconds counted by another tool. The slips: the division of a time
    /// before 1970 rounded towards it, the leap rule of the centuries, January and February of
    /// the year before, a month or a day off by one, a time of day field taken for another.
    #[test]
    fn the_seconds_since_1970_are_a_civil_date_and_time() {
        for (seconds, text) in [
            (0, "1970-01-01 00:00:00"),
            (-1, "1969-12-31 23:59:59"),
            (-86_400, "1969-12-31 00:00:00"),
            (951_782_399, "2000-02-28 23:59:59"),
            (951_782_400, "2000-02-29 00:00:00"),
            (951_868_800, "2000-03-01 00:00:00"),
            (1_709_168_523, "2024-02-29 01:02:03"),
            (4_107_542_399, "2100-02-28 23:59:59"),
            (4_107_542_400, "2100-03-01 00:00:00"),
            (253_402_300_799, "9999-12-31 23:59:59"),
            (253_402_300_800, "10000-01-01 00:00:00"),
            (-62_135_596_800, "0001-01-01 00:00:00"),
            (i64::MAX, "292277026596-12-04 15:30:07"),
            (i64::MIN, "-292277022657-01-27 08:29:52"),
        ] {
            assert_eq!(UtcTime::from_unix(seconds).to_string(), text, "{seconds}");
        }
    }

    /// The ends of the type have a date too. Catches an overflow of the count on the way.
    #[test]
    fn every_count_of_seconds_has_a_date() {
        for seconds in [i128::MIN, i128::MAX] {
            let time = UtcTime::from_unix(seconds);
            assert_eq!(time.year < 0, seconds < 0, "{time:?}");
            assert!(
                (1..=12).contains(&time.month) && (1..=31).contains(&time.day),
                "{time:?}"
            );
        }
    }
}
