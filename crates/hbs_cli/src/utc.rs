//! `started_utc` of a run: the time the run folder is made, in UTC, as `YYYYMMDDThhmmssZ`
//! (`hbs_cli.md` 6.1, step 7; `hbs_run_store.md` 3).

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: i128 = 86_400;

/// The time now as `started_utc`.
pub(crate) fn now() -> String {
    started_utc(SystemTime::now())
}

/// `time` in UTC as `YYYYMMDDThhmmssZ`, the second rounded down. A year outside 0 to 9999 does
/// not fit the form; the run store refuses that name (`InvalidName`) and the host says so.
pub(crate) fn started_utc(time: SystemTime) -> String {
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i128::from(after.as_secs()),
        Err(before) => {
            let before = before.duration();
            -i128::from(before.as_secs()) - i128::from(before.subsec_nanos() > 0)
        }
    };
    let days = seconds.div_euclid(SECONDS_PER_DAY);
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil(days);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60
    )
}

/// The proleptic Gregorian date of day `days` after 1970-01-01, by the arithmetic of 400-year
/// eras that start on March 1 (the "civil from days" method H. Hinnant describes; written here
/// from the method, no code copied).
fn civil(days: i128) -> (i128, i128, i128) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i128::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    //! Hand values (computed with another tool from the seconds since 1970): the epoch, a leap
    //! day, the end of a century year, a second before the epoch, and a time of this year. The
    //! slips these catch: a month or day off by one, a leap year rule, a rounding of time before
    //! the epoch, and the field order.

    use std::time::{Duration, UNIX_EPOCH};

    use super::started_utc;

    #[test]
    fn the_seconds_since_1970_become_the_utc_text() {
        let after = |seconds: u64| UNIX_EPOCH + Duration::from_secs(seconds);
        assert_eq!(started_utc(UNIX_EPOCH), "19700101T000000Z");
        assert_eq!(started_utc(after(951_782_400)), "20000229T000000Z");
        assert_eq!(started_utc(after(4_102_444_799)), "20991231T235959Z");
        assert_eq!(started_utc(after(1_795_136_523)), "20261120T010203Z");
        assert_eq!(
            started_utc(after(1_795_136_523) + Duration::from_millis(999)),
            "20261120T010203Z"
        );
        assert_eq!(started_utc(after(253_402_300_799)), "99991231T235959Z");
    }

    #[test]
    fn a_time_before_1970_is_rounded_down_to_its_second() {
        assert_eq!(
            started_utc(UNIX_EPOCH - Duration::from_secs(1)),
            "19691231T235959Z"
        );
        assert_eq!(
            started_utc(UNIX_EPOCH - Duration::from_millis(1)),
            "19691231T235959Z"
        );
    }
}
