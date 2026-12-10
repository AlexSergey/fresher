//! The dates of a property list, as whole seconds since the Unix epoch.

use crate::Timestamp;

const SECS_PER_DAY: u64 = 86_400;
/// The seconds from the Unix epoch to 2001-01-01T00:00:00Z, where a binary date counts from.
const BINARY_EPOCH: f64 = 978_307_200.0;
/// 2^64, written as the shortest literal of its `f64`: the first number of seconds a [`Timestamp`] cannot hold.
const PAST_TIMESTAMP: f64 = 18_446_744_073_709_552_000.0;
/// The days from 0000-03-01 to 1970-01-01 in the proleptic Gregorian calendar.
const EPOCH_DAYS: u64 = 719_468;

/// The date of an XML `<date>`: only `YYYY-MM-DDTHH:MM:SSZ`, not before 1970.
pub(super) fn from_xml(text: &str) -> Option<Timestamp> {
    let bytes = <[u8; 20]>::try_from(text.as_bytes()).ok()?;
    let [y1, y2, y3, y4, b'-', mo1, mo2, b'-', d1, d2, b'T', h1, h2, b':', mi1, mi2, b':', s1, s2, b'Z'] = bytes else {
        return None;
    };
    let year = number(&[y1, y2, y3, y4])?;
    let month = number(&[mo1, mo2])?;
    let day = number(&[d1, d2])?;
    let (hour, minute, second) = (number(&[h1, h2])?, number(&[mi1, mi2])?, number(&[s1, s2])?);
    let valid = year >= 1970
        && (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60;
    valid.then(|| {
        let days = days_since_epoch(year, month, day);
        Timestamp::from_secs(days * SECS_PER_DAY + hour * 3_600 + minute * 60 + second)
    })
}

/// The date of a binary date object: seconds since 2001-01-01T00:00:00Z, taken only when finite and not before 1970.
pub(super) fn from_binary(seconds: f64) -> Option<Timestamp> {
    let since_epoch = (seconds + BINARY_EPOCH).floor();
    if !since_epoch.is_finite() || !(0.0..PAST_TIMESTAMP).contains(&since_epoch) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number checked to lie in the range of u64"
    )]
    let secs = since_epoch as u64;
    Some(Timestamp::from_secs(secs))
}

/// The value of ASCII decimal digits; `None` when one is not a digit.
fn number(digits: &[u8]) -> Option<u64> {
    digits.iter().try_fold(0_u64, |value, &digit| digit.is_ascii_digit().then(|| value * 10 + u64::from(digit - b'0')))
}

fn days_in_month(year: u64, month: u64) -> u64 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// The days from 1970-01-01 to a valid date at or after it. The year is counted from March, so the leap day ends it:
/// a year of 400 years has 146 097 days, and the days before a month (from March) are `(153 * month + 2) / 5`.
fn days_since_epoch(year: u64, month: u64, day: u64) -> u64 {
    let (year, month_from_march) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let (era, year_of_era) = (year / 400, year % 400);
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - EPOCH_DAYS
}
