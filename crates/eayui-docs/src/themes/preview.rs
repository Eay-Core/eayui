//! Live Component, Surface Elevation, Chart (`chart-1..5`), and Mini Sidebar preview matrix.

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Chart, ChartFillPattern, ChartKind, ChartSeries,
    Checkbox, CheckboxState, ControlSize, Icon, IconKind, ProgressBar, Switch, TextInput,
};
use eayui_core::{NodeId, UiArena, div, text_medium, text_mono, text_no_wrap, text_semibold};

impl DocsApp {
    /// Renders the live interactive Component, Surface Elevation, Chart (`chart-1..5`),
    /// and Mini Sidebar token preview matrix.
    pub(super) fn render_theme_live_preview(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;
        let wide = arena.viewport_width >= 1040.0;

        let primary_lbl = if ts.preview_clicks == 0 {
            "Primary Action".to_string()
        } else {
            format!("Clicked ({})", ts.preview_clicks)
        };
        let btn_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children([
                Button::new(primary_lbl)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThPreviewBtnClick,
                    ))
                    .build(arena, t),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Button::new("Outline")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Button::new("Destructive")
                    .variant(ButtonVariant::Danger)
                    .size(ControlSize::Sm)
                    .build(arena, t),
            ])
            .build(arena);

        let badge_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children([
                Badge::new("Primary")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, t),
                Badge::new("Destructive")
                    .tone(BadgeTone::Danger)
                    .build(arena, t),
            ])
            .build(arena);

        let toggle_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(14.0)
            .children([
                Switch::new("Semantic Tokens", ts.preview_switch_on)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThPreviewSwitch,
                    ))
                    .build(arena, t),
                Checkbox::new(if ts.preview_checked {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                })
                .label("Derived Focus Ring")
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(
                    crate::page_msg::MiscPageMsg::ThPreviewCheck,
                ))
                .build(arena, t),
            ])
            .build(arena);

        let focused_input = TextInput::new("bg-background text-foreground")
            .placeholder("Token preview...")
            .focused(true)
            .build(arena, t);

        let progress_val = if ts.preview_switch_on { 0.78 } else { 0.34 };
        let prog_anim = arena
            .animate_spring(0x5448_454D_0001, progress_val)
            .clamp(0.0, 1.0);
        let prog = ProgressBar::new(280.0, prog_anim).build(arena, t);

        let layers = [
            ("canvas", c.canvas),
            ("surface", c.surface),
            ("elevated", c.elevated),
            ("hover", c.hover),
        ];
        let layer_tiles: Vec<NodeId> = layers
            .iter()
            .map(|&(name, col)| {
                div()
                    .col()
                    .grow(1.0)
                    .min_w(64.0)
                    .gap(4.0)
                    .p(8.0)
                    .bg(col)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        text_medium(arena, name, c.text, 11.0),
                        text_mono(arena, col.to_hex_string(), c.text_muted, 10.0),
                    ])
                    .build(arena)
            })
            .collect();

        let left_card = div()
            .col()
            .grow(1.0)
            .min_w(280.0)
            .gap(12.0)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                text_semibold(
                    arena,
                    "Controls, Focus Ring & Surfaces",
                    c.text,
                    t.type_scale.label,
                ),
                btn_row,
                badge_row,
                toggle_row,
                focused_input,
                prog,
                text_medium(arena, "Surface Elevation Hierarchy", c.text_secondary, 11.5),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(layer_tiles)
                    .build(arena),
            ])
            .build(arena);

        let palette = t.colors.chart;
        let chart_swatches: Vec<NodeId> = palette
            .iter()
            .enumerate()
            .map(|(i, &col)| {
                let lbl_raw = text_mono(arena, format!("chart-{}", i + 1), c.text_secondary, 10.5);
                let lbl = text_no_wrap(arena, lbl_raw);
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(5.0)
                    .px(7.0)
                    .py(3.0)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .children([
                        div()
                            .w(8.0)
                            .h(8.0)
                            .bg(col)
                            .rounded(t.radius.full)
                            .build(arena),
                        lbl,
                    ])
                    .build(arena)
            })
            .collect();

        let chart_kind = match ts.preview_tab {
            1 => ChartKind::Area,
            2 => ChartKind::Line,
            _ => ChartKind::Bar,
        };
        let chart_tabs: Vec<NodeId> = ["Bar", "Area", "Line"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if ts.preview_tab == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThPreviewTabBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let s1 = ChartSeries::new("Desktop", palette[0], [64.0, 82.0, 74.0, 96.0, 88.0]);
        let s2 = ChartSeries::new("Mobile", palette[1], [42.0, 58.0, 61.0, 72.0, 69.0]);
        let live_chart = Chart::multi_series(["Jan", "Feb", "Mar", "Apr", "May"], [s1, s2])
            .kind(chart_kind)
            .pattern(ChartFillPattern::Gradient)
            .id(5490)
            .size(310.0, 118.0)
            .build(arena, t);

        let sb_items = [
            ("Overview", IconKind::Grid),
            ("Design Tokens", IconKind::Sparkles),
            ("Typography", IconKind::File),
            ("Preferences", IconKind::Settings),
        ];
        let sb_rows: Vec<NodeId> = sb_items
            .iter()
            .enumerate()
            .map(|(i, &(lbl, ic))| {
                let active = ts.preview_sidebar_idx == i;
                let bg = if active { c.accent } else { c.surface };
                let fg = if active {
                    c.on_accent
                } else {
                    c.text_secondary
                };
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(10.0)
                    .py(6.0)
                    .bg(bg)
                    .hover_bg(if active { c.accent_hover } else { c.hover })
                    .rounded(t.radius.sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThPreviewSidebarBase((i as u64) as usize),
                    ))
                    .children([
                        Icon::new(ic).size(12.0).color(fg).build(arena, t),
                        text_medium(arena, lbl, fg, 11.5),
                    ])
                    .build(arena)
            })
            .collect();

        let mini_sidebar = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(sb_rows)
            .build(arena);

        let right_card = div()
            .col()
            .grow(1.0)
            .min_w(280.0)
            .gap(10.0)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .children([
                        text_semibold(arena, "Chart & Sidebar Tokens", c.text, t.type_scale.label),
                        div().row().gap(2.0).children(chart_tabs).build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(5.0)
                    .children(chart_swatches)
                    .build(arena),
                live_chart,
                text_medium(
                    arena,
                    "Sidebar Token Preview (Click items)",
                    c.text_secondary,
                    11.5,
                ),
                mini_sidebar,
            ])
            .build(arena);

        let mut grid = div().w_full().gap(t.space.md);
        grid = if wide { grid.row() } else { grid.col() };
        grid.children([left_card, right_card]).build(arena)
    }
}
