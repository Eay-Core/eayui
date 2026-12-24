use crate::anchors::{ANCHOR_DATE_PICKER_NATURAL, ANCHOR_DATE_PICKER_RTL};
use crate::previews::*;
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonVariant, Calendar, CalendarDirection, ControlSize, DatePicker, Icon, IconKind,
    Label, TextInput, format_date, parse_natural_date, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn date_picker_rtl_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: 6.0,
                children: [
                    Text(
                        "dir=\"rtl\"  |  Right-to-Left Date Picker",
                        color: c.text,
                        size: t.type_scale.small,
                        weight: Medium,
                    ),
                    DatePicker(
                        p.dp_rtl_year,
                        p.dp_rtl_month,
                        selected_day: p.dp_rtl_day,
                        today: Some(13),
                        placeholder: "Select date (RTL)",
                        direction: CalendarDirection::Rtl,
                        trigger_width: 256.0,
                        open: p.dp_rtl_open,
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlToggle)),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlToggle)),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlDay(i))),
                    ),
                    Text(
                        "Mirrors trigger icon order, month navigation arrows, and Sa..Su calendar columns.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Enable right-to-left calendar layout via .direction(CalendarDirection::Rtl).",
                    rtl_body,
                ),
            )
        )
    }

    pub(super) fn date_picker_natural_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;
        let nat_focused = self.focused_field == Some(FocusedField::DateNaturalInput);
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
        let nat_body = ui!(arena, t =>
            Column(
                gap: 8.0,
                children: [
                    Label("Schedule Date"),
                    Row(
                        w: 340.0,
                        items_center,
                        gap: 6.0,
                        children: [
                            Column(
                                grow: 1.0,
                                child: TextInput(
                                    &p.dp_nat_text,
                                    placeholder: "Tomorrow, in 2 days, next monday...",
                                    focused: nat_focused,
                                    field_id: crate::fields_bridge::fid(
                                        crate::FocusedField::DateNaturalInput,
                                    ),
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatFocus)),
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
                                    if p.dp_nat_open {
                                        c.border_strong
                                    } else {
                                        c.border
                                    },
                                ),
                                rounded: t.radius.md,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatToggle)),
                                accessible: eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    "Toggle natural language calendar",
                                )
                                .expanded(p.dp_nat_open),
                                child: Icon(
                                    IconKind::Calendar,
                                    size: 14.0,
                                    color: c.text_secondary,
                                ),
                            ),
                        ],
                    ),
                    Row(
                        gap: 6.0,
                        children: [
                            for (idx, phrase) in DP_NATURAL_PHRASES.iter().enumerate() {
                                let active = p.dp_nat_text.eq_ignore_ascii_case(phrase);
                                Button(
                                    *phrase,
                                    variant: if active {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatChip(
                                        idx,
                                    ))),
                                )
                            }
                        ],
                    ),
                    Text(
                        parsed_msg,
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                    if p.dp_nat_open {
                        Column(
                            shadow_md,
                            child: Calendar(
                                p.dp_nat_year,
                                p.dp_nat_month,
                                selected_day: p.dp_nat_day,
                                today: Some(13),
                                on_navigate: (
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatPrev)),
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatNext)),
                                ),
                                on_select_day: |i| {
                                    crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::NatDay(i)))
                                },
                            ),
                        )
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DATE_PICKER_NATURAL,
                child: self.example_frame(
                    arena,
                    "Natural Language Picker",
                    "Uses pure-Rust parse_natural_date(...) to parse phrases like \"In 2 days\" or \"Next Monday\" live.",
                    nat_body,
                ),
            )
        )
    }
}
