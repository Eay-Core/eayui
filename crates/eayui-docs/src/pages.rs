//! Docs intro page (`/docs`).

use crate::catalog::COMPONENTS;
use crate::changelog::parser::WORKSPACE_VERSION;
use crate::{ANCHOR_DOCS_AGENT_SKILL, ANCHOR_DOCS_ENGINE, ANCHOR_DOCS_OVERVIEW, DocsApp};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, DropdownMenu, IconKind, Kbd,
    MenuItem, RadioGroup, RadioItem, SegmentOption, SegmentedControl, Separator, Switch, TextInput,
    TreeNode, TreeView,
};
use eayui_core::{AUTO_ACTION, NodeId, UiArena, div, text, text_bold, text_mono, text_semibold};

impl DocsApp {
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
            .on_click(crate::Msg::Nav(crate::Nav::Components))
            .build(arena, t);
        let gh_cta = Button::new("GitHub Repository")
            .leading_icon(IconKind::GitHub)
            .variant(ButtonVariant::Outline)
            .on_click(crate::Msg::OpenGithub)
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
            format!(
                "Give AI coding agents full mastery of eayui — including the Flutter-style ui! macro DSL, universal BoxDecoration styling, all {} components, 13 UI blocks, and native + WASM/WebGPU guardrails.",
                crate::stats::COMPONENT_COUNT
            ),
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
            .on_click(crate::Msg::from(
                crate::page_msg::MiscPageMsg::CopyAgentSkill,
            ))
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
                &format!(
                    "Indexed catalog of all {} components across {} categories & 13 blocks",
                    crate::stats::COMPONENT_COUNT,
                    crate::stats::COMPONENT_CATEGORY_COUNT
                ),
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

