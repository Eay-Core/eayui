use crate::anchors::{
    ANCHOR_DATE_PICKER_BASIC, ANCHOR_DATE_PICKER_COMPOSITION, ANCHOR_DATE_PICKER_DOB,
    ANCHOR_DATE_PICKER_INPUT, ANCHOR_DATE_PICKER_NATURAL, ANCHOR_DATE_PICKER_RANGE,
    ANCHOR_DATE_PICKER_RTL, ANCHOR_DATE_PICKER_TIME,
};
use crate::previews::*;
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonVariant, Calendar, CalendarDirection, ControlSize, DatePicker, DatePreset, Icon,
    IconKind, Label, TextInput, format_date, format_date_short, format_iso_date,
    parse_natural_date,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono};

impl DocsApp {
    pub(super) fn examples_date_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;

        // 1. Composition
        let comp_tree = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(
                    arena,
                    "Popover (or DatePicker builder)",
                    c.text,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  |-- PopoverTrigger -> Button + Icon(IconKind::Calendar)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  +-- PopoverContent -> Calendar",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "        |-- .selected_day(...) / .selected_range(...)",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "        |-- .caption_dropdowns(prev_yr, next_yr)",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "        +-- .direction(CalendarDirection::Ltr | Rtl)",
                    c.accent,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_comp = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "A Date Picker composes Popover and Calendar primitives (wrapped ergonomically by DatePicker).",
                comp_tree,
            ))
            .build(arena);

        // 2. Basic
        let basic_picker = DatePicker::new(p.dp_basic_year, p.dp_basic_month)
            .selected_day(p.dp_basic_day)
            .today(Some(13))
            .placeholder("Pick a date")
            .open(p.dp_basic_open)
            .on_toggle(ACT_DP_BASIC_TOGGLE)
            .on_dismiss(ACT_DP_BASIC_TOGGLE)
            .on_navigate(ACT_DP_BASIC_PREV, ACT_DP_BASIC_NEXT)
            .on_select_day_base(ACT_DP_BASIC_DAY_BASE)
            .build(arena, t);
        let basic_label = Label::new("Date").build(arena, t);
        let basic_body = div()
            .col()
            .gap(6.0)
            .children([basic_label, basic_picker])
            .build(arena);
        let sec_basic = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_BASIC)
            .child(self.example_frame(
                arena,
                "Basic",
                "A basic date picker with an outline trigger, Calendar icon, and muted empty placeholder.",
                basic_body,
            ))
            .build(arena);

        // 3. Range Picker
        let range_picker = DatePicker::new(p.dp_range_year, p.dp_range_month)
            .selected_range(p.dp_range)
            .today(Some(13))
            .placeholder("Pick a date range")
            .trigger_width(276.0)
            .open(p.dp_range_open)
            .presets([
                DatePreset::new("3 Days", ACT_DP_RANGE_PRESET_BASE),
                DatePreset::new("7 Days", ACT_DP_RANGE_PRESET_BASE + 1),
                DatePreset::new("14 Days", ACT_DP_RANGE_PRESET_BASE + 2),
                DatePreset::new("Full Month", ACT_DP_RANGE_PRESET_BASE + 3),
            ])
            .on_toggle(ACT_DP_RANGE_TOGGLE)
            .on_dismiss(ACT_DP_RANGE_TOGGLE)
            .on_navigate(ACT_DP_RANGE_PREV, ACT_DP_RANGE_NEXT)
            .on_select_day_base(ACT_DP_RANGE_DAY_BASE)
            .build(arena, t);
        let range_hint_txt = if p.dp_range_selecting_end {
            "Select an end day to complete the date range.".to_string()
        } else if let Some((a, b)) = p.dp_range {
            format!(
                "Selected {} day(s): {} to {}",
                b.saturating_sub(a) + 1,
                format_date_short(p.dp_range_year, p.dp_range_month, a),
                format_date_short(p.dp_range_year, p.dp_range_month, b),
            )
        } else {
            "Click any day to start a range, then click an end day.".to_string()
        };
        let range_body = div()
            .col()
            .gap(6.0)
            .children([
                Label::new("Date Range").build(arena, t),
                range_picker,
                text(arena, range_hint_txt, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let sec_range = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_RANGE)
            .child(self.example_frame(
                arena,
                "Range Picker",
                "Select a continuous start-to-end date range or apply one-click range presets.",
                range_body,
            ))
            .build(arena);

        // 4. Date of Birth
        let dob_picker = DatePicker::new(p.dp_dob_year, p.dp_dob_month)
            .selected_day(p.dp_dob_day)
            .placeholder("Select birth date")
            .trigger_width(256.0)
            .open(p.dp_dob_open)
            .caption_dropdowns(ACT_DP_DOB_PREV_YEAR, ACT_DP_DOB_NEXT_YEAR)
            .on_toggle(ACT_DP_DOB_TOGGLE)
            .on_dismiss(ACT_DP_DOB_TOGGLE)
            .on_navigate(ACT_DP_DOB_PREV_MONTH, ACT_DP_DOB_NEXT_MONTH)
            .on_select_day_base(ACT_DP_DOB_DAY_BASE)
            .build(arena, t);
        let dob_body = div()
            .col()
            .gap(6.0)
            .children([
                Label::new("Date of Birth").build(arena, t),
                dob_picker,
                text(
                    arena,
                    "Includes interactive Month & Year caption dropdowns for rapid birth-year selection.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_dob = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_DOB)
            .child(self.example_frame(
                arena,
                "Date of Birth",
                "Uses .caption_dropdowns(prev_year, next_year) to jump across decades effortlessly.",
                dob_body,
            ))
            .build(arena);

        // 5. Input
        let input_focused = self.focused_field == Some(FocusedField::DateInput);
        let input_field = TextInput::new(&p.dp_input_text)
            .placeholder("June 13, 2026 or 2026-06-13")
            .focused(input_focused)
            .field_id(crate::fields_bridge::fid(crate::FocusedField::DateInput))
            .on_click(ACT_DP_INPUT_FOCUS)
            .build(arena, t);
        let input_cal_btn = div()
            .row()
            .w(36.0)
            .h(36.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(
                1.0,
                if p.dp_input_open {
                    c.border_strong
                } else {
                    c.border
                },
            )
            .rounded(t.radius.md)
            .on_click(ACT_DP_INPUT_TOGGLE)
            .child(
                Icon::new(IconKind::Calendar)
                    .size(14.0)
                    .color(c.text_secondary)
                    .build(arena, t),
            )
            .build(arena);
        let input_row = div()
            .row()
            .w(292.0)
            .items_center()
            .gap(6.0)
            .children([
                div().col().grow(1.0).child(input_field).build(arena),
                input_cal_btn,
            ])
            .build(arena);
        let mut input_kids = vec![Label::new("Subscription Date").build(arena, t), input_row];
        if p.dp_input_open {
            let cal = Calendar::new(p.dp_input_year, p.dp_input_month)
                .selected_day(p.dp_input_day)
                .today(Some(13))
                .on_navigate(ACT_DP_INPUT_PREV, ACT_DP_INPUT_NEXT)
                .on_select_day_base(ACT_DP_INPUT_DAY_BASE)
                .build(arena, t);
            input_kids.push(div().col().shadow_md().child(cal).build(arena));
        }
        let iso_hint = p
            .dp_input_day
            .map(|d| {
                format!(
                    "Parsed ISO: {}",
                    format_iso_date(p.dp_input_year, p.dp_input_month, d)
                )
            })
            .unwrap_or_else(|| {
                "Click input to type a date (e.g. 2026-07-04 or July 4, 2026).".to_string()
            });
        input_kids.push(text(arena, iso_hint, c.text_muted, t.type_scale.caption));
        let input_body = div().col().gap(6.0).children(input_kids).build(arena);
        let sec_input = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_INPUT)
            .child(self.example_frame(
                arena,
                "Input",
                "Editable date text input synced bidirectionally with an inline Calendar popover trigger.",
                input_body,
            ))
            .build(arena);

        // 6. Time Picker
        let time_date = DatePicker::new(p.dp_time_year, p.dp_time_month)
            .selected_day(p.dp_time_day)
            .today(Some(13))
            .placeholder("Select date")
            .trigger_width(210.0)
            .open(p.dp_time_open)
            .on_toggle(ACT_DP_TIME_TOGGLE)
            .on_dismiss(ACT_DP_TIME_TOGGLE)
            .on_navigate(ACT_DP_TIME_PREV, ACT_DP_TIME_NEXT)
            .on_select_day_base(ACT_DP_TIME_DAY_BASE)
            .build(arena, t);
        let time_focused = self.focused_field == Some(FocusedField::DateTimeInput);
        let clock_ic = Icon::new(IconKind::Clock)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, t);
        let field = crate::fields_bridge::CustomField::new(
            arena,
            FocusedField::DateTimeInput,
            &p.dp_time_text,
            time_focused,
            eayui_core::Action::from(ACT_DP_TIME_FOCUS),
        );
        let time_focused = field.focused;
        let time_txt = text_mono(arena, &p.dp_time_text, c.text, t.type_scale.small);
        if time_focused && !p.dp_time_text.is_empty() {
            field.bind(arena, t, time_txt);
        }
        let time_field = div()
            .row()
            .w(118.0)
            .h(36.0)
            .px(10.0)
            .items_center()
            .gap(6.0)
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(1.0, if time_focused { c.accent } else { c.border })
            .rounded(t.radius.md)
            .on_click(field.click)
            .children([clock_ic, time_txt])
            .build(arena);
        let dec_btn = Button::new("-15m")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_DP_TIME_DEC)
            .build(arena, t);
        let inc_btn = Button::new("+15m")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_DP_TIME_INC)
            .build(arena, t);
        let time_col = div()
            .col()
            .gap(6.0)
            .children([
                Label::new("Time").build(arena, t),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([time_field, dec_btn, inc_btn])
                    .build(arena),
            ])
            .build(arena);
        let date_col = div()
            .col()
            .gap(6.0)
            .children([Label::new("Date").build(arena, t), time_date])
            .build(arena);
        let combined_ts = p
            .dp_time_day
            .map(|d| {
                format!(
                    "Scheduled: {} at {}",
                    format_date(p.dp_time_year, p.dp_time_month, d),
                    p.dp_time_text
                )
            })
            .unwrap_or_else(|| "Select a date and time.".to_string());
        let time_body = div()
            .col()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .items_start()
                    .gap(t.space.md)
                    .children([date_col, time_col])
                    .build(arena),
                text(arena, combined_ts, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let sec_time = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_TIME)
            .child(self.example_frame(
                arena,
                "Time Picker",
                "Pair DatePicker with an editable HH:MM:SS time input and 15-minute quick steppers.",
                time_body,
            ))
            .build(arena);

        // 7. Natural Language Picker
        let nat_focused = self.focused_field == Some(FocusedField::DateNaturalInput);
        let nat_input = TextInput::new(&p.dp_nat_text)
            .placeholder("Tomorrow, in 2 days, next monday...")
            .focused(nat_focused)
            .field_id(crate::fields_bridge::fid(
                crate::FocusedField::DateNaturalInput,
            ))
            .on_click(ACT_DP_NAT_FOCUS)
            .build(arena, t);
        let nat_cal_btn = div()
            .row()
            .w(36.0)
            .h(36.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(c.surface)
            .hover_bg(c.hover)
            .border(
                1.0,
                if p.dp_nat_open {
                    c.border_strong
                } else {
                    c.border
                },
            )
            .rounded(t.radius.md)
            .on_click(ACT_DP_NAT_TOGGLE)
            .child(
                Icon::new(IconKind::Calendar)
                    .size(14.0)
                    .color(c.text_secondary)
                    .build(arena, t),
            )
            .build(arena);
        let nat_row = div()
            .row()
            .w(340.0)
            .items_center()
            .gap(6.0)
            .children([
                div().col().grow(1.0).child(nat_input).build(arena),
                nat_cal_btn,
            ])
            .build(arena);
        let chips: Vec<NodeId> = DP_NATURAL_PHRASES
            .iter()
            .enumerate()
            .map(|(idx, phrase)| {
                let active = p.dp_nat_text.eq_ignore_ascii_case(phrase);
                Button::new(*phrase)
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_DP_NAT_CHIP_BASE + idx as u64)
                    .build(arena, t)
            })
            .collect();
        let chip_row = div().row().gap(6.0).children(chips).build(arena);
        let parsed_msg = if let Some((y, m, d)) = parse_natural_date(&p.dp_nat_text, 2026, 6, 13) {
            format!("Your post will be published on {}.", format_date(y, m, d))
        } else if let Some(d) = p.dp_nat_day {
            format!(
                "Selected date: {}. Try typing \"in 3 days\" or \"next friday\".",
                format_date(p.dp_nat_year, p.dp_nat_month, d)
            )
        } else {
            "Type a phrase like \"tomorrow\", \"in 2 days\", or \"next monday\".".to_string()
        };
        let mut nat_kids = vec![
            Label::new("Schedule Date").build(arena, t),
            nat_row,
            chip_row,
            text_medium(arena, parsed_msg, c.text_secondary, t.type_scale.caption),
        ];
        if p.dp_nat_open {
            let cal = Calendar::new(p.dp_nat_year, p.dp_nat_month)
                .selected_day(p.dp_nat_day)
                .today(Some(13))
                .on_navigate(ACT_DP_NAT_PREV, ACT_DP_NAT_NEXT)
                .on_select_day_base(ACT_DP_NAT_DAY_BASE)
                .build(arena, t);
            nat_kids.push(div().col().shadow_md().child(cal).build(arena));
        }
        let nat_body = div().col().gap(8.0).children(nat_kids).build(arena);
        let sec_nat = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_NATURAL)
            .child(self.example_frame(
                arena,
                "Natural Language Picker",
                "Uses pure-Rust parse_natural_date(...) to parse phrases like \"In 2 days\" or \"Next Monday\" live.",
                nat_body,
            ))
            .build(arena);

        // 8. RTL
        let rtl_picker = DatePicker::new(p.dp_rtl_year, p.dp_rtl_month)
            .selected_day(p.dp_rtl_day)
            .today(Some(13))
            .placeholder("Select date (RTL)")
            .direction(CalendarDirection::Rtl)
            .trigger_width(256.0)
            .open(p.dp_rtl_open)
            .on_toggle(ACT_DP_RTL_TOGGLE)
            .on_dismiss(ACT_DP_RTL_TOGGLE)
            .on_navigate(ACT_DP_RTL_PREV, ACT_DP_RTL_NEXT)
            .on_select_day_base(ACT_DP_RTL_DAY_BASE)
            .build(arena, t);
        let rtl_body = div()
            .col()
            .items_end()
            .gap(6.0)
            .children([
                text_medium(
                    arena,
                    "dir=\"rtl\"  |  Right-to-Left Date Picker",
                    c.text,
                    t.type_scale.small,
                ),
                rtl_picker,
                text(
                    arena,
                    "Mirrors trigger icon order, month navigation arrows, and Sa..Su calendar columns.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Enable right-to-left calendar layout via .direction(CalendarDirection::Rtl).",
                rtl_body,
            ))
            .build(arena);

        vec![
            sec_comp, sec_basic, sec_range, sec_dob, sec_input, sec_time, sec_nat, sec_rtl,
        ]
    }
}
