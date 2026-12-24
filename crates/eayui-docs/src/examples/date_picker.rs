use crate::anchors::{
    ANCHOR_DATE_PICKER_BASIC, ANCHOR_DATE_PICKER_COMPOSITION, ANCHOR_DATE_PICKER_DOB,
    ANCHOR_DATE_PICKER_INPUT, ANCHOR_DATE_PICKER_RANGE, ANCHOR_DATE_PICKER_TIME,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonVariant, Calendar, ControlSize, DatePicker, DatePreset, Icon, IconKind, Label,
    TextInput, format_date, format_date_short, format_iso_date, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_date_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;

        // 1. Composition
        let comp_tree = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Text(
                        "Popover (or DatePicker builder)",
                        color: c.text,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  |-- PopoverTrigger -> Button + Icon(IconKind::Calendar)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  +-- PopoverContent -> Calendar",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "        |-- .selected_day(...) / .selected_range(...)",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "        |-- .caption_dropdowns(prev_yr, next_yr)",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "        +-- .direction(CalendarDirection::Ltr | Rtl)",
                        color: c.accent,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_comp = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "A Date Picker composes Popover and Calendar primitives (wrapped ergonomically by DatePicker).",
                    comp_tree,
                ),
            )
        );
        let basic_body = ui!(arena, t =>
            Column(
                gap: 6.0,
                children: [
                    Label("Date"),
                    // 2. Basic
                    DatePicker(
                        p.dp_basic_year,
                        p.dp_basic_month,
                        selected_day: p.dp_basic_day,
                        today: Some(13),
                        placeholder: "Pick a date",
                        open: p.dp_basic_open,
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::BasicToggle)),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::BasicToggle)),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::BasicPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::BasicNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::BasicDay(i))),
                    ),
                ],
            )
        );
        let sec_basic = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_BASIC,
                child: self.example_frame(
                    arena,
                    "Basic",
                    "A basic date picker with an outline trigger, Calendar icon, and muted empty placeholder.",
                    basic_body,
                ),
            )
        );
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
        let range_body = ui!(arena, t =>
            Column(
                gap: 6.0,
                children: [
                    Label("Date Range"),
                    // 3. Range Picker
                    DatePicker(
                        p.dp_range_year,
                        p.dp_range_month,
                        selected_range: p.dp_range,
                        today: Some(13),
                        placeholder: "Pick a date range",
                        trigger_width: 276.0,
                        open: p.dp_range_open,
                        presets: [
                            DatePreset::new(
                                "3 Days",
                                crate::Msg::Demo(crate::DemoMsg::Dp(
                                    crate::demo_msg::DpMsg::RangePreset(0),
                                )),
                            ),
                            DatePreset::new(
                                "7 Days",
                                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangePreset(1))),
                            ),
                            DatePreset::new(
                                "14 Days",
                                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangePreset(2))),
                            ),
                            DatePreset::new(
                                "Full Month",
                                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangePreset(3))),
                            ),
                        ],
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangeToggle)),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangeToggle)),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangePrev)),
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangeNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RangeDay(i))),
                    ),
                    Text(range_hint_txt, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_range = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_RANGE,
                child: self.example_frame(
                    arena,
                    "Range Picker",
                    "Select a continuous start-to-end date range or apply one-click range presets.",
                    range_body,
                ),
            )
        );
        let dob_body = ui!(arena, t =>
            Column(
                gap: 6.0,
                children: [
                    Label("Date of Birth"),
                    // 4. Date of Birth
                    DatePicker(
                        p.dp_dob_year,
                        p.dp_dob_month,
                        selected_day: p.dp_dob_day,
                        placeholder: "Select birth date",
                        trigger_width: 256.0,
                        open: p.dp_dob_open,
                        caption_dropdowns: (
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobPrevYear)),
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobNextYear)),
                        ),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobToggle)),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobToggle)),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobPrevMonth)),
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobNextMonth)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::DobDay(i))),
                    ),
                    Text(
                        "Includes interactive Month & Year caption dropdowns for rapid birth-year selection.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_dob = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_DOB,
                child: self.example_frame(
                    arena,
                    "Date of Birth",
                    "Uses .caption_dropdowns(prev_year, next_year) to jump across decades effortlessly.",
                    dob_body,
                ),
            )
        );

        // 5. Input
        let input_focused = self.focused_field == Some(FocusedField::DateInput);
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
        let input_body = ui!(arena, t =>
            Column(
                gap: 6.0,
                children: [
                    Label("Subscription Date"),
                    Row(
                        w: 292.0,
                        items_center,
                        gap: 6.0,
                        children: [
                            Column(
                                grow: 1.0,
                                child: TextInput(
                                    &p.dp_input_text,
                                    placeholder: "June 13, 2026 or 2026-06-13",
                                    focused: input_focused,
                                    field_id: crate::fields_bridge::fid(crate::FocusedField::DateInput),
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Dp(
                                        crate::DpMsg::InputFocus,
                                    )),
                                ),
                            ),
                            Row(
                                w: 36.0,
                                h: 36.0,
                                shrink_0,
                                items_center,
                                justify_center,
                                bg: c.surface,
                                hover_bg: c.hover,
                                border: (
                                    1.0,
                                    if p.dp_input_open {
                                        c.border_strong
                                    } else {
                                        c.border
                                    },
                                ),
                                rounded: t.radius.md,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::InputToggle)),
                                accessible: eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    "Toggle subscription date calendar",
                                )
                                .expanded(p.dp_input_open),
                                child: Icon(
                                    IconKind::Calendar,
                                    size: 14.0,
                                    color: c.text_secondary,
                                ),
                            ),
                        ],
                    ),
                    if p.dp_input_open {
                        Column(
                            shadow_md,
                            child: Calendar(
                                p.dp_input_year,
                                p.dp_input_month,
                                selected_day: p.dp_input_day,
                                today: Some(13),
                                on_navigate: (
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::InputPrev)),
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::InputNext)),
                                ),
                                on_select_day: |i| {
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::InputDay(i)))
                                },
                            ),
                        )
                    }
                    Text(iso_hint, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_input = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_INPUT,
                child: self.example_frame(
                    arena,
                    "Input",
                    "Editable date text input synced bidirectionally with an inline Calendar popover trigger.",
                    input_body,
                ),
            )
        );
        let time_focused = self.focused_field == Some(FocusedField::DateTimeInput);
        let field = crate::fields_bridge::CustomField::new(
            arena,
            FocusedField::DateTimeInput,
            &p.dp_time_text,
            time_focused,
            eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Dp(
                crate::DpMsg::TimeFocus,
            ))),
        );
        let time_focused = field.focused;
        let time_txt = ui!(arena, t =>
            Text(&p.dp_time_text, color: c.text, size: t.type_scale.small, family: Mono)
        );
        if time_focused && !p.dp_time_text.is_empty() {
            field.bind(arena, t, time_txt);
        }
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
        let time_body = ui!(arena, t =>
            Column(
                gap: 8.0,
                children: [
                    Row(
                        items_start,
                        gap: t.space.md,
                        children: [
                            Column(
                                gap: 6.0,
                                children: [
                                    Label("Date"),
                                    // 6. Time Picker
                                    DatePicker(
                                        p.dp_time_year,
                                        p.dp_time_month,
                                        selected_day: p.dp_time_day,
                                        today: Some(13),
                                        placeholder: "Select date",
                                        trigger_width: 210.0,
                                        open: p.dp_time_open,
                                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Dp(
                                            crate::DpMsg::TimeToggle,
                                        )),
                                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Dp(
                                            crate::DpMsg::TimeToggle,
                                        )),
                                        on_navigate: (
                                            crate::Msg::Demo(crate::DemoMsg::Dp(
                                                crate::DpMsg::TimePrev,
                                            )),
                                            crate::Msg::Demo(crate::DemoMsg::Dp(
                                                crate::DpMsg::TimeNext,
                                            )),
                                        ),
                                        on_select_day: |i| {
                                            crate::Msg::Demo(crate::DemoMsg::Dp(
                                                crate::DpMsg::TimeDay(i),
                                            ))
                                        },
                                    ),
                                ],
                            ),
                            Column(
                                gap: 6.0,
                                children: [
                                    Label("Time"),
                                    Row(
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            Row(
                                                w: 118.0,
                                                h: 36.0,
                                                px: 10.0,
                                                items_center,
                                                gap: 6.0,
                                                bg: c.surface,
                                                hover_bg: c.hover,
                                                border: (
                                                    1.0,
                                                    if time_focused { c.accent } else { c.border },
                                                ),
                                                rounded: t.radius.md,
                                                on_click: eayui_core::Action::from_id(field.click),
                                                accessible: eayui_core::Accessible::new(
                                                    eayui_core::AccessRole::TextInput,
                                                    "Time",
                                                )
                                                .value(p.dp_time_text.as_str()),
                                                children: [
                                                    Icon(
                                                        IconKind::Clock,
                                                        size: 14.0,
                                                        color: c.text_muted,
                                                    ),
                                                    time_txt,
                                                ],
                                            ),
                                            Button(
                                                "-15m",
                                                variant: ButtonVariant::Outline,
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Demo(crate::DemoMsg::Dp(
                                                    crate::DpMsg::TimeDec,
                                                )),
                                            ),
                                            Button(
                                                "+15m",
                                                variant: ButtonVariant::Outline,
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Demo(crate::DemoMsg::Dp(
                                                    crate::DpMsg::TimeInc,
                                                )),
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Text(combined_ts, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_time = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_TIME,
                child: self.example_frame(
                    arena,
                    "Time Picker",
                    "Pair DatePicker with an editable HH:MM:SS time input and 15-minute quick steppers.",
                    time_body,
                ),
            )
        );

        let sec_nat = self.date_picker_natural_section(arena);
        let sec_rtl = self.date_picker_rtl_section(arena);

        vec![
            sec_comp, sec_basic, sec_range, sec_dob, sec_input, sec_time, sec_nat, sec_rtl,
        ]
    }
}
