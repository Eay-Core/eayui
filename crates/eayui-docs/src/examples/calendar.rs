use crate::DocsApp;
use crate::anchors::{
    ANCHOR_CAL_BASIC, ANCHOR_CAL_CAPTION, ANCHOR_CAL_PERSIAN, ANCHOR_CAL_PRESETS, ANCHOR_CAL_RANGE,
    ANCHOR_CAL_TIMEZONE,
};
use crate::previews::*;
use eayui_components::{
    Button, ButtonVariant, Calendar, CalendarDirection, CalendarSystem, ControlSize, format_date,
    format_date_short, persian_month_name, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_calendar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let cd = &self.preview.cal_demo;

        // 1. Persian / Hijri / Jalali Calendar
        let (py, pm, pd) = cd.persian;
        let persian_lbl = pd
            .map(|d| format!("Selected Jalali date: {d} {} {py}", persian_month_name(pm)))
            .unwrap_or_else(|| "Select a Jalali date.".to_string());
        let persian_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 8.0,
                children: [
                    Calendar(
                        py,
                        pm,
                        calendar_system: CalendarSystem::Persian,
                        direction: CalendarDirection::Rtl,
                        selected_day: pd,
                        today: Some(23),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PersianPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PersianNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PersianDay(i))),
                    ),
                    Text(persian_lbl, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_persian = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_PERSIAN,
                child: self.example_frame(
                    arena,
                    "Persian / Hijri / Jalali Calendar",
                    "Uses .calendar_system(CalendarSystem::Persian) and RTL Saturday-first weekday columns.",
                    persian_body,
                ),
            )
        );

        // 2. Selected Date (With TimeZone)
        let (ty, tm, td) = cd.tz_date;
        let active_tz = CAL_TIMEZONES[cd.tz_idx % CAL_TIMEZONES.len()];
        let tz_summary = td
            .map(|d| format!("Selected: {} ({active_tz})", format_date(ty, tm, d)))
            .unwrap_or_else(|| format!("Timezone: {active_tz}"));
        let tz_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Row(
                        gap: 6.0,
                        children: [
                            for (idx, tz) in CAL_TIMEZONES.iter().enumerate() {
                                Button(
                                    *tz,
                                    variant: if idx == cd.tz_idx {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::Tz(
                                        idx,
                                    ))),
                                )
                            }
                        ],
                    ),
                    Calendar(
                        ty,
                        tm,
                        selected_day: td,
                        today: Some(13),
                        time_zone: active_tz,
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TzPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TzNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TzDay(i))),
                    ),
                    Text(
                        tz_summary,
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                ],
            )
        );
        let sec_tz = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_TIMEZONE,
                child: self.example_frame(
                arena,
                "Selected Date (With TimeZone)",
                "Pass .time_zone(...) so dates stay anchored cleanly to the user's selected timezone without day-offset drift.",
                tz_body,
                ),
            )
        );

        // 3. Basic
        let (by, bm, bd) = cd.basic;
        let basic_cal = ui!(arena, t =>
            Calendar(
                by,
                bm,
                selected_day: bd,
                today: Some(13),
                on_navigate: (
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BasicPrev)),
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BasicNext)),
                ),
                on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BasicDay(i))),
            )
        );
        let sec_basic = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_BASIC,
                child: self.example_frame(
                    arena,
                    "Basic",
                    "A clean bordered single-month calendar with real weekday alignment and clickable day selection.",
                    basic_cal,
                ),
            )
        );

        // 4. Range Calendar (dual month layout)
        let (ry, rm) = cd.range_ym;
        let (next_y, next_m) = if rm >= 12 { (ry + 1, 1) } else { (ry, rm + 1) };
        let range_txt = if cd.range_selecting_end {
            "Click an end day in the left month to complete the range.".to_string()
        } else if let Some((a, b)) = cd.range {
            format!(
                "Range ({} days): {} - {}",
                b.saturating_sub(a) + 1,
                format_date_short(ry, rm, a),
                format_date_short(ry, rm, b),
            )
        } else {
            "Click any day to start selecting a date range.".to_string()
        };
        let range_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Row(
                        items_start,
                        gap: t.space.md,
                        children: [
                            Calendar(
                                ry,
                                rm,
                                selected_range: cd.range,
                                today: Some(13),
                                on_navigate: (
                                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RangePrev)),
                                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RangeNext)),
                                ),
                                on_select_day: |i| {
                                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RangeDay(
                                        i,
                                    )))
                                },
                            ),
                            Calendar(
                                next_y,
                                next_m,
                                on_navigate: (
                                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RangePrev)),
                                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RangeNext)),
                                ),
                            ),
                        ],
                    ),
                    Text(
                        range_txt,
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                ],
            )
        );
        let sec_range = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_RANGE,
                child: self.example_frame(
                    arena,
                    "Range Calendar",
                    "Use .selected_range(...) to highlight start/end endpoints and an accented in-range band.",
                    range_body,
                ),
            )
        );

        // 5. Month and Year Selector
        let (cy, cm, cd_day) = cd.caption;
        let cap_cal = ui!(arena, t =>
            Calendar(
                cy,
                cm,
                selected_day: cd_day,
                today: Some(13),
                caption_dropdowns: (
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::CapPrevY)),
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::CapNextY)),
                ),
                on_navigate: (
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::CapPrevM)),
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::CapNextM)),
                ),
                on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::CapDay(i))),
            )
        );
        let sec_caption = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_CAPTION,
                child: self.example_frame(
                    arena,
                    "Month and Year Selector",
                    "Use .caption_dropdowns(prev_year, next_year) to render interactive Month and Year controls in the caption.",
                    cap_cal,
                ),
            )
        );

        // 6. Presets
        let (pry, prm, prd) = cd.presets;
        let preset_labels = ["Today", "Tomorrow", "In 3 days", "In a week", "In 2 weeks"];
        let preset_summary = prd
            .map(|d| format!("Selected: {}", format_date(pry, prm, d)))
            .unwrap_or_else(|| "Pick a preset or day.".to_string());
        let preset_card = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Calendar(
                        pry,
                        prm,
                        selected_day: prd,
                        today: Some(13),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PresetPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PresetNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::PresetDay(i))),
                    ),
                    Row(
                        gap: 6.0,
                        children: [
                            for (idx, lbl) in preset_labels.iter().enumerate() {
                                Button(
                                    *lbl,
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Cal(
                                        crate::CalMsg::PresetBtn(idx),
                                    )),
                                )
                            }
                        ],
                    ),
                    Text(preset_summary, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_presets = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_PRESETS,
                child: self.example_frame(
                    arena,
                    "Presets",
                    "Pair Calendar with quick-jump offset buttons powered by add_days(...).",
                    preset_card,
                ),
            )
        );

        let mut sections = vec![
            sec_persian,
            sec_tz,
            sec_basic,
            sec_range,
            sec_caption,
            sec_presets,
        ];
        sections.extend(self.examples_calendar_extra(arena));
        sections
    }
}
