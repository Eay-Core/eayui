use crate::DocsApp;
use crate::anchors::ANCHOR_DATE_PICKER_RTL;
use eayui_components::{CalendarDirection, DatePicker};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

impl DocsApp {
    pub(super) fn date_picker_rtl_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;
        let rtl_picker = DatePicker::new(p.dp_rtl_year, p.dp_rtl_month)
            .selected_day(p.dp_rtl_day)
            .today(Some(13))
            .placeholder("Select date (RTL)")
            .direction(CalendarDirection::Rtl)
            .trigger_width(256.0)
            .open(p.dp_rtl_open)
            .on_toggle(crate::Msg::Demo(crate::DemoMsg::Dp(
                crate::DpMsg::RtlToggle,
            )))
            .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Dp(
                crate::DpMsg::RtlToggle,
            )))
            .on_navigate(
                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlPrev)),
                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlNext)),
            )
            .on_select_day_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Dp(crate::DpMsg::RtlDay(i)))
            }))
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
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_DATE_PICKER_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Enable right-to-left calendar layout via .direction(CalendarDirection::Rtl).",
                rtl_body,
            ))
            .build(arena)
    }
}
