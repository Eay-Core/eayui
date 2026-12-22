//! Pure-Rust calendar date math, Jalali/Gregorian conversion, formatting, and
//! natural-language date parsing.

const MIN_DATE_YEAR: i32 = 1900;
const MAX_DATE_YEAR: i32 = 2100;
const JALALI_LEAP_REMS: [i64; 8] = [1, 5, 9, 13, 17, 22, 26, 30];

/// Returns the display name for `month` (`1..=12`).
#[must_use]
pub const fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Month",
    }
}

/// Returns the 3-letter abbreviation for `month` (`1..=12`).
#[must_use]
pub const fn month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "Mon",
    }
}

/// Returns the number of days in Gregorian `(year, month)`.
#[must_use]
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns the day-of-week index (`0 = Sunday ..= 6 = Saturday`) for Gregorian `(year, month, day)`.
#[must_use]
pub const fn weekday_of_day(year: i32, month: u32, day: u32) -> usize {
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let dim = days_in_month(year, m);
    let d = if day < 1 {
        1
    } else if day > dim {
        dim
    } else {
        day
    };
    // 1970-01-01 was Thursday (4).
    (days_from_civil(year as i64, m, d) + 4).rem_euclid(7) as usize
}

/// Returns the Jalali / Persian calendar month name (`1..=12`, ASCII transliterated).
#[must_use]
pub const fn persian_month_name(month: u32) -> &'static str {
    match month {
        1 => "Farvardin",
        2 => "Ordibehesht",
        3 => "Khordad",
        4 => "Tir",
        5 => "Mordad",
        6 => "Shahrivar",
        7 => "Mehr",
        8 => "Aban",
        9 => "Azar",
        10 => "Dey",
        11 => "Bahman",
        12 => "Esfand",
        _ => "Month",
    }
}

/// Returns `true` when Jalali / Persian `year` is a leap year (30 days in Esfand).
///
/// Uses the official 33-year Solar Hijri leap cycle (`rem ∈ {1, 5, 9, 13, 17, 22, 26, 30}`),
/// which matches the Iranian astronomical calendar across Jalali years `1244..=1530`
/// (Gregorian `1865..=2151`).
#[must_use]
pub const fn is_persian_leap_year(year: i32) -> bool {
    matches!(year.rem_euclid(33), 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30)
}

/// Returns the number of days in a Jalali / Persian `(year, month)`.
#[must_use]
pub const fn persian_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1..=6 => 31,
        7..=11 => 30,
        12 => {
            if is_persian_leap_year(year) {
                30
            } else {
                29
            }
        }
        _ => 30,
    }
}

const fn jalali_days_before_year(jy: i64) -> i64 {
    let y = jy - 1;
    let cycles = y.div_euclid(33);
    let rem = y.rem_euclid(33);
    let mut leaps_in_rem = 0i64;
    let mut i = 0;
    while i < JALALI_LEAP_REMS.len() {
        if JALALI_LEAP_REMS[i] <= rem {
            leaps_in_rem += 1;
        }
        i += 1;
    }
    y * 365 + cycles * 8 + leaps_in_rem
}

/// Days offset aligning `1 Farvardin 1403` with `2024-03-20`.
const JALALI_EPOCH_DAYS: i64 = days_from_civil(2024, 3, 20) - jalali_days_before_year(1403);

/// Converts a Jalali / Persian date `(year, month, day)` to its Gregorian `(year, month, day)`.
///
/// Exact across the 33-year Solar Hijri cycle range `1244..=1530` (Gregorian `1865..=2151`).
#[must_use]
pub const fn jalali_to_gregorian(year: i32, month: u32, day: u32) -> (i32, u32, u32) {
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let dim = persian_days_in_month(year, m);
    let d = if day < 1 {
        1
    } else if day > dim {
        dim
    } else {
        day
    };
    let doy = if m <= 6 {
        (m - 1) * 31
    } else {
        186 + (m - 7) * 30
    } + (d - 1);
    let days = JALALI_EPOCH_DAYS + jalali_days_before_year(year as i64) + doy as i64;
    civil_from_days(days)
}

