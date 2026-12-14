//! Token Convention (Surface / Foreground pairs with live WCAG 2.x contrast ratios)
//! and Complete Semantic Theme Tokens Reference Table.

use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Icon, IconKind, Separator};
use eayui_core::theme::contrast::contrast_ratio;
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_mono, text_no_wrap, text_semibold};

/// `(name, rust_field, swatch + optional pair, controls, used_by)`.
type TokenRow<'a> = (
    &'a str,
    &'a str,
    Option<(Rgba, Option<Rgba>)>,
    &'a str,
    &'a str,
);

impl DocsApp {
    /// Renders the **Token Convention** section explaining semantic surface/foreground
    /// pairs with live computed WCAG 2.x contrast ratio cards.
    pub(super) fn render_token_convention(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let heading = text_semibold(arena, "Token Convention", c.text, t.type_scale.heading);
        let desc = text(
            arena,
            "eayui follows semantic background and foreground pairs. The base token controls the surface colour and the paired foreground token controls text and icons sitting on that surface.",
            c.text_muted,
            t.type_scale.body,
        );

        let callout = div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .p(12.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(t.radius.md)
            .children([
                Icon::new(IconKind::Info).size(15.0).color(c.text_secondary).build(arena, t),
                div()
                    .grow(1.0)
                    .child(text(
                        arena,
                        "Tip: The background suffix is omitted for the surface role — e.g. primary pairs with primary-foreground (in Rust: colors.accent pairs with colors.on_accent, automatically contrast-derived by EayThemeBuilder).",
                        c.text_secondary,
                        t.type_scale.small,
                    ))
                    .build(arena),
            ])
            .build(arena);

        let pairs: [(&str, &str, Rgba, Rgba); 4] = [
            ("background / foreground", "canvas / text", c.canvas, c.text),
            (
                "card / card-foreground",
                "surface / text",
                c.surface,
                c.text,
            ),
            (
                "primary / primary-fg",
                "accent / on_accent",
                c.accent,
                c.on_accent,
            ),
            (
                "muted / muted-fg",
                "elevated / text_muted",
                c.elevated,
                c.text_muted,
            ),
        ];

        let pair_cards: Vec<NodeId> = pairs
            .iter()
            .map(|&(css_pair, rust_pair, bg, fg)| {
                let ratio = contrast_ratio(bg, fg);
                let grade = if ratio >= 7.0 {
                    ("AAA", BadgeTone::Success)
                } else if ratio >= 4.5 {
                    ("AA", BadgeTone::Accent)
                } else {
                    ("Large", BadgeTone::Warning)
                };
                let preview_pill = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(12.0)
                    .py(10.0)
                    .bg(bg)
                    .border(1.0, c.border_strong)
                    .rounded(t.radius.md)
                    .children([
                        text_semibold(arena, "Aa Hello", fg, 14.0),
                        text_mono(arena, format!("{ratio:.1}:1"), fg, 11.0),
                    ])
                    .build(arena);

                div()
                    .col()
                    .grow(1.0)
                    .min_w(180.0)
                    .gap(6.0)
                    .p(12.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children([
                        preview_pill,
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap(6.0)
                            .children([
                                text_mono(arena, css_pair, c.text, 11.0),
                                Badge::new(grade.0).tone(grade.1).build(arena, t),
                            ])
                            .build(arena),
                        text_mono(arena, rust_pair, c.text_muted, 10.5),
                    ])
                    .build(arena)
            })
            .collect();

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                heading,
                desc,
                callout,
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children(pair_cards)
                    .build(arena),
            ])
            .build(arena)
    }

