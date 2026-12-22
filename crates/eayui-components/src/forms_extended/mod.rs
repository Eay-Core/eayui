//! Extended form and date components: [`Label`], [`FormField`], [`InputOtp`],
//! [`Combobox`], [`Calendar`], and [`DatePicker`].

mod calendar;
mod combobox;
mod combobox_popup;
mod combobox_render;
pub(crate) mod date_math;
mod date_picker;
mod date_time_picker;
mod date_time_value;
mod field_parts;
mod field_suite;
mod fields;
mod label;

pub use calendar::{
    Calendar, CalendarDate, CalendarDirection, CalendarStyle, CalendarSystem, FirstDayOfWeek,
    ResolvedCalendarStyle, format_calendar_date_range, iso_week_of, next_month, prev_month,
    resolve_calendar_style,
};
pub use combobox::{
    Combobox, ComboboxDirection, ComboboxOption, ComboboxStyle, ResolvedComboboxStyle,
    filter_combobox_options, resolve_combobox_style,
};
pub use date_math::{
    add_days, days_in_month, format_date, format_date_short, format_iso_date, gregorian_to_jalali,
    is_persian_leap_year, jalali_to_gregorian, month_name, month_short, parse_natural_date,
    persian_days_in_month, persian_month_name, persian_week_of_year, persian_weekday_of_day,
    week_of_year, weekday_of_day,
};
pub use date_picker::{DatePicker, DatePreset};
pub use date_time_picker::DateTimePicker;
pub use date_time_value::{DateTimeValue, format_clock, parse_date_time, time_slots};
pub use field_parts::{FieldContent, FieldDescription, FieldError, FieldLabel, FieldTitle};
pub use field_suite::{
    Field, FieldGroup, FieldLegend, FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet,
};
pub use fields::{
    FormField, FormFieldStyle, InputOtp, InputOtpStyle, ResolvedFormFieldStyle,
    ResolvedInputOtpStyle, otp_slot_chars, resolve_form_field_style, resolve_input_otp_style,
};
pub use label::{
    Label, LabelDirection, LabelStyle, ResolvedLabelStyle, resolve_label_style,
    resolve_label_style_ex,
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
    fn combobox_filter_should_match_label_description_and_group() {
        let opts = [
            ComboboxOption::new("Next.js", eayui_core::Action::from_id(1))
                .group("React")
                .description("Full-stack React framework"),
            ComboboxOption::new("Nuxt", eayui_core::Action::from_id(2))
                .group("Vue")
                .description("Intuitive Vue framework"),
            ComboboxOption::new("Astro", eayui_core::Action::from_id(3))
                .group("Islands")
                .description("Content-driven web framework"),
        ];
        let res = filter_combobox_options(&opts, "nu");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, 1);

        let by_group = filter_combobox_options(&opts, "islands");
        assert_eq!(by_group.len(), 1);
        assert_eq!(by_group[0].0, 2);

        let by_desc = filter_combobox_options(&opts, "full-stack");
        assert_eq!(by_desc.len(), 1);
        assert_eq!(by_desc[0].0, 0);
    }

    #[test]
    fn combobox_multiple_groups_popup_rtl_and_disabled_should_build_cleanly() {
        let t = eayui_core::EayTheme::dark();
        let mut arena = eayui_core::UiArena::default();

        let multi = Combobox::new(
            [
                ComboboxOption::new("Next.js", eayui_core::Action::from_id(10)).group("React"),
                ComboboxOption::new("Astro", eayui_core::Action::from_id(11)).group("Islands"),
            ],
            None,
            "",
        )
        .selected_indices([0])
        .show_clear(true)
        .on_clear(eayui_core::Action::from_id(12))
        .on_remove_chip(TestPick)
        .open(true)
        .auto_highlight(true)
        .on_toggle(eayui_core::Action::from_id(13))
        .build(&mut arena, &t);
        let anchored = arena.nodes[multi].children[0];
        assert!(arena.nodes[anchored].children.len() >= 2);

        let dis = Combobox::new(
            [ComboboxOption::new(
                "Remix",
                eayui_core::Action::from_id(30),
            )],
            Some(0),
            "",
        )
        .disabled(true)
        .open(true)
        .on_toggle(eayui_core::Action::from_id(31))
        .build(&mut arena, &t);
        // Disabled suppresses opening so only the trigger is mounted.
        assert_eq!(arena.nodes[dis].children.len(), 1);

        let rtl_popup = Combobox::new(
            [
                ComboboxOption::new("Tokyo", eayui_core::Action::from_id(40))
                    .description("UTC+9")
                    .badge("JST"),
            ],
            Some(0),
            "",
        )
        .popup(true)
        .open(true)
        .direction(ComboboxDirection::Rtl)
        .on_toggle(eayui_core::Action::from_id(41))
        .build(&mut arena, &t);
        let rtl_anchored = arena.nodes[rtl_popup].children[0];
        assert!(arena.nodes[rtl_anchored].children.len() >= 2);
    }

    #[test]
    fn calendar_days_should_handle_leap_years_and_format_date() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(format_date(2026, 6, 13), "June 13, 2026");
    }

    #[test]
    fn label_html_for_disabled_invalid_and_rtl_should_build_cleanly() {
        let t = eayui_core::EayTheme::dark();
        let mut arena = eayui_core::UiArena::default();

        let active = Label::new("Email address")
            .html_for(eayui_core::Action::from_id(77))
            .required(true)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[active].on_click, Some(77));

        let disabled = Label::new("Read-only")
            .html_for(eayui_core::Action::from_id(78))
            .disabled(true)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[disabled].on_click, None);

        let inv_style = resolve_label_style_ex(&t, false, true, LabelStyle::default());
        assert_eq!(inv_style.fg, t.colors.danger);

        let fld = Field::new([
            FieldLabel::new("Email")
                .required(true)
                .direction(LabelDirection::Rtl)
                .build(&mut arena, &t),
            FieldDescription::new("Helper copy").build(&mut arena, &t),
            FieldError::new("Required").build(&mut arena, &t),
        ])
        .direction(LabelDirection::Rtl)
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[fld].children.len(), 3);
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}
