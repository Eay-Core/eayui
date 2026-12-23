//! Locale, built-in UI string catalog, text direction, and date/number formatting.

use std::borrow::Cow;

/// Reading and layout direction for the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiDirection {
    /// Left-to-right (default: English, Indonesian, European languages).
    #[default]
    Ltr,
    /// Right-to-left (Arabic, Hebrew, Persian).
    Rtl,
}

/// Ordering of date components when formatting dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DateOrder {
    /// Month, day, year (e.g. `Dec 22, 2026`).
    #[default]
    Mdy,
    /// Day, month, year (e.g. `22 Des 2026`).
    Dmy,
    /// Year, month, day (e.g. `2026-12-22`).
    Ymd,
}

/// Which units [`Locale::format_bytes_in`] counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ByteUnits {
    /// Steps of 1,000: KB, MB, GB. What disks, networks, macOS and most Linux apps use.
    #[default]
    Decimal,
    /// Steps of 1,024: KiB, MiB, GiB.
    Binary,
}

impl ByteUnits {
    /// Splits a byte count into the number to show and its unit, for a number and a unit
    /// that are drawn apart (such as a `RollingNumber`).
    ///
    /// The number is already rounded: to one decimal below 100, to a whole number above.
    #[must_use]
    pub fn split(self, bytes: u64) -> (f64, &'static str) {
        let (step, units) = match self {
            Self::Decimal => (1000.0, ["B", "KB", "MB", "GB", "TB", "PB", "EB"]),
            Self::Binary => (1024.0, ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]),
        };
        let round = |v: f64| {
            if v < 99.95 {
                (v * 10.0).round() / 10.0
            } else {
                v.round()
            }
        };
        let (mut value, mut unit) = (bytes as f64, 0);
        // Round before comparing, so 999,999 bytes reads "1 MB" and not "1000 KB".
        while round(value) >= step && unit + 1 < units.len() {
            value /= step;
            unit += 1;
        }
        (round(value), units[unit])
    }
}

