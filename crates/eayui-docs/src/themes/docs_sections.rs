//! Theming documentation sections: Radius Scale visualizer, interactive 7 Base Colors
//! gallery, Adding New Tokens guide, and collapsible Default Theme Scaffold.

use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Separator};
use eayui_core::{
    BaseColor, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap, text_semibold,
};

impl DocsApp {
    /// Renders the **Radius Scale** section demonstrating `--radius` single-source
    /// proportional derivation (`0.6x`, `0.8x`, `1.0x`, `1.4x`, `1.8x`, `full`).
    pub(super) fn render_radius_scale_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let r = t.radius;

        let heading = text_semibold(arena, "Radius Scale", c.text, t.type_scale.heading);
        let desc = text(
            arena,
            "A single base radius (--radius / RadiusScale::from_base) drives the entire corner scale so buttons, inputs, cards, and modals stay visually harmonious.",
            c.text_muted,
            t.type_scale.body,
        );

        let steps = [
            ("radius-sm", "0.6× base", r.sm),
            ("radius-md", "0.8× base", r.md),
            ("radius-lg", "1.0× base", r.lg),
            ("radius-xl", "1.4× base", r.xl()),
            ("radius-2xl", "1.8× base", r.xxl()),
            ("radius-full", "pill / circle", 22.0),
        ];