/// Converts a Gregorian date `(year, month, day)` to its Jalali / Persian `(year, month, day)`.
///
/// Exact across Gregorian years `1865..=2151` (Jalali `1244..=1530`).
#[must_use]
pub const fn gregorian_to_jalali(year: i32, month: u32, day: u32) -> (i32, u32, u32) {
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let dim = days_in_month(year, m);
    let d = if day < 1 {
        1
    } else if day > dim {
        dim
    } else {
        day
    };
    let rel = days_from_civil(year as i64, m, d) - JALALI_EPOCH_DAYS;
    let mut jy = (rel * 33).div_euclid(12_053) + 1;
    while jalali_days_before_year(jy) > rel {
        jy -= 1;
    }
    while jalali_days_before_year(jy + 1) <= rel {
        jy += 1;
    }
    let doy = (rel - jalali_days_before_year(jy)) as u32;
    let (jm, jd) = if doy < 186 {
        (doy / 31 + 1, doy % 31 + 1)
    } else {
        ((doy - 186) / 30 + 7, (doy - 186) % 30 + 1)
    };
    (jy as i32, jm, jd)
}

/// Returns the Persian week column index (`0 = Shanbeh/Saturday ..= 6 = Jomeh/Friday`)
/// for Jalali `(year, month, day)` via exact Jalali-to-Gregorian conversion.
#[must_use]
pub const fn persian_weekday_of_day(year: i32, month: u32, day: u32) -> usize {
    let (gy, gm, gd) = jalali_to_gregorian(year, month, day);
    (weekday_of_day(gy, gm, gd) + 1) % 7
}

/// Computes the 1-based week-of-year number (`1..=53`) for Gregorian `(year, month, day)`.
#[must_use]
pub fn week_of_year(year: i32, month: u32, day: u32) -> u32 {
    let mut doy = 0u32;
    for m in 1..month.clamp(1, 12) {
        doy += days_in_month(year, m);
    }
    doy += day.clamp(1, days_in_month(year, month));
    let jan1_wd = weekday_of_day(year, 1, 1) as u32;
    ((doy + jan1_wd).saturating_sub(1) / 7) + 1
}

/// Computes the 1-based week-of-year number (`1..=53`) for Jalali / Persian `(year, month, day)`.
#[must_use]
pub fn persian_week_of_year(year: i32, month: u32, day: u32) -> u32 {
    let mut doy = 0u32;
    for m in 1..month.clamp(1, 12) {
        doy += persian_days_in_month(year, m);
    }
    doy += day.clamp(1, persian_days_in_month(year, month));
    let far1_wd = persian_weekday_of_day(year, 1, 1) as u32;
    ((doy + far1_wd).saturating_sub(1) / 7) + 1
}

/// Converts Gregorian `(year, month, day)` to signed days since `1970-01-01` in O(1).
const fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

/// Converts signed days since `1970-01-01` to Gregorian `(year, month, day)` in O(1).
const fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

/// Adds signed `delta_days` to Gregorian `(year, month, day)` in O(1) constant time.
#[must_use]
pub fn add_days(year: i32, month: u32, day: u32, delta_days: i32) -> (i32, u32, u32) {
    let m = month.clamp(1, 12);
    let d = day.clamp(1, days_in_month(year, m));
    let base = days_from_civil(i64::from(year), m, d);
    let target = base.saturating_add(i64::from(delta_days));
    civil_from_days(target)
}

fn checked_date_in_range(y: i32, m: u32, d: u32) -> Option<(i32, u32, u32)> {
    if !(MIN_DATE_YEAR..=MAX_DATE_YEAR).contains(&y) || !(1..=12).contains(&m) {
        return None;
    }
    let dim = days_in_month(y, m);
    (1..=dim).contains(&d).then_some((y, m, d))
}

fn checked_add_days(y: i32, m: u32, d: u32, delta: i64) -> Option<(i32, u32, u32)> {
    let (y, m, d) = checked_date_in_range(y, m, d)?;
    let base = days_from_civil(i64::from(y), m, d);
    let target = base.checked_add(delta)?;
    let min_days = days_from_civil(i64::from(MIN_DATE_YEAR), 1, 1);
    let max_days = days_from_civil(i64::from(MAX_DATE_YEAR), 12, 31);
    if !(min_days..=max_days).contains(&target) {
        return None;
    }
    let (ny, nm, nd) = civil_from_days(target);
    checked_date_in_range(ny, nm, nd)
}