    /// Renders the complete **Theme Tokens** reference table matching every semantic token
    /// in shadcn's Theming guide, with live colour swatches and live hex readouts.
    pub(super) fn render_theme_tokens_table(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let charts = t.colors.chart;

        let heading = text_semibold(arena, "Theme Tokens", c.text, t.type_scale.heading);
        let desc = text(
            arena,
            "Every semantic token below updates live when you change Base Color, Polarity, Accent, or Radius in the studio above.",
            c.text_muted,
            t.type_scale.body,
        );

        let token_rows: [TokenRow; 22] = [
            (
                "background / foreground",
                "colors.canvas / colors.text",
                Some((c.canvas, Some(c.text))),
                "Default app background and primary text colour.",
                "Page shell, page sections, default text.",
            ),
            (
                "card / card-foreground",
                "colors.surface / colors.text",
                Some((c.surface, Some(c.text))),
                "Elevated surfaces and content inside them.",
                "Card, dashboard panels, settings panels.",
            ),
            (
                "popover / popover-fg",
                "colors.elevated / colors.text",
                Some((c.elevated, Some(c.text))),
                "Floating surfaces and overlay content.",
                "Popover, DropdownMenu, ContextMenu, Tooltip.",
            ),
            (
                "primary / primary-fg",
                "colors.accent / colors.on_accent",
                Some((c.accent, Some(c.on_accent))),
                "High-emphasis actions and brand surfaces.",
                "Primary Button, selected states, badges, active accents.",
            ),
            (
                "secondary / secondary-fg",
                "colors.elevated / colors.text_secondary",
                Some((c.elevated, Some(c.text_secondary))),
                "Lower-emphasis filled actions and supporting surfaces.",
                "Secondary buttons, neutral badges, segmented pills.",
            ),
            (
                "muted / muted-fg",
                "colors.surface / colors.text_muted",
                Some((c.surface, Some(c.text_muted))),
                "Subtle surfaces and lower-emphasis content.",
                "Descriptions, placeholders, empty states, helper text.",
            ),
            (
                "accent / accent-fg",
                "colors.hover / colors.text",
                Some((c.hover, Some(c.text))),
                "Interactive hover, focus, and highlighted surfaces.",
                "Ghost buttons, menu highlights, hovered table rows.",
            ),
            (
                "destructive",
                "colors.danger",
                Some((c.danger, None)),
                "Destructive actions and error emphasis.",
                "Danger buttons, invalid states, destructive menu items.",
            ),
            (
                "info",
                "colors.info",
                Some((c.info, None)),
                "Informational status emphasis.",
                "BadgeTone::Info, Info toasts, banners, dialogs, treemap tiles.",
            ),
            (
                "border",
                "colors.border",
                Some((c.border, None)),
                "Default hairline borders and separators.",
                "Cards, menus, tables, separators, layout dividers.",
            ),
            (
                "input",
                "colors.border_strong",
                Some((c.border_strong, None)),
                "Form control borders and outline input edges.",
                "TextInput, TextArea, Select, Combobox, Outline controls.",
            ),
            (
                "ring",
                "colors.focus_ring",
                Some((c.focus_ring, None)),
                "Keyboard focus rings and active outlines.",
                "Buttons, inputs, checkboxes, switches, menus.",
            ),
            (
                "chart-1 ... chart-5",
                "colors.chart[0..5]",
                None,
                "5-stop theme chart palette; the default series and slice colours.",
                "Charts and chart-driven dashboard blocks.",
            ),
            (
                "sidebar / sidebar-fg",
                "colors.surface / colors.text",
                Some((c.surface, Some(c.text))),
                "Base sidebar surface and default sidebar text.",
                "Sidebar container and navigation groups.",
            ),
            (
                "sidebar-primary",
                "colors.accent / colors.on_accent",
                Some((c.accent, Some(c.on_accent))),
                "High-emphasis active items inside the sidebar.",
                "Active sidebar items, icon tiles, sidebar CTAs.",
            ),
            (
                "sidebar-accent",
                "colors.hover / colors.text",
                Some((c.hover, Some(c.text))),
                "Hover and open states inside the sidebar.",
                "Sidebar hover rows, collapsible triggers.",
            ),
            (
                "sidebar-border",
                "colors.border",
                Some((c.border, None)),
                "Sidebar-specific borders and internal dividers.",
                "Sidebar headers, rails, group dividers.",
            ),
            (
                "sidebar-ring",
                "colors.focus_ring",
                Some((c.focus_ring, None)),
                "Sidebar-specific keyboard focus rings.",
                "Focused controls and search inside the sidebar.",
            ),
            (
                "radius",
                "theme.radius (sm / md / lg / full)",
                None,
                "Base corner radius scale derived from --radius.",
                "Cards, buttons, inputs, popovers, derived radius-* tokens.",
            ),
            (
                "shadow",
                "theme.shadow (sm / md / lg)",
                None,
                "Elevation shadows: contact, floating, and modal depth.",
                "Slider thumbs, popovers, menus, toasts, modals, drawers.",
            ),
            (
                "motion",
                "theme.motion (fast / normal / slow, easing)",
                None,
                "Standard durations and easing curve.",
                "Animate, AnimateGroup, AnimatedSwitcher (normal_ms by default).",
            ),
            (
                "font",
                "theme.font (ui_family / line_height / heading_weight)",
                None,
                "UI face, line height, and title weight.",
                "All text (face + line height); Card, Modal, Drawer, dialog titles.",
            ),
        ];

        let mut rows: Vec<NodeId> = Vec::with_capacity(token_rows.len() * 2 + 1);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .gap(12.0)
            .px(12.0)
            .py(8.0)
            .bg(c.elevated)
            .children([
                div()
                    .w(220.0)
                    .shrink_0()
                    .child(text_semibold(
                        arena,
                        "Token & Rust Field",
                        c.text_secondary,
                        11.5,
                    ))
                    .build(arena),
                div()
                    .grow(1.0)
                    .min_w(140.0)
                    .child(text_semibold(
                        arena,
                        "What It Controls",
                        c.text_secondary,
                        11.5,
                    ))
                    .build(arena),
                div()
                    .grow(1.0)
                    .min_w(130.0)
                    .child(text_semibold(arena, "Used By", c.text_secondary, 11.5))
                    .build(arena),
            ])
            .build(arena);
        rows.push(hdr);

        for (name, rust_field, swatch_opt, controls, used_by) in token_rows {
            rows.push(Separator::horizontal().build(arena, t));
            let swatch_strip = if let Some((c1, c2_opt)) = swatch_opt {
                let mut dots = vec![
                    div()
                        .w(14.0)
                        .h(14.0)
                        .bg(c1)
                        .border(1.0, c.border_strong)
                        .rounded(t.radius.sm)
                        .build(arena),
                ];
                if let Some(c2) = c2_opt {
                    dots.push(
                        div()
                            .w(14.0)
                            .h(14.0)
                            .bg(c2)
                            .border(1.0, c.border_strong)
                            .rounded(t.radius.sm)
                            .build(arena),
                    );
                }
                let hex_raw = text_mono(arena, c1.to_hex_string(), c.text_muted, 10.0);
                dots.push(text_no_wrap(arena, hex_raw));
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children(dots)
                    .build(arena)
            } else if name.starts_with("chart-") {
                let dots: Vec<NodeId> = charts
                    .iter()
                    .map(|&col| {
                        div()
                            .w(12.0)
                            .h(12.0)
                            .bg(col)
                            .rounded(t.radius.sm)
                            .build(arena)
                    })
                    .collect();
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children(dots)
                    .build(arena)
            } else {
                let rad_raw = text_mono(
                    arena,
                    format!(
                        "{:.1} / {:.1} / {:.1}px",
                        t.radius.sm, t.radius.md, t.radius.lg
                    ),
                    c.text_muted,
                    10.5,
                );
                text_no_wrap(arena, rad_raw)
            };

            let col_token = div()
                .col()
                .w(220.0)
                .shrink_0()
                .gap(3.0)
                .children([
                    text_mono(arena, name, c.text, 11.5),
                    text_mono(arena, rust_field, c.text_muted, 10.0),
                    swatch_strip,
                ])
                .build(arena);

            let row = div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .gap(12.0)
                .px(12.0)
                .py(9.0)
                .hover_bg(c.hover)
                .children([
                    col_token,
                    div()
                        .grow(1.0)
                        .min_w(140.0)
                        .child(text(arena, controls, c.text_secondary, 11.5))
                        .build(arena),
                    div()
                        .grow(1.0)
                        .min_w(130.0)
                        .child(text(arena, used_by, c.text_muted, 11.5))
                        .build(arena),
                ])
                .build(arena);
            rows.push(row);
        }

        let table = div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(rows)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([heading, desc, table])
            .build(arena)
    }
}