        let tiles: Vec<NodeId> = steps
            .iter()
            .map(|&(name, formula, px)| {
                let sample_box = div()
                    .w(56.0)
                    .h(44.0)
                    .bg(c.elevated)
                    .border(1.5, c.accent)
                    .rounded(px)
                    .build(arena);
                let val_txt = if name == "radius-full" {
                    "9999px".to_string()
                } else {
                    format!("{px:.1}px")
                };
                div()
                    .col()
                    .grow(1.0)
                    .min_w(110.0)
                    .items_center()
                    .gap(6.0)
                    .p(12.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children([
                        sample_box,
                        text_mono(arena, name, c.text, 11.0),
                        text(arena, formula, c.text_muted, 10.5),
                        Badge::new(val_txt).tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena)
            })
            .collect();

        let formula_snippet = "let theme = EayTheme::from_base_color(BaseColor::Zinc, ThemeMode::Dark)\n    .to_builder()\n    .base_radius(10.0) // sm=6px, md=8px, lg=10px, xl=14px, 2xl=18px\n    .build()?;";
        let code =
            self.render_code_block(arena, "RadiusScale::from_base(10.0)", formula_snippet, true);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                heading,
                desc,
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children(tiles)
                    .build(arena),
                code,
            ])
            .build(arena)
    }

    /// Renders the **Base Colors** gallery (`Neutral`, `Stone`, `Zinc`, `Mauve`,
    /// `Olive`, `Mist`, `Taupe`). Clicking any card activates that palette live.
    pub(super) fn render_base_colors_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;

        let heading = text_semibold(arena, "Base Colors", c.text, t.type_scale.heading);
        let desc = text(
            arena,
            "All 7 built-in neutral base colour families are built directly into eayui-core with paired Dark and Light ramps. Click any palette card below to apply it live.",
            c.text_muted,
            t.type_scale.body,
        );

        let cards: Vec<NodeId> = BaseColor::ALL
            .iter()
            .enumerate()
            .map(|(i, &bc)| {
                let is_active = ts.base_color == bc;
                let ramp = bc.colors(ts.mode);
                let stops = [
                    ramp.canvas,
                    ramp.surface,
                    ramp.elevated,
                    ramp.border_strong,
                    ramp.text_muted,
                    ramp.text,
                ];
                let strip: Vec<NodeId> = stops
                    .iter()
                    .map(|&col| {
                        div()
                            .grow(1.0)
                            .h(22.0)
                            .bg(col)
                            .border(1.0, ramp.border)
                            .rounded(t.radius.sm)
                            .build(arena)
                    })
                    .collect();

                let top_row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .children([
                        text_semibold(arena, bc.label(), c.text, t.type_scale.small),
                        if is_active {
                            Badge::new("Active").tone(BadgeTone::Accent).build(arena, t)
                        } else {
                            let slug_raw = text_mono(arena, bc.slug(), c.text_muted, 10.5);
                            text_no_wrap(arena, slug_raw)
                        },
                    ])
                    .build(arena);

                div()
                    .col()
                    .grow(1.0)
                    .min_w(180.0)
                    .gap(8.0)
                    .p(12.0)
                    .bg(if is_active { c.elevated } else { c.surface })
                    .hover_bg(c.hover)
                    .border(
                        if is_active { 1.5 } else { 1.0 },
                        if is_active { c.accent } else { c.border },
                    )
                    .rounded(t.radius.lg)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThBaseColorBase((i as u64) as usize),
                    ))
                    .children([
                        top_row,
                        text(arena, bc.undertone(), c.text_muted, 11.0),
                        div().row().w_full().gap(4.0).children(strip).build(arena),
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
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(10.0)
                    .children(cards)
                    .build(arena),
            ])
            .build(arena)
    }

    /// Renders the **Adding New Tokens** guide showing how to override or extend
    /// semantic roles in Rust (`EayThemeBuilder`) and TOML (`theme.toml`).
    pub(super) fn render_adding_tokens_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let heading = text_semibold(
            arena,
            "Adding & Overriding Tokens",
            c.text,
            t.type_scale.heading,
        );
        let desc = text(
            arena,
            "Override any semantic role via EayTheme::to_builder() or load a runtime TOML file with EayTheme::from_toml_str(). When accent changes, accent_hover, accent_subtle, and WCAG-checked on_accent are derived automatically.",
            c.text_muted,
            t.type_scale.body,
        );

        let rust_snippet = "use eayui_core::{BaseColor, ColorRole, EayTheme, ThemeMode};\n\nlet custom = EayTheme::from_base_color(BaseColor::Stone, ThemeMode::Dark)\n    .to_builder()\n    .accent_hex(\"#F59E0B\")                  // auto-derives on_accent & hover\n    .color_hex(ColorRole::Warning, \"#FBBF24\")\n    .color_hex(ColorRole::FocusRing, \"#F59E0B\")\n    .base_radius(10.0)\n    .build()?;";

        let toml_snippet = "# Load at startup via EayTheme::from_toml_str(include_str!(\"theme.toml\"))\nbase = \"stone-dark\"\n\n[colors]\naccent = \"#F59E0B\"\nwarning = \"#FBBF24\"\nfocus_ring = \"#F59E0B\"";

        let rust_code = self.render_code_block(arena, "Rust — EayThemeBuilder", rust_snippet, true);
        let toml_code = self.render_code_block(arena, "TOML — theme.toml", toml_snippet, true);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([heading, desc, rust_code, toml_code])
            .build(arena)
    }

    /// Renders the collapsible **Default Theme Scaffold** (`Rust | TOML | CSS`)
    /// inspired by shadcn's `<CodeCollapsibleWrapper>`.
    pub(super) fn render_default_scaffold_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;

        let heading = text_semibold(
            arena,
            "Default Theme Scaffold",
            c.text,
            t.type_scale.heading,
        );
        let desc = text(
            arena,
            "Inspect or copy the complete Light & Dark token scaffold for the currently selected base palette in Rust, TOML, or CSS Variables format.",
            c.text_muted,
            t.type_scale.body,
        );

        let tabs: Vec<NodeId> = ["Rust", "theme.toml", "globals.css"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if ts.scaffold_tab == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThScaffoldTabBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let toggle_btn = Button::new(if ts.scaffold_open {
            "Collapse Scaffold"
        } else {
            "Expand Full Scaffold"
        })
        .leading_icon(if ts.scaffold_open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(
            crate::page_msg::MiscPageMsg::ThScaffoldToggle,
        ))
        .build(arena, t);

        let copy_btn = Button::new(if ts.copied_scaffold {
            "Copied!"
        } else {
            "Copy Scaffold"
        })
        .leading_icon(if ts.copied_scaffold {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(if ts.copied_scaffold {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(
            crate::page_msg::MiscPageMsg::ThCopyScaffold,
        ))
        .build(arena, t);

        let bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(10.0)
            .bg(c.elevated)
            .children([
                div().row().wrap().gap(4.0).children(tabs).build(arena),
                div()
                    .row()
                    .wrap()
                    .gap(6.0)
                    .children([toggle_btn, copy_btn])
                    .build(arena),
            ])
            .build(arena);

        let full_text = self.theme_scaffold_snippet(ts.scaffold_tab);
        let mut wrapper_children = vec![bar, Separator::horizontal().build(arena, t)];

        if let Some(expanded_body) =
            arena.collapsible_box(0x5448_5343_4146_0001, ts.scaffold_open, |arena| {
                let lines: Vec<NodeId> = full_text
                    .lines()
                    .map(|ln| {
                        let col = if ln.trim_start().starts_with('#')
                            || ln.trim_start().starts_with("//")
                            || ln.trim_start().starts_with("/*")
                        {
                            c.text_muted
                        } else {
                            c.text_secondary
                        };
                        text_mono(arena, if ln.is_empty() { " " } else { ln }, col, 11.5)
                    })
                    .collect();
                div()
                    .col()
                    .w_full()
                    .gap(3.0)
                    .p(14.0)
                    .children(lines)
                    .build(arena)
            })
        {
            wrapper_children.push(expanded_body);
        }

        if !ts.scaffold_open {
            let preview_lines: Vec<NodeId> = full_text
                .lines()
                .take(8)
                .map(|ln| {
                    text_mono(
                        arena,
                        if ln.is_empty() { " " } else { ln },
                        c.text_muted,
                        11.5,
                    )
                })
                .collect();
            let collapsed_hint = div()
                .col()
                .w_full()
                .gap(4.0)
                .p(14.0)
                .children(preview_lines)
                .child(
                    div()
                        .row()
                        .w_full()
                        .justify_center()
                        .py(6.0)
                        .child(text_medium(
                            arena,
                            "Click \"Expand Full Scaffold\" above to view all tokens",
                            c.text_secondary,
                            11.5,
                        ))
                        .build(arena),
                )
                .build(arena);
            wrapper_children.push(collapsed_hint);
        }

        let card = div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children(wrapper_children)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([heading, desc, card])
            .build(arena)
    }
}