fn checked_add_months(y: i32, m: u32, d: u32, delta_months: i64) -> Option<(i32, u32, u32)> {
    let (y, m, d) = checked_date_in_range(y, m, d)?;
    let total = i64::from(y)
        .checked_mul(12)?
        .checked_add(i64::from(m - 1))?
        .checked_add(delta_months)?;
    let ny = i32::try_from(total.div_euclid(12)).ok()?;
    let nm = (total.rem_euclid(12) + 1) as u32;
    if !(MIN_DATE_YEAR..=MAX_DATE_YEAR).contains(&ny) {
        return None;
    }
    Some((ny, nm, d.min(days_in_month(ny, nm))))
}

/// Returns the full English weekday name for `0 = Sunday ..= 6 = Saturday`.
#[must_use]
pub(crate) const fn weekday_name(weekday: usize) -> &'static str {
    match weekday {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        _ => "Day",
    }
}

/// Formats `(year, month, day)` with weekday for accessibility (e.g. `"Thursday, December 17, 2026"`).
#[must_use]
pub(crate) fn format_full_date(year: i32, month: u32, day: u32) -> String {
    let wd = weekday_name(weekday_of_day(year, month, day));
    format!("{wd}, {} {day}, {year}", month_name(month))
}

/// Formats `(year, month, day)` as a human-readable date string (e.g. `"June 13, 2026"`).
#[must_use]
pub fn format_date(year: i32, month: u32, day: u32) -> String {
    format!("{} {}, {}", month_name(month), day, year)
}

/// Formats `(year, month, day)` with a 3-letter month (e.g. `"Jun 13, 2026"`).
#[must_use]
pub fn format_date_short(year: i32, month: u32, day: u32) -> String {
    format!("{} {}, {}", month_short(month), day, year)
}

