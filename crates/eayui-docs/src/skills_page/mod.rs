//! Dedicated `/skills` AI Agent Skill installation & live `SKILL.md` preview page.

mod data;
mod preview;

use crate::{
    ANCHOR_SKILLS_INSTALL, ANCHOR_SKILLS_PREVIEW, ANCHOR_SKILLS_PROMPTS, DocsApp, SCROLL_MAIN,
    copy_to_clipboard,
};
use data::{AGENT_INSTALL_TABS, SKILL_FILES, STARTER_PROMPTS};
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, BorderRadius, BorderSides, BoxDecoration, BoxShadow,
    Breadcrumb, BreadcrumbItem, Button, ButtonSize, ButtonVariant, ControlSize, Gradient, Icon,
    IconKind, Separator, decorate_node,
};
use eayui_core::{
    ActionId, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

pub(crate) const SCROLL_SKILLS_PREVIEW: ScrollId = SCROLL_MAIN + 111;

pub(crate) const ACT_SKILLS_AGENT_TAB_BASE: ActionId = 18_800; // 18_800..18_809
pub(crate) const ACT_SKILLS_COPY_CLI: ActionId = 18_810;
pub(crate) const ACT_SKILLS_SELECT_FILE_BASE: ActionId = 18_812; // 18_812..18_829
pub(crate) const ACT_SKILLS_VIEW_RENDERED: ActionId = 18_830;
pub(crate) const ACT_SKILLS_VIEW_RAW: ActionId = 18_831;
pub(crate) const ACT_SKILLS_COPY_FILE: ActionId = 18_832;
pub(crate) const ACT_SKILLS_COPY_PROMPT_BASE: ActionId = 18_834; // 18_834..18_849

/// Interactive state for the `/skills` AI Agent Skill hub.
#[derive(Debug, Clone, Default)]
pub(crate) struct SkillsPageState {
    /// Active CLI agent install tab index.
    pub(crate) agent_tab: usize,
    /// Active bundled file index in `SKILL_FILES`.
    pub(crate) selected_file: usize,
    /// `false` = Rendered Markdown (`Typeset`), `true` = Raw line-numbered source.
    pub(crate) raw_mode: bool,
    /// Tracks most recent copy feedback: `0` = CLI cmd, `1` = file source, `10+i` = prompt `i`.
    pub(crate) copied_key: Option<u8>,
}

impl DocsApp {
    /// Handles all click actions originating from the `/skills` page.
    pub(crate) fn handle_skills_action(&mut self, action_id: ActionId) -> bool {
        let tab_n = AGENT_INSTALL_TABS.len() as ActionId;
        let file_n = SKILL_FILES.len() as ActionId;
        let prompt_n = STARTER_PROMPTS.len() as ActionId;
        match action_id {
            id if (ACT_SKILLS_AGENT_TAB_BASE..ACT_SKILLS_AGENT_TAB_BASE + tab_n).contains(&id) => {
                self.skills.agent_tab = (id - ACT_SKILLS_AGENT_TAB_BASE) as usize;
                self.skills.copied_key = None;
            }
            ACT_SKILLS_COPY_CLI => {
                let idx = self.skills.agent_tab.min(AGENT_INSTALL_TABS.len() - 1);
                copy_to_clipboard(AGENT_INSTALL_TABS[idx].command);
                self.skills.copied_key = Some(0);
            }
            id if (ACT_SKILLS_SELECT_FILE_BASE..ACT_SKILLS_SELECT_FILE_BASE + file_n)
                .contains(&id) =>
            {
                self.skills.selected_file = (id - ACT_SKILLS_SELECT_FILE_BASE) as usize;
                if self.skills.copied_key == Some(1) {
                    self.skills.copied_key = None;
                }
            }
            ACT_SKILLS_VIEW_RENDERED => self.skills.raw_mode = false,
            ACT_SKILLS_VIEW_RAW => self.skills.raw_mode = true,
            ACT_SKILLS_COPY_FILE => {
                let idx = self.skills.selected_file.min(SKILL_FILES.len() - 1);
                copy_to_clipboard(SKILL_FILES[idx].content);
                self.skills.copied_key = Some(1);
            }
            id if (ACT_SKILLS_COPY_PROMPT_BASE..ACT_SKILLS_COPY_PROMPT_BASE + prompt_n)
                .contains(&id) =>
            {
                let idx = (id - ACT_SKILLS_COPY_PROMPT_BASE) as usize;
                copy_to_clipboard(STARTER_PROMPTS[idx].prompt);
                self.skills.copied_key = Some(10 + idx as u8);
            }
            _ => return false,
        }
        true
    }

    /// Renders the dedicated `/skills` page with multi-agent CLI installer, live
    /// 10-file `SKILL.md` explorer + previewer, and copyable starter prompts.
    pub(crate) fn render_skills_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::Msg::Nav(crate::Nav::Home)),
            BreadcrumbItem::current("AI Agent Skills"),
        ])
        .build(arena, t);

        let title_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children([
                text_bold(arena, "AI Agent Skills", c.text, 28.0),
                Badge::new("Open Agent Skills Spec")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("{} Bundled Files", SKILL_FILES.len()))
                    .tone(BadgeTone::Neutral)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            ])
            .build(arena);

        let lead = text(
            arena,
            "Teach Claude Code, Cursor, Codex, and Gemini CLI how to write idiomatic pure-Rust eayui interfaces — complete with the ui! macro DSL, BoxDecoration, Liquid Glass, responsive Breakpoints, and workspace guardrails.",
            c.text_muted,
            t.type_scale.body,
        );

        let install_hero = self.render_skills_install_hero(arena);
        let explorer_sec = self.render_skills_explorer_section(arena);
        let prompts_sec = self.render_skills_prompts_section(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([
                crumb,
                title_row,
                lead,
                install_hero,
                Separator::horizontal().margin(2.0).build(arena, t),
                explorer_sec,
                Separator::horizontal().margin(2.0).build(arena, t),
                prompts_sec,
            ])
            .build(arena)
    }

    fn render_skills_install_hero(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();
        let active_idx = self.skills.agent_tab.min(AGENT_INSTALL_TABS.len() - 1);
        let active_tab = &AGENT_INSTALL_TABS[active_idx];
        let copied = self.skills.copied_key == Some(0);

        let tab_btns: Vec<NodeId> = AGENT_INSTALL_TABS
            .iter()
            .enumerate()
            .map(|(i, tab)| {
                Button::new(tab.label)
                    .variant(if i == active_idx {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::SkillsPageMsg::SkillsAgentTabBase(
                            (i as ActionId) as usize,
                        ),
                    ))
                    .build(arena, t)
            })
            .collect();

        let tabs_bar = div()
            .row()
            .wrap()
            .items_center()
            .gap(4.0)
            .p(4.0)
            .bg(c.canvas.with_alpha(if is_dark { 0.72 } else { 0.86 }))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(tab_btns)
            .build(arena);

        let subtitle = text_semibold(arena, active_tab.subtitle, c.text, t.type_scale.small);

        let copy_btn = Button::new(if copied { "Copied!" } else { "Copy Command" })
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
            .on_click(crate::Msg::from(
                crate::page_msg::SkillsPageMsg::SkillsCopyCli,
            ))
            .build(arena, t);

        let prompt_glyph = Icon::new(IconKind::Terminal)
            .size(14.0)
            .color(c.accent)
            .build(arena, t);

        let cmd_text = div()
            .grow(1.0)
            .min_w(0.0)
            .child(text_mono(arena, active_tab.command, c.text, 12.5))
            .build(arena);

        let cmd_box = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .px(14.0)
            .py(11.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .row()
                    .grow(1.0)
                    .min_w(200.0)
                    .items_center()
                    .gap(10.0)
                    .children([prompt_glyph, cmd_text])
                    .build(arena),
                copy_btn,
            ])
            .build(arena);

        let note = text(arena, active_tab.note, c.text_muted, t.type_scale.caption);

        let quick_links = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Button::new("Browse AI Components")
                    .leading_icon(IconKind::BrainCircuit)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Nav(crate::Nav::Ai))
                    .build(arena, t),
                Button::new("View on GitHub")
                    .leading_icon(IconKind::GitHub)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::OpenGithub)
                    .build(arena, t),
            ])
            .build(arena);

        let raw = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKILLS_INSTALL)
            .gap(12.0)
            .p(20.0)
            .children([tabs_bar, subtitle, cmd_box, note, quick_links])
            .build(arena);

        let top_bg = if is_dark {
            c.elevated.with_alpha(0.95)
        } else {
            c.surface
        };
        let dec = BoxDecoration::new()
            .gradient(Gradient::linear(180.0, top_bg, c.surface))
            .border_radius(BorderRadius::circular(t.radius.lg.max(12.0)))
            .border(BorderSides::all(1.0, c.accent.with_alpha(0.42)))
            .shadow(BoxShadow::inset(
                0.0,
                1.0,
                0.0,
                0.0,
                if is_dark {
                    Rgba::rgba8(255, 255, 255, 24)
                } else {
                    Rgba::rgba8(255, 255, 255, 210)
                },
            ));
        decorate_node(arena, raw, dec)
    }

    fn render_skills_explorer_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active_idx = self.skills.selected_file.min(SKILL_FILES.len() - 1);
        let active_file = &SKILL_FILES[active_idx];
        let compact = arena.viewport_width < 920.0;

        let heading = div()
            .row()
            .wrap()
            .w_full()
            .anchor(ANCHOR_SKILLS_PREVIEW)
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                text_bold(
                    arena,
                    format!("Live Skill Package Explorer ({} Files)", SKILL_FILES.len()),
                    c.text,
                    19.0,
                ),
                Badge::new("Progressive Disclosure · Zero Drift")
                    .tone(BadgeTone::Info)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "Every file below is embedded directly from the workspace at compile time via include_str! — inspect the exact SKILL.md, reference guides, AGENTS.md, and CLAUDE.md your agent reads.",
            c.text_muted,
            t.type_scale.small,
        );

        let mut file_rows = Vec::with_capacity(SKILL_FILES.len());
        for (i, f) in SKILL_FILES.iter().enumerate() {
            let active = i == active_idx;
            let icon = Icon::new(f.icon)
                .size(13.0)
                .color(if active { c.accent } else { c.text_muted })
                .build(arena, t);
            let lbl_raw = if active {
                text_semibold(arena, f.label, c.text, 12.5)
            } else {
                text_medium(arena, f.label, c.text_secondary, 12.5)
            };
            let lbl = text_no_wrap(arena, lbl_raw);
            let left = div()
                .row()
                .items_center()
                .gap(7.0)
                .min_w(0.0)
                .children([icon, lbl])
                .build(arena);
            let tag = Badge::new(f.badge)
                .tone(if active {
                    BadgeTone::Accent
                } else {
                    BadgeTone::Neutral
                })
                .variant(BadgeVariant::Soft)
                .build(arena, t);
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
                .px(10.0)
                .py(7.0)
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(
                    crate::page_msg::SkillsPageMsg::SkillsSelectFileBase((i as ActionId) as usize),
                ))
                .children([left, tag]);
            if active {
                row = row
                    .bg(c.accent.with_alpha(0.12))
                    .border(1.0, c.accent.with_alpha(0.45));
            }
            file_rows.push(row.build(arena));
        }

        let sidebar_hdr = text_semibold(arena, "PACKAGE FILES", c.text_muted, t.type_scale.caption);
        let mut sidebar = div()
            .col()
            .gap(4.0)
            .p(10.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children(std::iter::once(sidebar_hdr).chain(file_rows));
        sidebar = if compact {
            sidebar.w_full()
        } else {
            sidebar.w(232.0).min_w(232.0).shrink_0()
        };
        let sidebar_node = sidebar.build(arena);

        let viewer = preview::render_file_preview(
            arena,
            t,
            active_file,
            self.skills.raw_mode,
            self.skills.copied_key == Some(1),
        );

        let split = if compact {
            div()
                .col()
                .w_full()
                .gap(12.0)
                .children([sidebar_node, viewer])
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .items_start()
                .gap(12.0)
                .children([sidebar_node, viewer])
                .build(arena)
        };

        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([heading, desc, split])
            .build(arena)
    }

    fn render_skills_prompts_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let heading = div()
            .row()
            .wrap()
            .w_full()
            .anchor(ANCHOR_SKILLS_PROMPTS)
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                text_bold(arena, "Ready-to-Use Starter Prompts", c.text, 19.0),
                Badge::new("Paste into Claude / Cursor / Codex")
                    .tone(BadgeTone::Neutral)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            ])
            .build(arena);

        let mut cards = Vec::with_capacity(STARTER_PROMPTS.len());
        for (i, sp) in STARTER_PROMPTS.iter().enumerate() {
            let copied = self.skills.copied_key == Some(10 + i as u8);
            let hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children([
                    text_semibold(arena, sp.title, c.text, t.type_scale.label),
                    Badge::new(sp.tag)
                        .tone(BadgeTone::Accent)
                        .variant(BadgeVariant::Soft)
                        .build(arena, t),
                ])
                .build(arena);
            let body = text(arena, sp.prompt, c.text_muted, t.type_scale.caption);
            let copy_btn = Button::new(if copied { "Copied!" } else { "Copy Prompt" })
                .leading_icon(if copied {
                    IconKind::Check
                } else {
                    IconKind::Copy
                })
                .variant(if copied {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::page_msg::SkillsPageMsg::SkillsCopyPromptBase((i as ActionId) as usize),
                ))
                .build(arena, t);
            cards.push(
                div()
                    .col()
                    .grow(1.0)
                    .min_w(260.0)
                    .gap(8.0)
                    .p(14.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children([hdr, body, copy_btn])
                    .build(arena),
            );
        }

        let grid = div()
            .row()
            .wrap()
            .w_full()
            .gap(12.0)
            .children(cards)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([heading, grid])
            .build(arena)
    }
}
