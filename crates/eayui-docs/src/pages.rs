//! Components directory (`/docs/components`), docs intro (`/docs`), and themes (`/themes`).

use crate::catalog::{COMPONENTS, Category, ComponentDoc};
use crate::{
    ACT_CYCLE_THEME, ACT_NAV_COMPONENTS, ACT_NAV_HOME, ACT_SELECT_COMPONENT_BASE, DocsApp,
    ThemePreset,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, Separator, Tabs,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_semibold};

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

        for cat in Category::ALL {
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
        let title = text(
            arena,
            "eayui Documentation",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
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
        let card = Card::new("Zero HTML/CSS — 100% Native Rust")
            .children([card_body, cta])
            .build(arena, &self.theme);

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children([title, lead, card])
            .build(arena)
    }

    pub(crate) fn render_themes_page(&self, arena: &mut UiArena) -> NodeId {
        let title = text(
            arena,
            "Design System & Themes",
            self.theme.colors.text,
            self.theme.type_scale.title,
        );
        let lead = text(
            arena,
            "Monochrome-first semantic color roles with WCAG AA contrast validation and TOML theme loading.",
            self.theme.colors.text_muted,
            self.theme.type_scale.body,
        );

        let tabs = Tabs::new(
            [
                ("Dark (Default)", ACT_CYCLE_THEME),
                ("Light", ACT_CYCLE_THEME),
                ("Cobalt", ACT_CYCLE_THEME),
            ],
            match self.preset {
                ThemePreset::Dark => 0,
                ThemePreset::Light => 1,
                ThemePreset::Cobalt => 2,
            },
        )
        .build(arena, &self.theme);

        let swatches = [
            ("canvas", self.theme.colors.canvas),
            ("surface", self.theme.colors.surface),
            ("elevated", self.theme.colors.elevated),
            ("accent", self.theme.colors.accent),
            ("success", self.theme.colors.success),
            ("warning", self.theme.colors.warning),
            ("danger", self.theme.colors.danger),
        ];
        let mut swatch_nodes = Vec::new();
        for (name, color) in swatches {
            let box_el = div()
                .w(28.0)
                .h(28.0)
                .bg(color)
                .border(1.0, self.theme.colors.border)
                .rounded(self.theme.radius.sm)
                .build(arena);
            let lbl = text(
                arena,
                name,
                self.theme.colors.text,
                self.theme.type_scale.small,
            );
            let tile = div()
                .row()
                .items_center()
                .gap(self.theme.space.sm)
                .children([box_el, lbl])
                .build(arena);
            swatch_nodes.push(tile);
        }
        let card = Card::new("Color Tokens")
            .children(swatch_nodes)
            .build(arena, &self.theme);

        div()
            .col()
            .w_full()
            .gap(self.theme.space.md)
            .children([title, lead, tabs, card])
            .build(arena)
    }
}
