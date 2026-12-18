//! Explorer state, actions, and lower sections (`Installation`, `FAQ`, `Related`)
//! for `/docs/components/<slug>` matching the modern 3-column explorer design.

use crate::blocks::catalog::BLOCKS;
use crate::catalog::{COMPONENTS, ComponentDoc, ComponentId, find_by_id, index_of};
use crate::code_syntax::{CodeSyntax, format_import_for_syntax};
use crate::sidebar_icons::component_icon;
use crate::{
    ACT_COMP_FAQ_BASE, ACT_COMP_INSTALL_COPY, ACT_COMP_INSTALL_TAB_BASE, ACT_NAV_BLOCKS,
    ACT_NAV_COMPONENTS, ACT_NAV_SKILLS, ACT_SELECT_COMPONENT_BASE, ACT_TOGGLE_DOCS_SIDEBAR,
    ACT_TOGGLE_SIDEBAR_SWITCHER, ANCHOR_COMP_FAQ, ANCHOR_COMP_INSTALL, ANCHOR_COMP_RELATED,
    DocsApp, Route, copy_to_clipboard,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Separator,
};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_bold, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

/// Shared inline 2-row switcher dropdown letting users jump between `Components` and `Blocks`.
pub(crate) fn render_explorer_switcher_menu(
    arena: &mut UiArena,
    theme: &EayTheme,
    components_active: bool,
) -> NodeId {
    let c = &theme.colors;
    let opt = |arena: &mut UiArena,
               icon: IconKind,
               label: &str,
               count: usize,
               active: bool,
               act: ActionId| {
        let ic = Icon::new(icon)
            .size(13.0)
            .color(if active { c.accent } else { c.text_muted })
            .build(arena, theme);
        let txt = if active {
            text_semibold(arena, label, c.text, 12.0)
        } else {
            text_medium(arena, label, c.text_secondary, 12.0)
        };
        let cnt = text_mono(arena, format!("{count}"), c.text_muted, 10.5);
        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(8.0)
            .py(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(7.0)
                    .children([ic, text_no_wrap(arena, txt)])
                    .build(arena),
                text_no_wrap(arena, cnt),
            ]);
        if active {
            row = row.bg(c.elevated);
        }
        row.build(arena)
    };
    let r_comp = opt(
        arena,
        IconKind::Blocks,
        "Components",
        COMPONENTS.len(),
        components_active,
        ACT_NAV_COMPONENTS,
    );
    let r_blk = opt(
        arena,
        IconKind::LayoutGrid,
        "Blocks",
        BLOCKS.len(),
        !components_active,
        ACT_NAV_BLOCKS,
    );
    div()
        .col()
        .w_full()
        .gap(2.0)
        .p(4.0)
        .rounded(theme.radius.md)
        .bg(c.canvas.with_alpha(if theme.is_dark() { 0.9 } else { 0.98 }))
        .border(1.0, c.border_strong)
        .children([r_comp, r_blk])
        .build(arena)
}

/// Interactive explorer UI state for the docs sidebar and component detail sections.
#[derive(Debug, Clone)]
pub(crate) struct DetailExplorerState {
    pub sidebar_open: bool,
    pub switcher_open: bool,
    pub install_tab: usize,
    pub install_copied: bool,
    pub faq_open: u8,
}

impl Default for DetailExplorerState {
    fn default() -> Self {
        Self {
            sidebar_open: true,
            switcher_open: false,
            install_tab: 0,
            install_copied: false,
            faq_open: 1,
        }
    }
}

