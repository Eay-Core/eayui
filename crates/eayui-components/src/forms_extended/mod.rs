//! Extended form and date components: [`Label`], [`FormField`], [`InputOtp`],
//! [`Combobox`], [`Calendar`], and [`DatePicker`].

mod calendar;
mod combobox;
mod date_math;
mod date_picker;
mod fields;

pub use calendar::{
    Calendar, CalendarDirection, CalendarStyle, CalendarSystem, ResolvedCalendarStyle,
    resolve_calendar_style,
};
pub use combobox::{
    Combobox, ComboboxOption, ComboboxStyle, ResolvedComboboxStyle, filter_combobox_options,
    resolve_combobox_style,
};
pub use date_math::{
    add_days, days_in_month, format_date, format_date_short, format_iso_date, month_name,
    month_short, parse_natural_date, persian_days_in_month, persian_month_name, week_of_year,
    weekday_of_day,
};
pub use date_picker::{DatePicker, DatePreset};
pub use fields::{
    FormField, FormFieldStyle, InputOtp, InputOtpStyle, Label, LabelStyle, ResolvedFormFieldStyle,
    ResolvedInputOtpStyle, ResolvedLabelStyle, otp_slot_chars, resolve_form_field_style,
    resolve_input_otp_style, resolve_label_style,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otp_slot_chars_should_pad_with_none() {
        assert_eq!(
            otp_slot_chars("42", 4),
            vec![Some('4'), Some('2'), None, None]
        );
    }

    #[test]
    fn combobox_filter_should_match_case_insensitively() {
        let opts = [
            ComboboxOption::new("Next.js", 1),
            ComboboxOption::new("Nuxt", 2),
            ComboboxOption::new("Rust", 3),
        ];
        let res = filter_combobox_options(&opts, "nu");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, 1);
    }

    #[test]
    fn calendar_days_should_handle_leap_years_and_format_date() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(format_date(2026, 6, 13), "June 13, 2026");
    }
}
