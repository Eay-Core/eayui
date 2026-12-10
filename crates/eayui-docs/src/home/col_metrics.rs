//! Column 5 of the Home bento showcase: Distribute Track, Analytics Sparkline, Notifications, and Power Usage.

use super::card_shell;
use super::state::{
    ACT_HOME_ANALYTICS_RANGE, ACT_HOME_NOTIF_SAVE, ACT_HOME_NOTIF_TOGGLE_BASE,
    ACT_HOME_POWER_BAR_BASE, ACT_HOME_RELEASE_START,
};
use crate::{ACT_NAV_CHARTS, DocsApp};
use eayui_components::{
    Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, ControlSize, Icon, IconKind,
    Spinner,
};
use eayui_core::{
    ActionId, GpuShape, NodeId, UiArena, div, text, text_bold, text_mono, text_semibold,
};

const ANALYTICS_SERIES: [(&str, &str, &str, [f32; 7]); 3] = [
    (
        "7D",
        "94.6K Visitors",
        "+6.4%",
        [0.58, 0.44, 0.50, 0.34, 0.42, 0.24, 0.18],
    ),
    (
        "30D",
        "418.2K Visitors",
        "+10.2%",
        [0.46, 0.32, 0.48, 0.62, 0.44, 0.58, 0.36],
    ),
    (
        "90D",
        "1.24M Visitors",
        "+24.8%",
        [0.70, 0.62, 0.52, 0.46, 0.38, 0.26, 0.16],
    ),
];

const NOTIF_ITEMS: [(&str, &str); 4] = [
    (
        "Transaction alerts",
        "Deposits, withdrawals, and transfers.",
    ),
    ("Security alerts", "Login attempts and account changes."),
    ("Goal milestones", "Updates at 25%, 50%, 75%, and 100%."),
    ("Market updates", "Daily portfolio summary and alerts."),
];

const POWER_HOURS: [(&str, f32, &str, &str); 8] = [
    ("6a", 24.0, "1.6 kW", "+0.2 kW"),
    ("8a", 34.0, "2.3 kW", "+0.9 kW"),
    ("10a", 46.0, "3.0 kW", "+2.1 kW"),
    ("12p", 56.0, "3.8 kW", "+3.2 kW"),
    ("2p", 52.0, "3.5 kW", "+2.8 kW"),
    ("4p", 48.0, "3.4 kW", "+1.2 kW"),
    ("6p", 60.0, "4.2 kW", "+0.4 kW"),
    ("8p", 38.0, "2.6 kW", "+0.0 kW"),
];