impl DocsApp {
    /// Handles sidebar collapse, switcher dropdown, Installation tabs/copy, and FAQ toggles.
    pub(crate) fn handle_detail_explorer_action(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_TOGGLE_DOCS_SIDEBAR => {
                self.detail_ui.sidebar_open = !self.detail_ui.sidebar_open;
                self.detail_ui.switcher_open = false;
                true
            }
            ACT_TOGGLE_SIDEBAR_SWITCHER => {
                self.detail_ui.switcher_open = !self.detail_ui.switcher_open;
                true
            }
            id if (ACT_COMP_INSTALL_TAB_BASE..ACT_COMP_INSTALL_TAB_BASE + 3).contains(&id) => {
                self.detail_ui.install_tab = (id - ACT_COMP_INSTALL_TAB_BASE) as usize;
                self.detail_ui.install_copied = false;
                true
            }
            ACT_COMP_INSTALL_COPY => {
                if let Route::ComponentDetail(id) = self.route {
                    let payload = self.comp_install_copy_payload(id);
                    copy_to_clipboard(&payload);
                    self.detail_ui.install_copied = true;
                }
                true
            }
            id if (ACT_COMP_FAQ_BASE..ACT_COMP_FAQ_BASE + 4).contains(&id) => {
                let bit = (id - ACT_COMP_FAQ_BASE) as u8;
                self.detail_ui.faq_open ^= 1u8 << bit;
                true
            }
            _ => false,
        }
    }

    fn comp_install_copy_payload(&self, id: ComponentId) -> String {
        let doc = find_by_id(id);
        match self.detail_ui.install_tab % 3 {
            0 => {
                let cmd = match self.code_syntax {
                    CodeSyntax::UiMacro => {
                        "cargo add eayui-core eayui-components --features eayui-components/macros"
                    }
                    CodeSyntax::Builder => "cargo add eayui-core eayui-components",
                };
                let import = format_import_for_syntax(doc.import_path, self.code_syntax);
                format!("{cmd}\n{import}")
            }
            1 => format!(
                "Using the eayui Agent Skill (npx skills add eay-core/eayui --skill eayui), build a production `{}` view in pure Rust using `{}` with EayTheme tokens, BoxDecoration styling, and responsive breakpoints.",
                doc.name, doc.import_path
            ),
            _ => self.component_code_snippet(id),
        }
    }

    /// Renders the 3-tab `Installation` card (`Cargo` | `AI Prompt` | `Manual`).
    pub(crate) fn render_comp_install_card(
        &self,
        arena: &mut UiArena,
        doc: &ComponentDoc,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tab = self.detail_ui.install_tab % 3;
        let copied = self.detail_ui.install_copied;
        let heading = text_bold(arena, "Installation", c.text, 20.0);

        let tab_btns: Vec<NodeId> = ["Cargo", "AI Prompt", "Manual"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                let active = tab == i;
                let txt = text_medium(
                    arena,
                    lbl,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                div()
                    .row()
                    .items_center()
                    .px(11.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        if active {
                            c.border_strong
                        } else {
                            c.canvas.with_alpha(0.0)
                        },
                    )
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_COMP_INSTALL_TAB_BASE + i as u64)
                    .child(text_no_wrap(arena, txt))
                    .build(arena)
            })
            .collect();

        let badge_txt = text_mono(arena, "Pure Rust · Skill Ready", c.text_muted, 11.0);
        let tab_header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(14.0)
            .py(10.0)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children(tab_btns)
                    .build(arena),
                text_no_wrap(arena, badge_txt),
            ])
            .build(arena);

        let body = match tab {
            0 => {
                let cmd_str = match self.code_syntax {
                    CodeSyntax::UiMacro => {
                        "cargo add eayui-core eayui-components --features eayui-components/macros"
                    }
                    CodeSyntax::Builder => "cargo add eayui-core eayui-components",
                };
                let import_str = format_import_for_syntax(doc.import_path, self.code_syntax);
                let cmd = text_mono(arena, cmd_str, c.text, 12.5);
                let hint = text_mono(arena, import_str, c.text_muted, 11.5);
                let copy_btn = Button::new(if copied { "Copied!" } else { "Copy Command" })
                    .leading_icon(if copied { IconKind::Check } else { IconKind::Copy })
                    .variant(if copied {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_COMP_INSTALL_COPY)
                    .build(arena, t);
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .p(16.0)
                    .children([
                        div()
                            .row()
                            .grow(1.0)
                            .min_w(220.0)
                            .items_center()
                            .gap(10.0)
                            .children([
                                Icon::new(IconKind::Terminal)
                                    .size(16.0)
                                    .color(c.accent)
                                    .build(arena, t),
                                div()
                                    .col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(3.0)
                                    .children([cmd, hint])
                                    .build(arena),
                            ])
                            .build(arena),
                        copy_btn,
                    ])
                    .build(arena)
            }
            1 => {
                let icon_box = div()
                    .row()
                    .w(34.0)
                    .h(34.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.full)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .child(
                        Icon::new(IconKind::Sparkles)
                            .size(16.0)
                            .color(c.accent)
                            .build(arena, t),
                    )
                    .build(arena);
                let desc = format!(
                    "Install the official eayui Agent Skill so Claude Code, Cursor, or Codex scaffolds {} with EayTheme tokens in one prompt.",
                    doc.name
                );
                let text_col = div()
                    .col()
                    .grow(1.0)
                    .min_w(200.0)
                    .gap(3.0)
                    .children([
                        text_semibold(arena, "Make your AI an eayui expert", c.text, 14.0),
                        text(arena, desc, c.text_muted, 12.5),
                    ])
                    .build(arena);
                let btns = div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Button::new(if copied { "Prompt Copied!" } else { "Copy Prompt" })
                            .leading_icon(if copied { IconKind::Check } else { IconKind::Copy })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(ACT_COMP_INSTALL_COPY)
                            .build(arena, t),
                        Button::new("Open /skills")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(ACT_NAV_SKILLS)
                            .build(arena, t),
                    ])
                    .build(arena);
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(14.0)
                    .p(16.0)
                    .children([
                        div()
                            .row()
                            .grow(1.0)
                            .min_w(220.0)
                            .items_center()
                            .gap(12.0)
                            .children([icon_box, text_col])
                            .build(arena),
                        btns,
                    ])
                    .build(arena)
            }
            _ => {
                let snippet = self.component_code_snippet(doc.id);
                let filename = format!("examples/{}.rs", doc.slug.replace('-', "_"));
                let block = self.render_syntax_code_block(
                    arena,
                    &filename,
                    &snippet,
                    true,
                    ACT_COMP_INSTALL_COPY,
                    copied,
                );
                div().col().w_full().p(12.0).child(block).build(arena)
            }
        };

        let card = div()
            .col()
            .w_full()
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .clip()
            .children([tab_header, body])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_COMP_INSTALL)
            .children([heading, card])
            .build(arena)
    }

    /// Renders the collapsible FAQ accordion tailored to the active component.
    pub(crate) fn render_comp_faq_section(
        &self,
        arena: &mut UiArena,
        doc: &ComponentDoc,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let heading = text_bold(arena, "FAQ", c.text, 20.0);

        let faqs: [(String, String); 3] = [
            (
                format!("How do I customize {} with BoxDecoration or Liquid Glass?", doc.name),
                format!(
                    "Every eayui widget accepts universal GPU styling via .decoration(BoxDecoration::new()...) or .decorate(arena, dec). Pull surface, border, and accent colors from theme.colors so {} adapts automatically across Dark, Light, and Liquid Glass presets.",
                    doc.name
                ),
            ),
            (
                format!("Can I use {} inside the ui! macro DSL as well as the Builder API?", doc.name),
                format!(
                    "Yes. Switch the syntax pill above the Preview stage between ui! Macro and Builder API to copy either form directly. Both compile down to the exact same zero-DOM UiArena nodes ({}).",
                    doc.import_path
                ),
            ),
            (
                format!("Does {} work identically on Native Desktop and WebAssembly?", doc.name),
                format!(
                    "Yes — {} renders through wgpu instanced SDF pipelines + Taffy Flexbox + cosmic-text with zero HTML/CSS fallback, delivering 120 FPS parity across macOS, Windows, Linux, and WebGL2/WebGPU browsers.",
                    doc.name
                ),
            ),
        ];

        let mut rows: Vec<NodeId> = Vec::new();
        for (i, (q, a)) in faqs.iter().enumerate() {
            let open = (self.detail_ui.faq_open & (1u8 << i)) != 0;
            let q_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .py(14.0)
                .px(4.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated.with_alpha(0.55))
                .cursor(CursorStyle::Pointer)
                .on_click(ACT_COMP_FAQ_BASE + i as u64)
                .children([
                    div()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(text_semibold(arena, q, c.text, 14.5))
                        .build(arena),
                    Icon::new(if open { IconKind::Minus } else { IconKind::Plus })
                        .size(15.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena);
            rows.push(q_row);
            if open {
                rows.push(
                    div()
                        .w_full()
                        .max_w(760.0)
                        .px(4.0)
                        .pb(14.0)
                        .child(text(arena, a, c.text_muted, 13.5))
                        .build(arena),
                );
            }
            rows.push(Separator::horizontal().build(arena, t));
        }

        div()
            .col()
            .w_full()
            .gap(4.0)
            .anchor(ANCHOR_COMP_FAQ)
            .children([
                heading,
                Separator::horizontal().build(arena, t),
                div().col().w_full().children(rows).build(arena),
            ])
            .build(arena)
    }

    /// Renders 3 clickable sibling component cards from the same category.
    pub(crate) fn render_comp_related_section(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let doc = find_by_id(id);
        let cur_idx = index_of(id);
        let heading = text_bold(arena, "Related Components", c.text, 20.0);

        let mut related: Vec<(usize, &ComponentDoc)> = COMPONENTS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.id != id && d.category == doc.category)
            .take(3)
            .collect();
        for offset in 1..COMPONENTS.len() {
            if related.len() >= 3 {
                break;
            }
            let idx = (cur_idx + offset) % COMPONENTS.len();
            let cand = &COMPONENTS[idx];
            if cand.id != id && !related.iter().any(|&(ri, _)| ri == idx) {
                related.push((idx, cand));
            }
        }

        let cards: Vec<NodeId> = related
            .into_iter()
            .map(|(idx, rel)| {
                let ic = Icon::new(component_icon(rel.id))
                    .size(15.0)
                    .color(c.accent)
                    .build(arena, t);
                let top = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(7.0)
                            .children([ic, text_semibold(arena, rel.name, c.text, 13.5)])
                            .build(arena),
                        Badge::new(rel.slug).tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena);
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(0.0)
                    .gap(8.0)
                    .p(14.0)
                    .rounded(t.radius.lg)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .hover_bg(c.elevated)
                    .hover_lift(2.0)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_SELECT_COMPONENT_BASE + idx as u64)
                    .children([top, text(arena, rel.summary, c.text_muted, 12.0)])
                    .build(arena)
            })
            .collect();

        let grid = if arena.viewport_width >= 900.0 {
            div().row().w_full().gap(12.0).children(cards).build(arena)
        } else {
            div().col().w_full().gap(10.0).children(cards).build(arena)
        };

        div()
            .col()
            .w_full()
            .gap(12.0)
            .anchor(ANCHOR_COMP_RELATED)
            .children([heading, grid])
            .build(arena)
    }
}