        let open_hub_btn = Button::new("Open Skill Hub & Live Preview")
            .leading_icon(IconKind::Sparkles)
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Nav(crate::Nav::Skills))
            .build(arena, t);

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
                        open_hub_btn,
                        Separator::horizontal().build(arena, t),
                        skill_files_hdr,
                        files_list,
                    ])
                    .build(arena, t),
            )
            .build(arena);

        let release_card = self.render_docs_release_card(arena);
        let starter_card = self.render_starter_generator_card(arena);
        let cli_card = self.render_docs_cli_card(arena);
        let kbd_card = self.render_keyboard_focus_card(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([
                title,
                lead,
                release_card,
                starter_card,
                cli_card,
                engine_card,
                kbd_card,
                skill_card,
            ])
            .build(arena)
    }

    fn render_docs_release_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let copied = self.changelog.copied_key == Some(0);

        let badges = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new(format!("Latest v{WORKSPACE_VERSION}"))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new("Published on crates.io & GitHub")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new("MIT").tone(BadgeTone::Neutral).build(arena, t),
            ])
            .build(arena);

        let copy_btn = Button::new(if copied { "Copied!" } else { "Copy" })
            .leading_icon(if copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .variant(if copied {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::CopyCargoAdd))
            .build(arena, t);

        let install_bar = div()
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
                text_mono(arena, "cargo add eayui", c.text, t.type_scale.small),
                copy_btn,
            ])
            .build(arena);

        let links_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Button::new("View Changelog")
                    .leading_icon(IconKind::History)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Nav(crate::Nav::Changelog))
                    .build(arena, t),
                Button::new("crates.io")
                    .leading_icon(IconKind::Package)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::OpenCratesIo))
                    .build(arena, t),
                Button::new("docs.rs")
                    .leading_icon(IconKind::BookOpen)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::OpenDocsRs))
                    .build(arena, t),
            ])
            .build(arena);

        Card::new(format!(
            "Quick Install & Latest Release (v{WORKSPACE_VERSION})"
        ))
        .children([badges, install_bar, links_row])
        .build(arena, t)
    }

    fn render_keyboard_focus_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let badges = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new("Focus Engine")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new("DFS Tab Order · FocusNav Arrows · Modal Restore")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "Press Tab / Shift+Tab to step through inputs and controls in document order (auto-scrolling into view), use arrow keys + Home/End inside composite widgets, and open the dropdown below to test focus trapping and Escape restoration.",
            c.text_muted,
            t.type_scale.body,
        );

        let hints = [
            ("Tab / Shift+Tab", "Cycle focus + auto-focus inputs"),
            ("← → / ↑ ↓", "Rove Tabs, Menus, Radios, Trees"),
            ("Home / End", "Jump to first or last item"),
            ("Enter / Space", "Activate focused control"),
            ("Esc", "Dismiss overlay & restore focus"),
        ];
        let mut hint_pills = Vec::with_capacity(hints.len());
        for (keys, label) in hints {
            hint_pills.push(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(t.space.sm)
                    .py(4.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .children([
                        Kbd::new(keys).build(arena, t),
                        text(arena, label, c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
            );
        }
        let hint_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children(hint_pills)
            .build(arena);

        let input_box = div()
            .w(240.0)
            .child(
                TextInput::new("")
                    .placeholder("Tab here and start typing...")
                    .build(arena, t),
            )
            .build(arena);
        let switch_node = Switch::new("Auto-reveal focused control", true).build(arena, t);
        let menu_node = DropdownMenu::new(
            "Actions Menu (↑↓ / Esc)",
            [
                MenuItem::new("Duplicate item", eayui_core::Action::from_id(AUTO_ACTION))
                    .shortcut("⌘D"),
                MenuItem::new("Move to folder", eayui_core::Action::from_id(AUTO_ACTION))
                    .shortcut("⌘M"),
                MenuItem::new("Archive", eayui_core::Action::from_id(AUTO_ACTION)).shortcut("⌘E"),
                MenuItem::new(
                    "Delete permanently",
                    eayui_core::Action::from_id(AUTO_ACTION),
                )
                .destructive(true),
            ],
        )
        .on_toggle(eayui_core::Action::from_id(AUTO_ACTION))
        .build(arena, t);

        let form_strip = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(t.space.md)
            .children([input_box, switch_node, menu_node])
            .build(arena);

        let seg_lbl = text_semibold(
            arena,
            "Horizontal FocusNav (← / → / Home / End)",
            c.text,
            t.type_scale.small,
        );
        let seg = SegmentedControl::new(
            [
                SegmentOption::new("Overview", eayui_core::Action::from_id(AUTO_ACTION))
                    .icon(IconKind::LayoutDashboard),
                SegmentOption::new("Focus Ring", eayui_core::Action::from_id(AUTO_ACTION))
                    .icon(IconKind::Eye),
                SegmentOption::new("Shortcuts", eayui_core::Action::from_id(AUTO_ACTION))
                    .icon(IconKind::Command),
            ],
            0,
        )
        .build(arena, t);
        let seg_col = div()
            .col()
            .gap(t.space.xs)
            .children([seg_lbl, seg])
            .build(arena);

        let radio_lbl = text_semibold(
            arena,
            "Vertical RadioGroup (↑ / ↓)",
            c.text,
            t.type_scale.small,
        );
        let radios = RadioGroup::new(
            [
                RadioItem::new(
                    "Automatic activation",
                    eayui_core::Action::from_id(AUTO_ACTION),
                ),
                RadioItem::new(
                    "Manual Enter / Space",
                    eayui_core::Action::from_id(AUTO_ACTION),
                ),
                RadioItem::new("Pointer only", eayui_core::Action::from_id(AUTO_ACTION)),
            ],
            Some(0),
        )
        .build(arena, t);
        let radio_col = div()
            .col()
            .grow(1.0)
            .min_w(200.0)
            .gap(t.space.xs)
            .children([radio_lbl, radios])
            .build(arena);

        let tree_lbl = text_semibold(
            arena,
            "Vertical TreeView (↑ / ↓ + Enter)",
            c.text,
            t.type_scale.small,
        );
        let tree = TreeView::new([
            TreeNode::branch(
                "eayui-core",
                true,
                eayui_core::Action::from_id(AUTO_ACTION),
                [
                    TreeNode::leaf("arena_focus.rs", eayui_core::Action::from_id(AUTO_ACTION))
                        .badge("DFS"),
                    TreeNode::leaf("runner_input.rs", eayui_core::Action::from_id(AUTO_ACTION))
                        .badge("keys"),
                ],
            ),
            TreeNode::leaf("eayui-components", eayui_core::Action::from_id(AUTO_ACTION))
                .badge("FocusNav"),
        ])
        .build(arena, t);
        let tree_col = div()
            .col()
            .grow(1.0)
            .min_w(220.0)
            .gap(t.space.xs)
            .children([tree_lbl, tree])
            .build(arena);

        let roving_grid = div()
            .row()
            .wrap()
            .w_full()
            .items_start()
            .gap(t.space.md)
            .children([radio_col, tree_col])
            .build(arena);

        Card::new("Keyboard Navigation & Focus Engine")
            .children([
                badges,
                desc,
                hint_row,
                Separator::horizontal().build(arena, t),
                form_strip,
                seg_col,
                roving_grid,
            ])
            .build(arena, t)
    }
}