impl DocsApp {
    /// Builds Column 5 cards: Distribute Track, GPU SDF Analytics Sparkline, Notifications, and Power Usage.
    pub(super) fn render_home_col_metrics(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.render_card_distribute_track(arena),
            self.render_card_analytics(arena),
            self.render_card_notifications(arena),
            self.render_card_power_usage(arena),
        ]
    }

    fn render_card_distribute_track(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let icon_node: NodeId = match self.home.release_stage {
            1 => Spinner::new().size(18.0).color(c.text).build(arena, t),
            2 => Icon::new(IconKind::Check)
                .size(16.0)
                .color(c.success)
                .build(arena, t),
            _ => Icon::new(IconKind::Plus)
                .size(16.0)
                .color(c.text)
                .build(arena, t),
        };
        let emblem = div()
            .row()
            .w(36.0)
            .h(36.0)
            .items_center()
            .justify_center()
            .bg(c.elevated)
            .border(1.0, c.border_strong)
            .rounded(t.radius.md)
            .child(icon_node)
            .build(arena);

        let title = text_semibold(
            arena,
            match self.home.release_stage {
                1 => "Mastering audio...",
                2 => "Release Queued",
                _ => "Distribute Track",
            },
            c.text,
            t.type_scale.label,
        );
        let desc = text(
            arena,
            match self.home.release_stage {
                1 => "Encoding lossless stem & checking loudness.",
                2 => "Scheduled for Spotify, Apple Music & Bandcamp.",
                _ => "Upload your master to reach listeners everywhere.",
            },
            c.text_muted,
            t.type_scale.caption,
        );

        let target_prog = match self.home.release_stage {
            0 => 0.0,
            1 => 0.68,
            _ => 1.0,
        };
        let anim_prog = arena
            .animate_spring(0x484F_5245_0001, target_prog)
            .clamp(0.0, 1.0);

        let mut items = vec![emblem, title, desc];
        if anim_prog > 0.01 {
            let fill = div()
                .w((anim_prog * 188.0).clamp(6.0, 188.0))
                .h(4.0)
                .bg(if self.home.release_stage == 2 {
                    c.success
                } else {
                    c.accent
                })
                .rounded(t.radius.full)
                .build(arena);
            let bar = div()
                .row()
                .w(188.0)
                .h(4.0)
                .bg(c.elevated)
                .rounded(t.radius.full)
                .clip()
                .child(fill)
                .build(arena);
            items.push(bar);
        }

        let cta = Button::new(match self.home.release_stage {
            0 => "Create Release",
            1 => "Finish Upload",
            _ => "New Upload",
        })
        .variant(if self.home.release_stage == 2 {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        })
        .size(ButtonSize::Xs)
        .on_click(ACT_HOME_RELEASE_START)
        .build(arena, t);
        items.push(cta);

        let centered = div()
            .col()
            .w_full()
            .items_center()
            .gap(8.0)
            .py(4.0)
            .children(items)
            .build(arena);
        card_shell(arena, t, vec![centered])
    }

    fn render_card_analytics(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let (range_lbl, visitors, delta, pts) = ANALYTICS_SERIES[self.home.analytics_range % 3];
        let view_btn = Button::new("View Charts")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_click(ACT_NAV_CHARTS)
            .build(arena, t);
        let top_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Analytics", c.text, t.type_scale.label),
                view_btn,
            ])
            .build(arena);

        let metric_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_bold(arena, visitors, c.text, t.type_scale.body),
                        text_mono(arena, delta, c.success, t.type_scale.caption),
                    ])
                    .build(arena),
                text_mono(arena, range_lbl, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);

        // Smooth GPU SDF AreaTrap + Line sparkline with spring-morphed vertices!
        let mut morphed = [0.5_f32; 7];
        for (i, &target_y) in pts.iter().enumerate() {
            morphed[i] = arena
                .animate_spring(0x484F_414E_0000 ^ i as u64, target_y)
                .clamp(0.08, 0.92);
        }
        let seg_count = morphed.len() - 1;
        let chart_h = 56.0_f32;
        let top_fill = c.accent.with_alpha(0.28);
        let bot_fill = c.accent.with_alpha(0.02);
        let stroke_col = c.accent.lerp(c.text, 0.35);

        let mut segs = Vec::with_capacity(seg_count);
        for i in 0..seg_count {
            let y0 = morphed[i];
            let y1 = morphed[i + 1];
            let area = div()
                .absolute()
                .inset_all(0.0)
                .bg(top_fill)
                .gpu_shape(GpuShape::AreaTrap {
                    y0,
                    y1,
                    bottom_color: bot_fill,
                })
                .build(arena);
            let line = div()
                .absolute()
                .inset_all(0.0)
                .bg(stroke_col)
                .gpu_shape(GpuShape::Line {
                    p0: [0.0, y0],
                    p1: [1.0, y1],
                    thickness: 1.75,
                    dash: 0.0,
                })
                .build(arena);
            segs.push(
                div()
                    .grow(1.0)
                    .basis_0()
                    .h(chart_h)
                    .children([area, line])
                    .build(arena),
            );
        }

        let hover = arena.hover_factor(ACT_HOME_ANALYTICS_RANGE);
        let sparkline = div()
            .row()
            .w_full()
            .h(chart_h)
            .bg(c.elevated)
            .border(1.0, c.border.lerp(c.border_strong, hover))
            .rounded(t.radius.md)
            .clip()
            .on_click(ACT_HOME_ANALYTICS_RANGE)
            .children(segs)
            .build(arena);

        let hint = text(
            arena,
            "Click chart to cycle 7D · 30D · 90D",
            c.text_muted,
            t.type_scale.caption,
        );

        card_shell(arena, t, vec![top_row, metric_row, sparkline, hint])
    }

    fn render_card_notifications(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let active_count = self.home.notifs.iter().filter(|&&v| v).count();
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Notifications", c.text, t.type_scale.label),
                text_mono(
                    arena,
                    format!("{active_count}/4 on"),
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sub = text(
            arena,
            "Choose which email and push alerts you receive.",
            c.text_muted,
            t.type_scale.caption,
        );

        let mut rows = vec![hdr, sub];
        for (idx, &(title, desc)) in NOTIF_ITEMS.iter().enumerate() {
            let checked = if self.home.notifs[idx] {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            };
            let act = ACT_HOME_NOTIF_TOGGLE_BASE + idx as ActionId;
            let cb = Checkbox::new(checked)
                .label(title)
                .size(ControlSize::Sm)
                .on_click(act)
                .build(arena, t);
            let item = div()
                .col()
                .w_full()
                .gap(2.0)
                .children([cb, text(arena, desc, c.text_muted, t.type_scale.caption)])
                .build(arena);
            rows.push(item);
        }

        let save_btn = Button::new(if self.home.notifs_saved {
            "Preferences Saved"
        } else {
            "Save Preferences"
        })
        .variant(if self.home.notifs_saved {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        })
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_HOME_NOTIF_SAVE)
        .build(arena, t);
        rows.push(save_btn);

        card_shell(arena, t, rows)
    }

    fn render_card_power_usage(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let sel = self.home.power_selected.min(POWER_HOURS.len() - 1);
        let (sel_hr, _, using_kw, solar_kw) = POWER_HOURS[sel];

        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Power Usage", c.text, t.type_scale.label),
                text_mono(arena, sel_hr, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let sub = text(
            arena,
            "Whole Home · Click any hour",
            c.text_muted,
            t.type_scale.caption,
        );

        let mut bar_cols = Vec::with_capacity(POWER_HOURS.len());
        for (idx, &(hr, base_h, _, _)) in POWER_HOURS.iter().enumerate() {
            let act = ACT_HOME_POWER_BAR_BASE + idx as ActionId;
            let selected = idx == sel;
            let hover = arena.hover_factor(act);
            let target_h = base_h + if selected { 8.0 } else { 0.0 } + hover * 4.0;
            let anim_h = arena
                .animate_spring(0x484F_5057_0000 ^ idx as u64, target_h)
                .max(6.0);
            let col = if selected {
                c.accent
            } else {
                c.border_strong.lerp(c.text_secondary, hover * 0.7)
            };
            let bar = div().w_full().h(anim_h).bg(col).rounded(3.0).build(arena);
            let lbl = text_mono(
                arena,
                hr,
                if selected { c.text } else { c.text_muted },
                10.0,
            );
            bar_cols.push(
                div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .h(84.0)
                    .items_center()
                    .justify_end()
                    .gap(5.0)
                    .on_click(act)
                    .children([bar, lbl])
                    .build(arena),
            );
        }
        let chart = div()
            .row()
            .w_full()
            .items_end()
            .gap(4.0)
            .children(bar_cols)
            .build(arena);

        let stats = div()
            .row()
            .w_full()
            .justify_between()
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text(arena, "Currently Using", c.text_muted, t.type_scale.caption),
                        text_semibold(arena, using_kw, c.text, t.type_scale.body),
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_end()
                    .gap(2.0)
                    .children([
                        text(arena, "Solar Gen", c.text_muted, t.type_scale.caption),
                        text_semibold(arena, solar_kw, c.success, t.type_scale.body),
                    ])
                    .build(arena),
            ])
            .build(arena);

        card_shell(arena, t, vec![hdr, sub, chart, stats])
    }
}