/// Formats `(year, month, day)` as an ISO-8601 date string (`"2026-06-13"`).
#[must_use]
pub fn format_iso_date(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

fn parse_month_token(tok: &str) -> Option<u32> {
    match tok {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

fn parse_weekday_token(tok: &str) -> Option<usize> {
    match tok {
        "sun" | "sunday" => Some(0),
        "mon" | "monday" => Some(1),
        "tue" | "tues" | "tuesday" => Some(2),
        "wed" | "wednesday" => Some(3),
        "thu" | "thur" | "thurs" | "thursday" => Some(4),
        "fri" | "friday" => Some(5),
        "sat" | "saturday" => Some(6),
        _ => None,
    }
}

fn parse_qty_token(tok: &str) -> Option<i64> {
    match tok {
        "a" | "an" | "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        other => other.parse::<i64>().ok(),
    }
}

fn strip_ordinal(tok: &str) -> &str {
    tok.trim_end_matches("st")
        .trim_end_matches("nd")
        .trim_end_matches("rd")
        .trim_end_matches("th")
}

/// Parses ISO dates (`"2026-07-04"`), slash dates (`"12/31/2025"`), month-day or
/// day-month strings (`"June 13, 2026"`, `"Dec 25"`, `"5 march"`), weekdays
/// (`"friday"`, `"next monday"`, `"last friday"`), and relative phrases
/// (`"tomorrow"`, `"in 2 days"`, `"in 5 years"`, `"3 weeks ago"`) relative to
/// `(ref_year, ref_month, ref_day)`.
///
/// Always returns `None` for out-of-range dates outside `1900..=2100` and never
/// panics on arbitrary or extreme numeric input.
#[must_use]
pub fn parse_natural_date(
    input: &str,
    ref_year: i32,
    ref_month: u32,
    ref_day: u32,
) -> Option<(i32, u32, u32)> {
    let clean = input.trim().to_ascii_lowercase();
    if clean.is_empty() {
        return None;
    }

    if let Some((ys, rest)) = clean.split_once('-')
        && let Some((ms, ds)) = rest.split_once('-')
        && let (Ok(y), Ok(m), Ok(d)) = (
            ys.trim().parse::<i32>(),
            ms.trim().parse::<u32>(),
            ds.trim().parse::<u32>(),
        )
        && let Some(date) = checked_date_in_range(y, m, d)
    {
        return Some(date);
    }

    if let Some((ms, rest)) = clean.split_once('/')
        && let Some((ds, ys)) = rest.split_once('/')
        && let (Ok(m), Ok(d), Ok(y)) = (
            ms.trim().parse::<u32>(),
            ds.trim().parse::<u32>(),
            ys.trim().parse::<i32>(),
        )
        && let Some(date) = checked_date_in_range(y, m, d)
    {
        return Some(date);
    }

    match clean.as_str() {
        "today" | "now" => return checked_date_in_range(ref_year, ref_month, ref_day),
        "tomorrow" | "tmrw" => return checked_add_days(ref_year, ref_month, ref_day, 1),
        "yesterday" => return checked_add_days(ref_year, ref_month, ref_day, -1),
        "next week" => return checked_add_days(ref_year, ref_month, ref_day, 7),
        "last week" => return checked_add_days(ref_year, ref_month, ref_day, -7),
        "next month" => return checked_add_months(ref_year, ref_month, ref_day, 1),
        "last month" => return checked_add_months(ref_year, ref_month, ref_day, -1),
        "next year" => return checked_add_months(ref_year, ref_month, ref_day, 12),
        "last year" => return checked_add_months(ref_year, ref_month, ref_day, -12),
        _ => {}
    }

    let tokens: Vec<&str> = clean
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.first().copied() == Some("in")
        && tokens.len() >= 3
        && let Some(qty) = parse_qty_token(tokens[1])
        && qty >= 0
    {
        let unit = tokens[2];
        if unit.starts_with("day") {
            return checked_add_days(ref_year, ref_month, ref_day, qty);
        }
        if unit.starts_with("week") {
            return checked_add_days(ref_year, ref_month, ref_day, qty.checked_mul(7)?);
        }
        if unit.starts_with("month") {
            return checked_add_months(ref_year, ref_month, ref_day, qty);
        }
        if unit.starts_with("year") {
            return checked_add_months(ref_year, ref_month, ref_day, qty.checked_mul(12)?);
        }
    }

    if tokens.len() == 3
        && tokens[2] == "ago"
        && let Some(qty) = parse_qty_token(tokens[0])
        && qty >= 0
    {
        let neg = qty.checked_neg()?;
        let unit = tokens[1];
        if unit.starts_with("day") {
            return checked_add_days(ref_year, ref_month, ref_day, neg);
        }
        if unit.starts_with("week") {
            return checked_add_days(ref_year, ref_month, ref_day, neg.checked_mul(7)?);
        }
        if unit.starts_with("month") {
            return checked_add_months(ref_year, ref_month, ref_day, neg);
        }
        if unit.starts_with("year") {
            return checked_add_months(ref_year, ref_month, ref_day, neg.checked_mul(12)?);
        }
    }

    if tokens.len() == 1
        && let Some(target_wd) = parse_weekday_token(tokens[0])
    {
        let (y, m, d) = checked_date_in_range(ref_year, ref_month, ref_day)?;
        let cur_wd = weekday_of_day(y, m, d);
        let mut diff = (target_wd as i64) - (cur_wd as i64);
        if diff <= 0 {
            diff += 7;
        }
        return checked_add_days(y, m, d, diff);
    }

    if tokens.len() == 2
        && let Some(target_wd) = parse_weekday_token(tokens[1])
    {
        let (y, m, d) = checked_date_in_range(ref_year, ref_month, ref_day)?;
        let cur_wd = weekday_of_day(y, m, d);
        if tokens[0] == "next" {
            let mut diff = (target_wd as i64) - (cur_wd as i64);
            if diff <= 0 {
                diff += 7;
            }
            return checked_add_days(y, m, d, diff);
        }
        if tokens[0] == "last" {
            let mut diff = (target_wd as i64) - (cur_wd as i64);
            if diff >= 0 {
                diff -= 7;
            }
            return checked_add_days(y, m, d, diff);
        }
    }

    if tokens.len() >= 2
        && let Some(m) = parse_month_token(tokens[0])
        && let Ok(d) = strip_ordinal(tokens[1]).parse::<u32>()
    {
        let y = match tokens.get(2) {
            Some(ys) => ys.parse::<i32>().ok()?,
            None => ref_year,
        };
        return checked_date_in_range(y, m, d);
    }

    if tokens.len() >= 2
        && let Ok(d) = strip_ordinal(tokens[0]).parse::<u32>()
        && let Some(m) = parse_month_token(tokens[1])
    {
        let y = match tokens.get(2) {
            Some(ys) => ys.parse::<i32>().ok()?,
            None => ref_year,
        };
        return checked_date_in_range(y, m, d);
    }

    None
}

#[cfg(test)]
#[path = "date_math_tests.rs"]
mod tests;
