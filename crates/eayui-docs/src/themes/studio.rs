//! Interactive Visual Theme Studio customizer panel.

use super::state::*;
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Separator};
use eayui_core::{
    BaseColor, Gradient, NamedTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

impl DocsApp {
    /// Renders the interactive `shadcn/create`-inspired Visual Theme Customizer
    /// with Appearance, 7 Base Colors, 8 Accent Swatches, 6 Radius presets, and
    /// a tabbed live code exporter (`Rust | TOML | CSS`).
    pub(super) fn render_theme_customizer(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;

        let hdr_left = div()
            .col()
            .gap(2.0)
            .children([
                text_semibold(arena, "Visual Theme Studio", c.text, t.type_scale.heading),
                text(
                    arena,
                    "Pick a base palette, accent, polarity, and --radius. Changes apply live to every component across the entire app.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        let reset_btn = Button::new("Reset Defaults")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThReset))
            .build(arena, t);

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([hdr_left, reset_btn])
            .build(arena);

        // --- Row 1: Appearance (Dark / Light / System) ---
        let follow = ts.adv.follow_system;
        let dark_btn = Button::new("Dark")
            .leading_icon(IconKind::Moon)
            .variant(if ts.mode.is_dark() && !follow {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThModeDark))
            .build(arena, t);
        let light_btn = Button::new("Light")
            .leading_icon(IconKind::Sun)
            .variant(if !ts.mode.is_dark() && !follow {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThModeLight))
            .build(arena, t);

        let system_btn = Button::new("System")
            .leading_icon(IconKind::Settings)
            .variant(if follow {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Page(crate::PageMsg::Misc(
                crate::page_msg::MiscPageMsg::ThModeSystem,
            )))
            .build(arena, t);
        let active_summary = Badge::new(format!(
            "{} • {} • {}",
            ts.base_color.label(),
            ts.mode.label(),
            RADIUS_PRESETS[ts.radius_idx.min(RADIUS_PRESETS.len() - 1)].css_rem
        ))
        .tone(BadgeTone::Neutral)
        .build(arena, t);

        let mode_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([dark_btn, light_btn, system_btn])
                    .build(arena),
                active_summary,
            ])
            .build(arena);

        // --- Row 2: 7 Base Colors ---
        let base_btns: Vec<NodeId> = BaseColor::ALL
            .iter()
            .enumerate()
            .map(|(i, &bc)| {
                let is_active = ts.base_color == bc;
                let ramp = bc.colors(ts.mode);
                let dot_a = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(ramp.surface)
                    .border(1.0, ramp.border_strong)
                    .rounded(t.radius.full)
                    .build(arena);
                let dot_b = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(bc.swatch())
                    .rounded(t.radius.full)
                    .build(arena);
                let lbl_raw = text_medium(
                    arena,
                    bc.label(),
                    if is_active { c.text } else { c.text_secondary },
                    t.type_scale.caption,
                );
                let lbl = text_no_wrap(arena, lbl_raw);
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .bg(if is_active { c.elevated } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(
                        if is_active { 1.5 } else { 1.0 },
                        if is_active { c.accent } else { c.border },
                    )
                    .rounded(t.radius.md)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThBaseColorBase((i as u64) as usize),
                    ))
                    .children([dot_a, dot_b, lbl])
                    .build(arena)
            })
            .collect();

        // --- Named theme recipes (core `NamedTheme`) ---
        let named_btns: Vec<NodeId> = NamedTheme::ALL
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let is_active =
                    ts.base_color == n.base() && ts.adv.custom_accent == Some(n.accent());
                let dot = div()
                    .w(12.0)
                    .h(12.0)
                    .bg_gradient(Gradient::linear_stops(
                        135.0,
                        &[n.accent(), n.base().swatch()],
                    ))
                    .rounded(t.radius.full)
                    .build(arena);
                let lbl_raw = text_medium(
                    arena,
                    n.label(),
                    if is_active { c.text } else { c.text_secondary },
                    t.type_scale.caption,
                );
                let lbl = text_no_wrap(arena, lbl_raw);
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .bg(if is_active { c.elevated } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(
                        if is_active { 1.5 } else { 1.0 },
                        if is_active { c.accent } else { c.border },
                    )
                    .rounded(t.radius.md)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThNamedBase(
                        (i as u64) as usize,
                    )))
                    .children([dot, lbl])
                    .build(arena)
            })
            .collect();

        // --- Row 3: 8 Primary / Accent Swatches ---
        let accent_btns: Vec<NodeId> = ACCENT_PRESETS
            .iter()
            .enumerate()
            .map(|(i, preset)| {
                let is_active = ts.accent_idx == i;
                let dot_col = if i == 0 {
                    ts.base_color.colors(ts.mode).accent
                } else {
                    preset.swatch
                };
                let dot = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(dot_col)
                    .border(1.0, c.border_strong)
                    .rounded(t.radius.full)
                    .build(arena);
                let lbl_raw = text_medium(
                    arena,
                    preset.name,
                    if is_active { c.text } else { c.text_secondary },
                    t.type_scale.caption,
                );
                let lbl = text_no_wrap(arena, lbl_raw);
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .bg(if is_active { c.elevated } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(
                        if is_active { 1.5 } else { 1.0 },
                        if is_active { c.accent } else { c.border },
                    )
                    .rounded(t.radius.md)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThAccentBase((i as u64) as usize),
                    ))
                    .children([dot, lbl])
                    .build(arena)
            })
            .collect();

        // --- Row 4: 6 Base Radius Presets ---
        let radius_btns: Vec<NodeId> = RADIUS_PRESETS
            .iter()
            .enumerate()
            .map(|(i, rp)| {
                let is_active = ts.radius_idx == i;
                Button::new(format!("{} ({:.0}px)", rp.label, rp.base_px))
                    .variant(if is_active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThRadiusBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        // --- Inline Export Code Box (Rust | TOML | CSS) ---
        let export_tabs: Vec<NodeId> = ["Rust Builder", "theme.toml", "CSS Variables"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if ts.export_tab == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThExportTabBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let copy_btn = Button::new(if ts.copied_export {
            "Copied!"
        } else {
            "Copy Code"
        })
        .leading_icon(if ts.copied_export {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(if ts.copied_export {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Outline
        })
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThCopyExport))
        .build(arena, t);

        let code_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .bg(c.elevated)
            .children([
                div()
                    .row()
                    .wrap()
                    .gap(4.0)
                    .children(export_tabs)
                    .build(arena),
                copy_btn,
            ])
            .build(arena);

        let snippet_lines: Vec<NodeId> = self
            .theme_export_snippet(ts.export_tab)
            .lines()
            .map(|ln| {
                let col = if ln.trim_start().starts_with('#') || ln.trim_start().starts_with("//") {
                    c.text_muted
                } else {
                    c.text_secondary
                };
                text_mono(arena, if ln.is_empty() { " " } else { ln }, col, 11.5)
            })
            .collect();

        let code_box = div()
            .col()
            .w_full()
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([
                code_bar,
                Separator::horizontal().build(arena, t),
                div()
                    .col()
                    .w_full()
                    .gap(3.0)
                    .p(12.0)
                    .children(snippet_lines)
                    .build(arena),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                header,
                Separator::horizontal().build(arena, t),
                text_medium(arena, "Appearance", c.text_secondary, t.type_scale.caption),
                mode_row,
                text_medium(
                    arena,
                    "Named Themes (EayTheme::named)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(named_btns)
                    .build(arena),
                text_medium(
                    arena,
                    "Base Color (7 Official Palettes)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(base_btns)
                    .build(arena),
                text_medium(
                    arena,
                    "Primary / Accent Token",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(accent_btns)
                    .build(arena),
                text_medium(
                    arena,
                    "Base Radius (--radius)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(radius_btns)
                    .build(arena),
                code_box,
            ])
            .build(arena)
    }
}
