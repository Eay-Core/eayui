//! Components directory (`/docs/components`), docs intro (`/docs`), and themes (`/themes`).

use crate::catalog::{COMPONENTS, Category, ComponentDoc};
use crate::{
    ACT_COPY_THEME_CODE, ACT_NAV_COMPONENTS, ACT_NAV_HOME, ACT_SELECT_COMPONENT_BASE,
    ACT_THEME_ACCENT_BASE, ACT_THEME_MODE_DARK, ACT_THEME_MODE_LIGHT, ACT_THEME_RADIUS_BASE,
    ANCHOR_CAT_BASE, ANCHOR_DOCS_ENGINE, ANCHOR_DOCS_OVERVIEW, ANCHOR_THEMES_CODE,
    ANCHOR_THEMES_CUSTOMIZE, ANCHOR_THEMES_PREVIEW, ANCHOR_THEMES_TOKENS, DocsApp, ThemePreset,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, Chart,
    ChartFillPattern, ChartKind, ChartPoint, ControlSize, ProgressBar, Separator, Switch, Tabs,
};
use eayui_core::{
    NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    pub(crate) fn render_components_index(&self, arena: &mut UiArena) -> NodeId {
        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
            BreadcrumbItem::current("Components"),
        ])
        .build(arena, &self.theme);

        let title = text_bold(
            arena,
            "Components",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let count_badge = Badge::new(format!("{} components", COMPONENTS.len()))
            .tone(BadgeTone::Neutral)
            .build(arena, &self.theme);
        let title_row = div()
            .row()
            .items_center()
            .gap(self.theme.space.sm)
            .children([title, count_badge])
            .build(arena);

        let subtitle = text(
            arena,
            "Here you can find all GPU-instanced Rust components available in eayui-components. Click any component for a live interactive preview and Builder API reference.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let top_sep = Separator::horizontal()
            .margin(4.0)
            .build(arena, &self.theme);

        let mut sections = vec![crumb, title_row, subtitle, top_sep];

        for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
            let cat_items: Vec<(usize, &ComponentDoc)> = COMPONENTS
                .iter()
                .enumerate()
                .filter(|(_, c)| c.category == cat)
                .collect();

            let cat_title = text_semibold(
                arena,
                cat.label(),
                self.theme.colors.text,
                self.theme.type_scale.heading,
            );
            let cat_count = Badge::new(format!("{}", cat_items.len()))
                .tone(BadgeTone::Neutral)
                .build(arena, &self.theme);
            let cat_row = div()
                .row()
                .w_full()
                .anchor(ANCHOR_CAT_BASE + cat_idx as u64)
                .items_center()
                .gap(self.theme.space.sm)
                .children([cat_title, cat_count])
                .build(arena);
            sections.push(cat_row);

            let cols = if arena.viewport_width >= 1120.0 {
                3
            } else if arena.viewport_width >= 760.0 {
                2
            } else {
                1
            };

            for chunk in cat_items.chunks(cols) {
                let mut row_cards = Vec::with_capacity(cols);
                for &(idx, doc) in chunk {
                    let card_title = text_semibold(
                        arena,
                        doc.name,
                        self.theme.colors.text,
                        self.theme.type_scale.label,
                    );
                    let card_desc = text(
                        arena,
                        doc.summary,
                        self.theme.colors.text_muted,
                        self.theme.type_scale.caption,
                    );
                    let card = div()
                        .col()
                        .grow(1.0)
                        .p(self.theme.space.lg)
                        .gap(self.theme.space.xs)
                        .bg(self.theme.colors.surface)
                        .hover_bg(self.theme.colors.elevated)
                        .border(1.0, self.theme.colors.border)
                        .rounded(self.theme.radius.lg)
                        .on_click(ACT_SELECT_COMPONENT_BASE + idx as u64)
                        .children([card_title, card_desc])
                        .build(arena);
                    row_cards.push(card);
                }
                for _ in chunk.len()..cols {
                    row_cards.push(div().grow(1.0).build(arena));
                }
                let row = div()
                    .row()
                    .w_full()
                    .gap(self.theme.space.md)
                    .children(row_cards)
                    .build(arena);
                sections.push(row);
            }
        }

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children(sections)
            .build(arena)
    }

    pub(crate) fn render_docs_intro(&self, arena: &mut UiArena) -> NodeId {
        let title = div()
            .row()
            .w_full()
            .anchor(ANCHOR_DOCS_OVERVIEW)
            .child(text(
                arena,
                "eayui Documentation",
                self.theme.colors.text,
                self.theme.type_scale.title,
            ))
            .build(arena);
        let lead = text(
            arena,
            "Immediate-mode, GPU-instanced Rust UI engine powered by wgpu, taffy Flexbox, and cosmic-text.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let card_body = text(
            arena,
            "Every widget on this page is rendered by eayui-core's SDF rectangle pipeline and cosmic-text glyph atlas, running identically on native desktop and WebAssembly.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );
        let cta = Button::new(format!("Browse {} Components", COMPONENTS.len()))
            .variant(ButtonVariant::Primary)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, &self.theme);
        let card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_ENGINE)
            .child(
                Card::new("Zero HTML/CSS — 100% Native Rust")
                    .children([card_body, cta])
                    .build(arena, &self.theme),
            )
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children([title, lead, card])
            .build(arena)
    }

    pub(crate) fn render_themes_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let title = text_bold(arena, "Theme Customizer", c.text, t.type_scale.title);
        let lead = text(
            arena,
            "Customize base mode, accent color, and corner radius live across all 83 components — then copy the Rust theme builder code.",
            c.text_muted,
            t.type_scale.body,
        );

        // 1. Base Mode selector
        let mode_tabs = Tabs::new(
            [
                ("Dark Mode", ACT_THEME_MODE_DARK),
                ("Light Mode", ACT_THEME_MODE_LIGHT),
            ],
            if self.preset == ThemePreset::Light {
                1
            } else {
                0
            },
        )
        .build(arena, t);

        // 2. Accent Color Picker (6 modern presets)
        let accents = [
            ("Zinc", Rgba::hex(0xFAFAFA)),
            ("Blue", Rgba::hex(0x3B82F6)),
            ("Violet", Rgba::hex(0x8B5CF6)),
            ("Emerald", Rgba::hex(0x10B981)),
            ("Rose", Rgba::hex(0xF43F5E)),
            ("Amber", Rgba::hex(0xF59E0B)),
        ];
        let accent_btns: Vec<NodeId> = accents
            .iter()
            .enumerate()
            .map(|(i, &(name, swatch_col))| {
                let is_active = self.accent_idx == i;
                let dot = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(swatch_col)
                    .border(1.0, c.border_strong)
                    .rounded(t.radius.full)
                    .build(arena);
                let lbl = text_medium(
                    arena,
                    name,
                    if is_active { c.text } else { c.text_secondary },
                    t.type_scale.caption,
                );
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(t.space.sm)
                    .py(6.0)
                    .bg(if is_active { c.elevated } else { c.surface })
                    .hover_bg(c.hover)
                    .border(1.0, if is_active { c.accent } else { c.border })
                    .rounded(t.radius.md)
                    .on_click(ACT_THEME_ACCENT_BASE + i as u64)
                    .children([dot, lbl])
                    .build(arena)
            })
            .collect();
        let accent_row = div()
            .row()
            .w_full()
            .gap(t.space.xs)
            .children(accent_btns)
            .build(arena);

        // 3. Radius Scale Picker (5 presets)
        let radii = ["0.0", "0.3", "0.5", "0.75", "1.0"];
        let radius_btns: Vec<NodeId> = radii
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if self.radius_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_THEME_RADIUS_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();
        let radius_row = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children(radius_btns)
            .build(arena);

        // 4. Copy Rust Theme Code
        let copy_btn = Button::new(if self.theme_copied {
            "Copied Rust Theme Code ✓"
        } else {
            "Copy Rust Theme Code"
        })
        .variant(ButtonVariant::Primary)
        .size(ControlSize::Sm)
        .on_click(ACT_COPY_THEME_CODE)
        .build(arena, t);

        let customizer_card = Card::new("Customize Tokens")
            .subtitle("Changes apply immediately to every component in the app")
            .children([
                text_medium(arena, "Base Mode", c.text_secondary, t.type_scale.caption),
                mode_tabs,
                text_medium(
                    arena,
                    "Accent Color",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                accent_row,
                text_medium(
                    arena,
                    "Radius Scale",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                radius_row,
                div().row().child(copy_btn).build(arena),
            ])
            .build(arena, t);

        // 5. Live Preview Card
        let preview_btns = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Button::new("Danger")
                    .variant(ButtonVariant::Danger)
                    .size(ControlSize::Sm)
                    .build(arena, t),
                Badge::new("Accent").tone(BadgeTone::Accent).build(arena, t),
                Switch::new("Live", true).build(arena, t),
            ])
            .build(arena);
        let prog = ProgressBar::new(360.0, 0.72).build(arena, t);
        let mini_chart = Chart::new([
            ChartPoint::new("M", 45.0),
            ChartPoint::new("T", 78.0),
            ChartPoint::new("W", 62.0),
            ChartPoint::new("T", 95.0),
            ChartPoint::new("F", 84.0),
        ])
        .kind(ChartKind::Bar)
        .pattern(ChartFillPattern::Gradient)
        .id(301)
        .size(360.0, 90.0)
        .build(arena, t);
        let preview_card = Card::new("Live Component Preview")
            .subtitle("Buttons, Badge, Switch, ProgressBar, and Gradient Chart")
            .children([preview_btns, prog, mini_chart])
            .build(arena, t);

        // 6. Generated Rust snippet box
        let code_lines: Vec<NodeId> = self
            .theme_code_snippet()
            .lines()
            .map(|ln| text_mono(arena, ln.to_string(), c.text_secondary, 12.0))
            .collect();
        let code_card = Card::new("Generated Rust Theme Code")
            .children(code_lines)
            .build(arena, t);

        // 7. Semantic Color Tokens
        let swatches = [
            ("canvas", c.canvas),
            ("surface", c.surface),
            ("elevated", c.elevated),
            ("accent", c.accent),
            ("success", c.success),
            ("warning", c.warning),
            ("danger", c.danger),
        ];
        let swatch_nodes: Vec<NodeId> = swatches
            .into_iter()
            .map(|(name, color)| {
                let box_el = div()
                    .w(24.0)
                    .h(24.0)
                    .bg(color)
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .build(arena);
                let lbl = text(arena, name, c.text, t.type_scale.caption);
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([box_el, lbl])
                    .build(arena)
            })
            .collect();
        let tokens_card = Card::new("Active Semantic Tokens")
            .children([div()
                .row()
                .gap(t.space.md)
                .children(swatch_nodes)
                .build(arena)])
            .build(arena, t);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([
                title,
                lead,
                div()
                    .col()
                    .w_full()
                    .anchor(ANCHOR_THEMES_CUSTOMIZE)
                    .child(customizer_card)
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .anchor(ANCHOR_THEMES_PREVIEW)
                    .child(preview_card)
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .anchor(ANCHOR_THEMES_CODE)
                    .child(code_card)
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .anchor(ANCHOR_THEMES_TOKENS)
                    .child(tokens_card)
                    .build(arena),
            ])
            .build(arena)
    }
}
