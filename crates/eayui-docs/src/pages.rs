//! Components directory (`/docs/components`) and docs intro (`/docs`).

use crate::catalog::{COMPONENTS, Category, ComponentDoc};
use crate::{
    ACT_COPY_AGENT_SKILL, ACT_NAV_COMPONENTS, ACT_NAV_HOME, ACT_OPEN_GITHUB,
    ACT_SELECT_COMPONENT_BASE, ANCHOR_CAT_BASE, ANCHOR_DOCS_AGENT_SKILL, ANCHOR_DOCS_ENGINE,
    ANCHOR_DOCS_OVERVIEW, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, ControlSize,
    IconKind, Separator,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_mono, text_semibold};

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
            .wrap()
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
        let t = &self.theme;
        let c = &t.colors;

        let title = div()
            .row()
            .w_full()
            .anchor(ANCHOR_DOCS_OVERVIEW)
            .child(text_bold(
                arena,
                "eayui Documentation",
                c.text,
                t.type_scale.title,
            ))
            .build(arena);
        let lead = text(
            arena,
            "Immediate-mode, GPU-instanced Rust UI engine powered by wgpu, taffy Flexbox, and cosmic-text.",
            c.text_muted,
            t.type_scale.body,
        );
        let card_body = text(
            arena,
            "Every widget on this page is rendered by eayui-core's SDF rectangle pipeline and cosmic-text glyph atlas, running identically on native desktop and WebAssembly.",
            c.text_muted,
            t.type_scale.body,
        );
        let cta = Button::new(format!("Browse {} Components", COMPONENTS.len()))
            .variant(ButtonVariant::Primary)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let gh_cta = Button::new("GitHub Repository")
            .leading_icon(IconKind::GitHub)
            .variant(ButtonVariant::Outline)
            .on_click(ACT_OPEN_GITHUB)
            .build(arena, t);
        let cta_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children([cta, gh_cta])
            .build(arena);
        let engine_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_ENGINE)
            .child(
                Card::new("Zero HTML/CSS — 100% Native Rust")
                    .children([card_body, cta_row])
                    .build(arena, t),
            )
            .build(arena);

        let skill_badges = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new("Open Agent Skill")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new("Claude Code · Cursor · Codex · Gemini CLI")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let skill_desc = text(
            arena,
            "Give AI coding agents full mastery of eayui — including the Flutter-style ui! macro DSL, universal BoxDecoration styling, all 106 components, 13 UI blocks, and native + WASM/WebGPU guardrails.",
            c.text_muted,
            t.type_scale.body,
        );

        let copy_btn = Button::new(if self.skill_copied { "Copied!" } else { "Copy" })
            .leading_icon(if self.skill_copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .variant(if self.skill_copied {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(ACT_COPY_AGENT_SKILL)
            .build(arena, t);

        let cli_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(
                    arena,
                    "npx skills add eay-core/eayui --skill eayui",
                    c.text,
                    t.type_scale.small,
                ),
                copy_btn,
            ])
            .build(arena);

        let skill_files_hdr = text_semibold(
            arena,
            "Bundled Skill Package (skills/eayui/ + AGENTS.md + CLAUDE.md)",
            c.text,
            t.type_scale.label,
        );

        let skill_files = [
            (
                "skills/eayui/SKILL.md",
                "Core mental model, minimal ui! counter app, theme tokens, and pitfalls",
            ),
            (
                "skills/eayui/references/ui-macro.md",
                "Complete ui! macro grammar, shorthands, if/for/match, and Flexbox sizing",
            ),
            (
                "skills/eayui/references/box-decoration.md",
                "Gradients, multi-shadows, borders, rings, EdgeInsets, blur, DecorateNode",
            ),
            (
                "skills/eayui/references/components.md",
                "Indexed catalog of all 106 components across 5 categories & 13 blocks",
            ),
            (
                "skills/eayui/references/contributing.md",
                "Workspace architecture, <= 600 LOC rule, #![deny(missing_docs)], WGSL parity",
            ),
        ];

        let mut file_rows = Vec::with_capacity(skill_files.len());
        for (path, desc) in skill_files {
            let row = div()
                .col()
                .w_full()
                .gap(2.0)
                .px(t.space.sm)
                .py(t.space.xs)
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(t.radius.sm)
                .children([
                    text_mono(arena, path, c.text, t.type_scale.caption),
                    text(arena, desc, c.text_muted, t.type_scale.caption),
                ])
                .build(arena);
            file_rows.push(row);
        }

        let files_list = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children(file_rows)
            .build(arena);

        let skill_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_AGENT_SKILL)
            .child(
                Card::new("AI Agent Skill (skills/eayui/SKILL.md)")
                    .children([
                        skill_badges,
                        skill_desc,
                        cli_bar,
                        Separator::horizontal().build(arena, t),
                        skill_files_hdr,
                        files_list,
                    ])
                    .build(arena, t),
            )
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([title, lead, engine_card, skill_card])
            .build(arena)
    }
}
