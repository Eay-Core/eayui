use crate::DocsApp;
use crate::anchors::{
    ANCHOR_CAL_BOOKED, ANCHOR_CAL_CUSTOM_DAYS, ANCHOR_CAL_RTL, ANCHOR_CAL_TIME,
    ANCHOR_CAL_WEEK_NUMBERS,
};
use crate::previews::*;
use eayui_components::{
    Button, ButtonVariant, Calendar, CalendarDirection, ControlSize, Icon, IconKind, format_date,
    ui,
};
use eayui_core::{NodeId, UiArena};

fn fmt_hms(mins: u32) -> String {
    let m = mins % (24 * 60);
    format!("{:02}:{:02}:00", m / 60, m % 60)
}

impl DocsApp {
    pub(super) fn examples_calendar_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let cd = &self.preview.cal_demo;

        // 7. Date and Time Picker
        let (dty, dtm, dtd) = cd.time_date;
        let build_time_row =
            |arena: &mut UiArena, label: &str, mins: u32, dec_act, inc_act| -> NodeId {
                ui!(arena, t =>
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        children: [
                            Text(
                                label,
                                color: c.text_secondary,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            Row(
                                items_center,
                                gap: 6.0,
                                children: [
                                    Row(
                                        w: 116.0,
                                        h: 30.0,
                                        px: 8.0,
                                        items_center,
                                        gap: 6.0,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        rounded: t.radius.sm,
                                        children: [
                                            Icon(IconKind::Clock, size: 13.0, color: c.text_muted),
                                            Text(
                                                fmt_hms(mins),
                                                color: c.text,
                                                size: t.type_scale.caption,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                    Button(
                                        "-15m",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: dec_act,
                                    ),
                                    Button(
                                        "+15m",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: inc_act,
                                    ),
                                ],
                            ),
                        ],
                    )
                )
            };
        let dt_summary = dtd
            .map(|d| {
                format!(
                    "Window: {}  ({} - {})",
                    format_date(dty, dtm, d),
                    fmt_hms(cd.time_start_min),
                    fmt_hms(cd.time_end_min),
                )
            })
            .unwrap_or_else(|| "Select a day and time range.".to_string());
        let dt_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Calendar(
                        dty,
                        dtm,
                        selected_day: dtd,
                        today: Some(13),
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimePrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeDay(i))),
                    ),
                    Column(
                        w: 292.0,
                        gap: 8.0,
                        p: t.space.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.lg,
                        children: [
                            build_time_row(
                                arena,
                                "Start Time",
                                cd.time_start_min,
                                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeStartDec)),
                                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeStartInc)),
                            ),
                            build_time_row(
                                arena,
                                "End Time",
                                cd.time_end_min,
                                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeEndDec)),
                                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::TimeEndInc)),
                            ),
                        ],
                    ),
                    Text(dt_summary, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_time = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_TIME,
                child: self.example_frame(
                    arena,
                    "Date and Time Picker",
                    "Combine Calendar with Start Time and End Time controls for appointment scheduling.",
                    dt_body,
                ),
            )
        );

        // 8. Booked dates
        let (bky, bkm, bkd) = cd.booked;
        let booked_hint = bkd
            .map(|d| {
                format!(
                    "Available date chosen: {}  (days 6-7, 14-16, 22-23 are booked)",
                    format_date(bky, bkm, d)
                )
            })
            .unwrap_or_else(|| {
                "Booked days render with a strikethrough and ignore clicks.".to_string()
            });
        let booked_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 8.0,
                children: [
                    Calendar(
                        bky,
                        bkm,
                        selected_day: bkd,
                        today: Some(13),
                        booked_days: CAL_BOOKED_DAYS,
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BookedPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BookedNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::BookedDay(i))),
                    ),
                    Text(booked_hint, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        let sec_booked = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_BOOKED,
                child: self.example_frame(
                    arena,
                    "Booked Dates",
                    "Pass .booked_days([...]) to strike through unavailable dates and disable selection.",
                    booked_body,
                ),
            )
        );

        // 9. Custom Cell Size (with nightly rate subtitles)
        let (csy, csm, csd) = cd.custom_date;
        let size_tiers = [
            ("Compact 32px", 32.0_f32),
            ("Comfortable 42px", 42.0),
            ("Spacious 48px", 48.0),
        ];
        let active_cell_sz = size_tiers[cd.custom_size_idx % size_tiers.len()].1;
        let prices: Vec<(u32, &'static str)> = (1..=31)
            .map(|d| {
                let price = if d % 7 == 0 || d % 7 == 6 {
                    "$149"
                } else if d % 5 == 0 {
                    "$129"
                } else {
                    "$99"
                };
                (d, price)
            })
            .collect();
        let mut custom_cal_b = Calendar::new(csy, csm)
            .selected_day(csd)
            .today(Some(13))
            .cell_size(active_cell_sz)
            .on_navigate(
                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::SizePrev)),
                crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::SizeNext)),
            )
            .on_select_day(|i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::SizeDay(i))));
        if active_cell_sz >= 40.0 {
            custom_cal_b = custom_cal_b.cell_subtitles(prices);
        }
        let custom_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Row(
                        gap: 6.0,
                        children: [
                            for (idx, (lbl, _)) in size_tiers.iter().enumerate() {
                                Button(
                                    *lbl,
                                    variant: if idx == cd.custom_size_idx {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::Size(
                                        idx,
                                    ))),
                                )
                            }
                        ],
                    ),
                    custom_cal_b,
                    Text(
                        "Use .cell_size(px) and optional .cell_subtitles(...) for pricing calendars and roomy touch targets.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_custom = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_CUSTOM_DAYS,
                child: self.example_frame(
                    arena,
                    "Custom Cell Size",
                    "Scale day cells dynamically with .cell_size(...) and embed rich subtitles like nightly rates.",
                    custom_body,
                ),
            )
        );

        // 10. Week Numbers
        let (wy, wm, wd) = cd.week;
        let week_cal = ui!(arena, t =>
            Calendar(
                wy,
                wm,
                selected_day: wd,
                today: Some(13),
                show_week_numbers: true,
                on_navigate: (
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::WeekPrev)),
                    crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::WeekNext)),
                ),
                on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::WeekDay(i))),
            )
        );
        let sec_week = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_WEEK_NUMBERS,
                child: self.example_frame(
                    arena,
                    "Week Numbers",
                    "Set .show_week_numbers(true) to display a leading Wk column calculated with week_of_year(...).",
                    week_cal,
                ),
            )
        );

        // 11. RTL
        let (ry, rm, rd) = cd.rtl;
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: 8.0,
                children: [
                    Text(
                        "dir=\"rtl\"  |  Right-to-Left Calendar",
                        color: c.text,
                        size: t.type_scale.small,
                        weight: Medium,
                    ),
                    Calendar(
                        ry,
                        rm,
                        selected_day: rd,
                        today: Some(13),
                        direction: CalendarDirection::Rtl,
                        show_week_numbers: true,
                        on_navigate: (
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RtlPrev)),
                            crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RtlNext)),
                        ),
                        on_select_day: |i| crate::Msg::Demo(crate::DemoMsg::Cal(crate::CalMsg::RtlDay(i))),
                    ),
                    Text(
                        "Mirrors navigation buttons, Sa..Su weekday order, day flow, and trailing week-number column.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_rtl = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CAL_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Enable full right-to-left calendar mirroring via .direction(CalendarDirection::Rtl).",
                    rtl_body,
                ),
            )
        );

        vec![sec_time, sec_booked, sec_custom, sec_week, sec_rtl]
    }
}
