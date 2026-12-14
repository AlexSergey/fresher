//! A timestamp written in UTC, `2026-12-11T14:03:05Z`.

use fresher_core::Timestamp;

const SECS_PER_DAY: u64 = 86_400;
/// The Gregorian calendar repeats every 400 years, which are this many days.
const DAYS_PER_400_YEARS: u64 = 146_097;
const MONTH_DAYS: [u64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// `at` as `YYYY-MM-DDTHH:MM:SSZ`.
pub(crate) fn utc(at: Timestamp) -> String {
    let secs = at.secs();
    let (year, month, day) = utc_date(at);
    let time = secs % SECS_PER_DAY;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", time / 3_600, time % 3_600 / 60, time % 60)
}

/// The year, the month and the day (both from 1) of `at`, in UTC.
pub fn utc_date(at: Timestamp) -> (u64, u64, u64) {
    let days = at.secs() / SECS_PER_DAY;
    let mut year = 1970 + days / DAYS_PER_400_YEARS * 400;
    let mut days = days % DAYS_PER_400_YEARS;
    while days >= year_days(year) {
        days -= year_days(year);
        year += 1;
    }
    let mut month = 1;
    for length in MONTH_DAYS {
        let length = if month == 2 && is_leap(year) { length + 1 } else { length };
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    (year, month, days + 1)
}

const fn is_leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

const fn year_days(year: u64) -> u64 {
    if is_leap(year) { 366 } else { 365 }
}

/// `at` as `YYYY-MM-DD`.
pub(crate) fn day(at: Timestamp) -> String {
    let (year, month, day) = utc_date(at);
    format!("{year:04}-{month:02}-{day:02}")
}

/// `at` as `HH:MM`, UTC.
pub(crate) fn hour_minute(at: Timestamp) -> String {
    let time = at.secs() % SECS_PER_DAY;
    format!("{:02}:{:02}", time / 3_600, time % 3_600 / 60)
}