/// Built-in visible text and screen-reader labels used by `eayui` components.
///
/// Defaults to English via [`UiStrings::en`]; replace individual fields or use
/// [`UiStrings::id`] for Bahasa Indonesia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiStrings {
    /// Full Gregorian month names (`January`..`December`).
    pub month_names: [Cow<'static, str>; 12],
    /// Short Gregorian month names (`Jan`..`Dec`).
    pub month_short: [Cow<'static, str>; 12],
    /// Short weekday names starting from Sunday (`Su`..`Sa`).
    pub weekday_short: [Cow<'static, str>; 7],
    /// Table action column header.
    pub actions: Cow<'static, str>,
    /// Date picker presets heading.
    pub presets: Cow<'static, str>,
    /// Clear button label.
    pub clear: Cow<'static, str>,
    /// Copy button label.
    pub copy: Cow<'static, str>,
    /// Copied confirmation label.
    pub copied: Cow<'static, str>,
    /// Previous page / month button label.
    pub previous: Cow<'static, str>,
    /// Next page / month button label.
    pub next: Cow<'static, str>,
    /// Generic dismiss button label.
    pub dismiss: Cow<'static, str>,
    /// Screen-reader label for closing a modal dialog.
    pub dismiss_dialog: Cow<'static, str>,
    /// Dropzone browse button label.
    pub browse_files: Cow<'static, str>,
    /// DataTable loading indicator text.
    pub loading_rows: Cow<'static, str>,
    /// Toast region screen-reader label.
    pub notifications: Cow<'static, str>,
    /// Default MultiSelect placeholder.
    pub select_options: Cow<'static, str>,
    /// Form submit button default label.
    pub submit: Cow<'static, str>,
    /// Form submit button label while submitting.
    pub submitting: Cow<'static, str>,
    /// Remove item button label.
    pub remove: Cow<'static, str>,
}

impl Default for UiStrings {
    fn default() -> Self {
        Self::en()
    }
}

impl UiStrings {
    /// Built-in English strings.
    #[must_use]
    pub fn en() -> Self {
        Self {
            month_names: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(Cow::Borrowed),
            month_short: [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]
            .map(Cow::Borrowed),
            weekday_short: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Cow::Borrowed),
            actions: Cow::Borrowed("Actions"),
            presets: Cow::Borrowed("Presets"),
            clear: Cow::Borrowed("Clear"),
            copy: Cow::Borrowed("Copy"),
            copied: Cow::Borrowed("Copied"),
            previous: Cow::Borrowed("Previous"),
            next: Cow::Borrowed("Next"),
            dismiss: Cow::Borrowed("Dismiss"),
            dismiss_dialog: Cow::Borrowed("Dismiss dialog"),
            browse_files: Cow::Borrowed("Browse Files"),
            loading_rows: Cow::Borrowed("Loading rows…"),
            notifications: Cow::Borrowed("Notifications"),
            select_options: Cow::Borrowed("Select options..."),
            submit: Cow::Borrowed("Submit"),
            submitting: Cow::Borrowed("Submitting…"),
            remove: Cow::Borrowed("Remove"),
        }
    }

    /// Built-in Bahasa Indonesia strings.
    #[must_use]
    pub fn id() -> Self {
        Self {
            month_names: [
                "Januari",
                "Februari",
                "Maret",
                "April",
                "Mei",
                "Juni",
                "Juli",
                "Agustus",
                "September",
                "Oktober",
                "November",
                "Desember",
            ]
            .map(Cow::Borrowed),
            month_short: [
                "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
            ]
            .map(Cow::Borrowed),
            weekday_short: ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"].map(Cow::Borrowed),
            actions: Cow::Borrowed("Tindakan"),
            presets: Cow::Borrowed("Prasetel"),
            clear: Cow::Borrowed("Hapus"),
            copy: Cow::Borrowed("Salin"),
            copied: Cow::Borrowed("Disalin"),
            previous: Cow::Borrowed("Sebelumnya"),
            next: Cow::Borrowed("Berikutnya"),
            dismiss: Cow::Borrowed("Tutup"),
            dismiss_dialog: Cow::Borrowed("Tutup dialog"),
            browse_files: Cow::Borrowed("Pilih Berkas"),
            loading_rows: Cow::Borrowed("Memuat baris…"),
            notifications: Cow::Borrowed("Notifikasi"),
            select_options: Cow::Borrowed("Pilih opsi..."),
            submit: Cow::Borrowed("Kirim"),
            submitting: Cow::Borrowed("Mengirim…"),
            remove: Cow::Borrowed("Hapus"),
        }
    }
}

/// Application locale controlling built-in strings, date/number formatting, and text direction.
///
/// Set once on [`crate::UiArena::locale`] (defaults to [`Locale::en`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    /// BCP 47 language tag (e.g. `"en-US"`, `"id-ID"`).
    pub tag: Cow<'static, str>,
    /// App-wide reading direction (`Ltr` or `Rtl`).
    pub direction: UiDirection,
    /// First day of the week (`0` = Sunday, `1` = Monday, `6` = Saturday).
    pub first_day_of_week: u8,
    /// Order of date parts when formatting dates.
    pub date_order: DateOrder,
    /// Grouping separator for thousands (e.g. `','` in English, `'.'` in Indonesian).
    pub thousands_sep: char,
    /// Decimal separator (e.g. `'.'` in English, `','` in Indonesian).
    pub decimal_sep: char,
    /// Built-in visible and screen-reader strings.
    pub strings: UiStrings,
}

impl Default for Locale {
    fn default() -> Self {
        Self::en()
    }
}

impl Locale {
    /// English (United States) locale: LTR, Sunday first, MDY, `,` / `.`.
    #[must_use]
    pub fn en() -> Self {
        Self {
            tag: Cow::Borrowed("en-US"),
            direction: UiDirection::Ltr,
            first_day_of_week: 0,
            date_order: DateOrder::Mdy,
            thousands_sep: ',',
            decimal_sep: '.',
            strings: UiStrings::en(),
        }
    }

    /// Bahasa Indonesia locale: LTR, Monday first, DMY, `.` / `,`.
    #[must_use]
    pub fn id() -> Self {
        Self {
            tag: Cow::Borrowed("id-ID"),
            direction: UiDirection::Ltr,
            first_day_of_week: 1,
            date_order: DateOrder::Dmy,
            thousands_sep: '.',
            decimal_sep: ',',
            strings: UiStrings::id(),
        }
    }

