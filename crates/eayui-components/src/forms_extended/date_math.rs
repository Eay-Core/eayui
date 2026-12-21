//! Pure-Rust calendar date math, formatting, and natural-language date parsing.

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

/// Returns the number of days in `(year, month)`.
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

/// Returns the day-of-week index (`0 = Sunday ..= 6 = Saturday`) for `(year, month, day)`.
#[must_use]
pub const fn weekday_of_day(year: i32, month: u32, day: u32) -> usize {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let y = if m < 3 { year - 1 } else { year };
    let val = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + day as i32) % 7;
    if val < 0 {
        (val + 7) as usize
    } else {
        val as usize
    }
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

/// Returns the number of days in a Jalali / Persian `(year, month)`.
#[must_use]
pub const fn persian_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1..=6 => 31,
        7..=11 => 30,
        12 => {
            let rem = year.rem_euclid(33);
            if matches!(rem, 1 | 5 | 9 | 13 | 17 | 22 | 26 | 30) {
                30
            } else {
                29
            }
        }
        _ => 30,
    }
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

/// Adds signed `delta_days` to `(year, month, day)` and returns the resulting `(year, month, day)`.
#[must_use]
pub fn add_days(
    mut year: i32,
    mut month: u32,
    mut day: u32,
    mut delta_days: i32,
) -> (i32, u32, u32) {
    month = month.clamp(1, 12);
    day = day.clamp(1, days_in_month(year, month));
    while delta_days > 0 {
        let dim = days_in_month(year, month);
        let rem = (dim - day) as i32;
        if delta_days <= rem {
            day += delta_days as u32;
            delta_days = 0;
        } else {
            delta_days -= rem + 1;
            day = 1;
            if month == 12 {
                month = 1;
                year += 1;
            } else {
                month += 1;
            }
        }
    }
    while delta_days < 0 {
        let step = -delta_days;
        if step < day as i32 {
            day -= step as u32;
            delta_days = 0;
        } else {
            delta_days += day as i32;
            if month == 1 {
                month = 12;
                year -= 1;
            } else {
                month -= 1;
            }
            day = days_in_month(year, month);
        }
    }
    (year, month, day)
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

/// Parses ISO dates (`"2026-07-04"`), month-day strings (`"June 13, 2026"`, `"Dec 25"`),
/// and natural-language phrases (`"tomorrow"`, `"in 2 days"`, `"next monday"`, `"next week"`)
/// relative to `(ref_year, ref_month, ref_day)`.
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
        && (1900..=2100).contains(&y)
        && (1..=12).contains(&m)
    {
        let dim = days_in_month(y, m);
        if (1..=dim).contains(&d) {
            return Some((y, m, d));
        }
    }

    match clean.as_str() {
        "today" | "now" => return Some((ref_year, ref_month, ref_day)),
        "tomorrow" | "tmrw" => return Some(add_days(ref_year, ref_month, ref_day, 1)),
        "yesterday" => return Some(add_days(ref_year, ref_month, ref_day, -1)),
        "next week" => return Some(add_days(ref_year, ref_month, ref_day, 7)),
        "last week" => return Some(add_days(ref_year, ref_month, ref_day, -7)),
        "next month" => {
            let (ny, nm) = if ref_month == 12 {
                (ref_year + 1, 1)
            } else {
                (ref_year, ref_month + 1)
            };
            return Some((ny, nm, ref_day.min(days_in_month(ny, nm))));
        }
        "next year" => {
            let ny = ref_year + 1;
            return Some((ny, ref_month, ref_day.min(days_in_month(ny, ref_month))));
        }
        _ => {}
    }

    let tokens: Vec<&str> = clean
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.first().copied() == Some("in") && tokens.len() >= 3 {
        let qty: i32 = match tokens[1] {
            "a" | "an" | "one" => 1,
            "two" => 2,
            "three" => 3,
            other => other.parse::<i32>().unwrap_or(-1),
        };
        if qty >= 0 {
            let unit = tokens[2];
            if unit.starts_with("day") {
                return Some(add_days(ref_year, ref_month, ref_day, qty));
            }
            if unit.starts_with("week") {
                return Some(add_days(ref_year, ref_month, ref_day, qty * 7));
            }
            if unit.starts_with("month") {
                let total_m = (ref_month as i32 - 1) + qty;
                let ny = ref_year + total_m.div_euclid(12);
                let nm = (total_m.rem_euclid(12) + 1) as u32;
                return Some((ny, nm, ref_day.min(days_in_month(ny, nm))));
            }
        }
    }

    if tokens.len() == 3
        && tokens[2] == "ago"
        && let Ok(qty) = tokens[0].parse::<i32>()
    {
        if tokens[1].starts_with("day") {
            return Some(add_days(ref_year, ref_month, ref_day, -qty));
        }
        if tokens[1].starts_with("week") {
            return Some(add_days(ref_year, ref_month, ref_day, -qty * 7));
        }
    }

    if tokens.len() == 2
        && tokens[0] == "next"
        && let Some(target_wd) = parse_weekday_token(tokens[1])
    {
        let cur_wd = weekday_of_day(ref_year, ref_month, ref_day);
        let mut diff = (target_wd as i32) - (cur_wd as i32);
        if diff <= 0 {
            diff += 7;
        }
        return Some(add_days(ref_year, ref_month, ref_day, diff));
    }

    if tokens.len() >= 2
        && let Some(m) = parse_month_token(tokens[0])
    {
        let day_str = tokens[1]
            .trim_end_matches("st")
            .trim_end_matches("nd")
            .trim_end_matches("rd")
            .trim_end_matches("th");
        if let Ok(d) = day_str.parse::<u32>() {
            let y = tokens
                .get(2)
                .and_then(|ys| ys.parse::<i32>().ok())
                .filter(|y| (1900..=2100).contains(y))
                .unwrap_or(ref_year);
            let dim = days_in_month(y, m);
            if (1..=dim).contains(&d) {
                return Some((y, m, d));
            }
        }
    }

    None
}
