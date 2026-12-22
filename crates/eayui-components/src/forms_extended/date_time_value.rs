//! Value type, formatter, parser, and time-slot generator for [`super::DateTimePicker`] (#222).

use crate::forms_extended::calendar::CalendarDate;

/// A date and wall-clock time paired with an explicit UTC offset in minutes (#222).
///
/// The time zone is always explicit via `utc_offset_minutes` (`0` = UTC/`Z`, `420` = `+07:00`,
/// `-300` = `-05:00`). Ordering compares civil `(date, hour, minute, second)` fields directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTimeValue {
    /// Calendar date.
    pub date: CalendarDate,
    /// Hour in `0..=23`.
    pub hour: u8,
    /// Minute in `0..=59`.
    pub minute: u8,
    /// Second in `0..=59`.
    pub second: u8,
    /// Explicit UTC offset in minutes (`-720..=840`, default `0` = UTC).
    pub utc_offset_minutes: i16,
}

impl DateTimeValue {
    /// Creates a [`DateTimeValue`] in UTC (`utc_offset_minutes = 0`) with `second = 0`.
    #[must_use]
    pub fn new(date: CalendarDate, hour: u8, minute: u8) -> Self {
        Self {
            date,
            hour: hour.min(23),
            minute: minute.min(59),
            second: 0,
            utc_offset_minutes: 0,
        }
    }

    /// Sets the seconds component (`0..=59`).
    #[must_use]
    pub fn with_second(mut self, second: u8) -> Self {
        self.second = second.min(59);
        self
    }

    /// Sets the explicit UTC offset in minutes (e.g. `420` for `+07:00`, `-300` for `-05:00`).
    #[must_use]
    pub fn with_utc_offset_minutes(mut self, offset_minutes: i16) -> Self {
        self.utc_offset_minutes = offset_minutes.clamp(-720, 840);
        self
    }

    /// Formats the explicit UTC offset (`"Z"` for `0`, otherwise `"+HH:MM"` / `"-HH:MM"`).
    #[must_use]
    pub fn format_offset(&self) -> String {
        if self.utc_offset_minutes == 0 {
            return "Z".to_string();
        }
        let sign = if self.utc_offset_minutes < 0 {
            '-'
        } else {
            '+'
        };
        let abs = self.utc_offset_minutes.unsigned_abs();
        format!("{sign}{:02}:{:02}", abs / 60, abs % 60)
    }

    /// Formats the time portion in 24-hour or 12-hour (`AM`/`PM`) format.
    #[must_use]
    pub fn format_time(&self, use_24h: bool, show_seconds: bool) -> String {
        format_clock(self.hour, self.minute, self.second, use_24h, show_seconds)
    }

    /// Formats the full date, time, and explicit UTC offset.
    #[must_use]
    pub fn format(&self, use_24h: bool, show_seconds: bool) -> String {
        format!(
            "{:04}-{:02}-{:02} {} {}",
            self.date.year,
            self.date.month,
            self.date.day,
            self.format_time(use_24h, show_seconds),
            self.format_offset(),
        )
    }
}

/// Formats `(hour, minute, second)` in 24-hour or 12-hour (`AM`/`PM`) notation.
#[must_use]
pub fn format_clock(hour: u8, minute: u8, second: u8, use_24h: bool, show_seconds: bool) -> String {
    if use_24h {
        if show_seconds {
            format!("{hour:02}:{minute:02}:{second:02}")
        } else {
            format!("{hour:02}:{minute:02}")
        }
    } else {
        let (h12, suffix) = match hour {
            0 => (12, "AM"),
            1..=11 => (hour, "AM"),
            12 => (12, "PM"),
            _ => (hour - 12, "PM"),
        };
        if show_seconds {
            format!("{h12:02}:{minute:02}:{second:02} {suffix}")
        } else {
            format!("{h12:02}:{minute:02} {suffix}")
        }
    }
}

/// Generates `(hour, minute)` slots for a day using `minute_step` (clamped to `1..=60`).
#[must_use]
pub fn time_slots(minute_step: u32) -> Vec<(u8, u8)> {
    let step = minute_step.clamp(1, 60) as usize;
    (0..1440)
        .step_by(step)
        .map(|m| ((m / 60) as u8, (m % 60) as u8))
        .collect()
}

/// Parses a typed date-time string such as `"2026-04-15 14:30"`, `"2026-04-15 02:30:15 PM"`,
/// or `"2026-04-15 14:30 +07:00"`. Uses `default_utc_offset_minutes` when no zone suffix is present.
#[must_use]
pub fn parse_date_time(input: &str, default_utc_offset_minutes: i16) -> Option<DateTimeValue> {
    let trimmed = input.trim();
    let (date_part, rest) = trimmed.split_once([' ', 'T', 't'])?;
    let mut d_it = date_part.split('-');
    let year: i32 = d_it.next()?.parse().ok()?;
    let month: u32 = d_it.next()?.parse().ok()?;
    let day: u32 = d_it.next()?.parse().ok()?;
    if d_it.next().is_some() || !(1..=12).contains(&month) || day == 0 {
        return None;
    }
    let date = CalendarDate::new(year, month, day);
    if date.day != day {
        return None;
    }

    let mut tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    let mut offset = default_utc_offset_minutes;
    if let Some(&last) = tokens.last() {
        if last.eq_ignore_ascii_case("Z") {
            offset = 0;
            tokens.pop();
        } else if (last.starts_with('+') || last.starts_with('-'))
            && let Some(parsed_off) = parse_offset(last)
        {
            offset = parsed_off;
            tokens.pop();
        }
    }

    let mut meridiem: Option<bool> = None; // Some(true) = PM, Some(false) = AM
    if let Some(&last) = tokens.last() {
        if last.eq_ignore_ascii_case("AM") {
            meridiem = Some(false);
            tokens.pop();
        } else if last.eq_ignore_ascii_case("PM") {
            meridiem = Some(true);
            tokens.pop();
        }
    }

    let time_str = tokens.first()?;
    let mut t_it = time_str.split(':');
    let mut hour: u8 = t_it.next()?.parse().ok()?;
    let minute: u8 = t_it.next()?.parse().ok()?;
    let second: u8 = match t_it.next() {
        Some(s) => s.parse().ok()?,
        None => 0,
    };
    if t_it.next().is_some() || minute > 59 || second > 59 {
        return None;
    }

    if let Some(is_pm) = meridiem {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = match (hour, is_pm) {
            (12, false) => 0,
            (12, true) => 12,
            (h, true) => h + 12,
            (h, false) => h,
        };
    } else if hour > 23 {
        return None;
    }

    Some(
        DateTimeValue::new(date, hour, minute)
            .with_second(second)
            .with_utc_offset_minutes(offset),
    )
}

fn parse_offset(s: &str) -> Option<i16> {
    let sign: i16 = if s.starts_with('-') { -1 } else { 1 };
    let (hh, mm) = s[1..].split_once(':')?;
    let h: i16 = hh.parse().ok()?;
    let m: i16 = mm.parse().ok()?;
    if !(0..=14).contains(&h) || !(0..=59).contains(&m) {
        return None;
    }
    Some(sign * (h * 60 + m))
}