    /// Returns a copy of this locale with `direction` set.
    #[must_use]
    pub fn with_direction(mut self, direction: UiDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Returns a copy of this locale with custom `strings`.
    #[must_use]
    pub fn with_strings(mut self, strings: UiStrings) -> Self {
        self.strings = strings;
        self
    }

    /// Returns `true` when the locale is right-to-left.
    #[must_use]
    pub const fn is_rtl(&self) -> bool {
        matches!(self.direction, UiDirection::Rtl)
    }

    /// Returns the localised full month name for `month` (`1..=12`).
    #[must_use]
    pub fn month_name(&self, month: u32) -> &str {
        self.strings
            .month_names
            .get(month.saturating_sub(1) as usize)
            .map_or("", Cow::as_ref)
    }

    /// Returns the localised short month name for `month` (`1..=12`).
    #[must_use]
    pub fn month_short(&self, month: u32) -> &str {
        self.strings
            .month_short
            .get(month.saturating_sub(1) as usize)
            .map_or("", Cow::as_ref)
    }

    /// Returns the localised short weekday name for `weekday` (`0 = Sunday ..= 6 = Saturday`).
    #[must_use]
    pub fn weekday_short(&self, weekday: usize) -> &str {
        self.strings
            .weekday_short
            .get(weekday % 7)
            .map_or("", Cow::as_ref)
    }

    /// Formats a Gregorian date according to [`Self::date_order`] and [`UiStrings::month_short`].
    #[must_use]
    pub fn format_date(&self, year: i32, month: u32, day: u32) -> String {
        let m = self.month_short(month);
        match self.date_order {
            DateOrder::Mdy => format!("{m} {day}, {year}"),
            DateOrder::Dmy => format!("{day} {m} {year}"),
            DateOrder::Ymd => format!("{year:04}-{month:02}-{day:02}"),
        }
    }

    /// Formats an integer with [`Self::thousands_sep`].
    #[must_use]
    pub fn format_int(&self, value: i64) -> String {
        let neg = value < 0;
        let digits = value.unsigned_abs().to_string();
        let grouped = group_digits(&digits, self.thousands_sep);
        if neg { format!("-{grouped}") } else { grouped }
    }

    /// Formats a floating-point number with `decimals` fractional digits using
    /// [`Self::thousands_sep`] and [`Self::decimal_sep`].
    #[must_use]
    pub fn format_number(&self, value: f64, decimals: usize) -> String {
        if !value.is_finite() {
            return value.to_string();
        }
        let neg = value.is_sign_negative() && value != 0.0;
        let raw = format!("{:.*}", decimals, value.abs());
        let (int_part, frac_part) = match raw.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (raw.as_str(), None),
        };
        let grouped = group_digits(int_part, self.thousands_sep);
        let sign = if neg { "-" } else { "" };
        match frac_part {
            Some(f) if decimals > 0 => format!("{sign}{grouped}{}{f}", self.decimal_sep),
            _ => format!("{sign}{grouped}"),
        }
    }

    /// Formats a byte count for people, in units of 1,000: `1.5 MB`.
    #[must_use]
    pub fn format_bytes(&self, bytes: u64) -> String {
        self.format_bytes_in(bytes, ByteUnits::Decimal)
    }

    /// Like [`Self::format_bytes`], with the units to count in: `1.4 MiB`.
    #[must_use]
    pub fn format_bytes_in(&self, bytes: u64, units: ByteUnits) -> String {
        let (value, unit) = units.split(bytes);
        let decimals = usize::from(value.fract() != 0.0);
        format!("{} {unit}", self.format_number(value, decimals))
    }
}

fn group_digits(digits: &str, sep: char) -> String {
    let len = digits.len();
    if len <= 3 {
        return digits.to_string();
    }
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_sizes_use_the_right_unit_and_separator() {
        let en = Locale::en();
        for (bytes, decimal, binary) in [
            (0, "0 B", "0 B"),
            (999, "999 B", "999 B"),
            (1_000, "1 KB", "1,000 B"),
            (1_024, "1 KB", "1 KiB"),
            (1_500_000, "1.5 MB", "1.4 MiB"),
            (99_960, "100 KB", "97.6 KiB"),
            (999_949, "1 MB", "977 KiB"),
            (125_000_000, "125 MB", "119 MiB"),
            (1_048_575, "1 MB", "1 MiB"),
            (u64::MAX, "18.4 EB", "16 EiB"),
        ] {
            assert_eq!(en.format_bytes(bytes), decimal, "{bytes}");
            assert_eq!(
                en.format_bytes_in(bytes, ByteUnits::Binary),
                binary,
                "{bytes}"
            );
        }
        assert_eq!(Locale::id().format_bytes(1_500_000), "1,5 MB");
        assert_eq!(ByteUnits::Decimal.split(1_540_000), (1.5, "MB"));
    }
}
