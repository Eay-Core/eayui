//! Modular showcase blocks powering all 28 alphabetical `/blocks` categories
//! (`indices 30..=62`), guaranteeing >= 2 genuinely interactive blocks per category.
//!
//! Dedicated ActionId bands:
//! - `31_000..33_047` — `ACT_SC_TAB_BASE` (`block_idx * 16 + option`)
//! - `33_100..35_147` — `ACT_SC_TOGGLE_BASE` (`block_idx * 16 + bit`)

mod about_hero;
mod app_blocks_a;
mod app_blocks_b;
mod app_entries;
mod command_stats;
mod cta;
mod empty_states;
mod features_faq;
mod footer_minimal;
mod marketing_entries;
mod nav_banners;
mod pricing_billing;
mod settings_onboarding;
mod snippets;
mod testimonials;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use crate::blocks::explorer::BlockMeta;
use crate::code_syntax::CodeSyntax;
use eayui_components::{Icon, IconKind};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap,
    text_semibold,
};

/// Base `ActionId` for showcase block tab / preset selectors (`31_000 + slot * 16 + opt`).
pub const ACT_SC_TAB_BASE: ActionId = 31_000;
/// Base `ActionId` for showcase block boolean toggle bits (`33_100 + slot * 16 + bit`).
pub const ACT_SC_TOGGLE_BASE: ActionId = 33_100;

/// Compact interactive state shared across all showcase category blocks (`indices 30..=93`).
#[derive(Debug, Clone)]
pub(crate) struct ShowcaseState {
    tabs: [usize; 64],
    toggles: [u16; 64],
}

impl Default for ShowcaseState {
    fn default() -> Self {
        let mut toggles = [0u16; 64];
        // Pre-open first FAQ / checklist / toggle bits for crisp initial presentation.
        toggles.fill(0b0000_0001);
        // Onboarding checklist (#55 -> slot 25): first 2 steps checked by default.
        toggles[55 - 30] = 0b0000_0011;
        // Glass Control Center (#58 -> slot 28): Wi-Fi & Bluetooth enabled by default.
        toggles[58 - 30] = 0b0000_0011;
        // Banner Cookie (#43 -> slot 13): Essential + Analytics enabled.
        toggles[43 - 30] = 0b0000_0001;
        Self {
            tabs: [0; 64],
            toggles,
        }
    }
}

impl ShowcaseState {
    #[inline]
    pub(super) fn slot(block_idx: usize) -> usize {
        block_idx.saturating_sub(30).min(63)
    }

    /// Returns the active tab/filter index for `block_idx`.
    #[inline]
    pub(super) fn tab(&self, block_idx: usize) -> usize {
        self.tabs[Self::slot(block_idx)]
    }

    /// Returns `true` if toggle `bit` (`0..16`) is enabled for `block_idx`.
    #[inline]
    pub(super) fn is_on(&self, block_idx: usize, bit: u8) -> bool {
        (self.toggles[Self::slot(block_idx)] & (1u16 << (bit & 15))) != 0
    }

    /// Resets interactive tab and toggle state for showcase `block_idx` back to defaults.
    pub(crate) fn reset_slot(&mut self, block_idx: usize) {
        let s = Self::slot(block_idx);
        let def = Self::default();
        self.tabs[s] = def.tabs[s];
        self.toggles[s] = def.toggles[s];
    }
}

/// Computes the deterministic `ActionId` for selecting option `opt` (`0..16`) on `block_idx`.
#[inline]
pub(super) const fn act_tab(block_idx: usize, opt: usize) -> crate::Msg {
    let slot = block_idx.saturating_sub(30);
    crate::Msg::Block(crate::BlockMsg::Misc(
        crate::block_msg::MiscBlockMsg::ScTabBase(slot * 16 + (opt & 15)),
    ))
}

/// Computes the deterministic `Msg` for toggling `bit` (`0..16`) on `block_idx`.
#[inline]
pub(super) const fn act_toggle(block_idx: usize, bit: u8) -> crate::Msg {
    let slot = block_idx.saturating_sub(30);
    crate::Msg::Block(crate::BlockMsg::Misc(
        crate::block_msg::MiscBlockMsg::ScToggleBase(slot * 16 + (bit as usize & 15)),
    ))
}

/// Appends all 33 showcase catalog entries (`indices 30..=62`) into `out`.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend_from_slice(marketing_entries::ENTRIES);
    out.extend_from_slice(app_entries::ENTRIES);
}

/// Returns the `ui!` Macro or Builder snippet for showcase blocks (`30..=62`).
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    snippets::snippet(index, syntax)
}

impl DocsApp {
    /// Handles tab & toggle interactions originating from any showcase block (`30..=62`).
    pub(crate) fn handle_showcase_actions(&mut self, action_id: ActionId) -> bool {
        if (ACT_SC_TAB_BASE..ACT_SC_TAB_BASE + 64 * 16).contains(&action_id) {
            let off = (action_id - ACT_SC_TAB_BASE) as usize;
            let slot = off / 16;
            let opt = off % 16;
            self.blocks.sc.tabs[slot] = opt;
            return true;
        }
        if (ACT_SC_TOGGLE_BASE..ACT_SC_TOGGLE_BASE + 64 * 16).contains(&action_id) {
            let off = (action_id - ACT_SC_TOGGLE_BASE) as usize;
            let slot = off / 16;
            let bit = (off % 16) as u8;
            self.blocks.sc.toggles[slot] ^= 1u16 << bit;
            return true;
        }
        false
    }

    /// Dispatches rendering for showcase blocks (`30..=62`).
    pub(crate) fn render_showcase_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            30 => Some(self.render_sc_about_statement(arena, max_w, order)),
            31 => Some(self.render_sc_about_team(arena, max_w, order)),
            32 => Some(self.render_sc_hero_centered(arena, max_w, order)),
            33 => Some(self.render_sc_hero_split(arena, max_w, order)),
            34 => Some(self.render_sc_cta_split(arena, max_w, order)),
            35 => Some(self.render_sc_cta_newsletter(arena, max_w, order)),
            36 => Some(self.render_sc_features_bento(arena, max_w, order)),
            37 => Some(self.render_sc_features_tabs(arena, max_w, order)),
            38 => Some(self.render_sc_faq_accordion(arena, max_w, order)),
            39 => Some(self.render_sc_faq_two_col(arena, max_w, order)),
            40 => Some(self.render_sc_navbar_saas(arena, max_w, order)),
            41 => Some(self.render_sc_navbar_floating(arena, max_w, order)),
            42 => Some(self.render_sc_banner_announcement(arena, max_w, order)),
            43 => Some(self.render_sc_banner_cookie(arena, max_w, order)),
            44 => Some(self.render_sc_footer_minimal(arena, max_w, order)),
            45 => Some(self.render_sc_command_launcher(arena, max_w, order)),
            46 => Some(self.render_sc_command_search(arena, max_w, order)),
            47 => Some(self.render_sc_stats_kpi_grid(arena, max_w, order)),
            48 => Some(self.render_sc_stats_funnel(arena, max_w, order)),
            49 => Some(self.render_sc_pricing_comparison(arena, max_w, order)),
            50 => Some(self.render_sc_billing_usage(arena, max_w, order)),
            51 => Some(self.render_sc_ai_prompt_studio(arena, max_w, order)),
            52 => Some(self.render_sc_auth_magic_link(arena, max_w, order)),
            53 => Some(self.render_sc_dashboard_monitoring(arena, max_w, order)),
            54 => Some(self.render_sc_settings_api_keys(arena, max_w, order)),
            55 => Some(self.render_sc_onboarding_checklist(arena, max_w, order)),
            56 => Some(self.render_sc_calendar_agenda(arena, max_w, order)),
            57 => Some(self.render_sc_chat_support(arena, max_w, order)),
            58 => Some(self.render_sc_glass_control_center(arena, max_w, order)),
            59 => Some(self.render_sc_empty_project(arena, max_w, order)),
            60 => Some(self.render_sc_empty_search(arena, max_w, order)),
            61 => Some(self.render_sc_testimonials_grid(arena, max_w, order)),
            62 => Some(self.render_sc_testimonials_spotlight(arena, max_w, order)),
            _ => None,
        }
    }

    /// Convenience wrapper pairing `block_preview_width` with `block_frame`.
    pub(super) fn sc_wrap(
        &self,
        arena: &mut UiArena,
        index: usize,
        slug: &'static str,
        title: &'static str,
        order: usize,
        preview_w: f32,
        max_w: f32,
        body: NodeId,
    ) -> NodeId {
        self.block_frame(
            arena,
            BlockMeta {
                index,
                slug,
                title,
                description: "",
                code: "",
            },
            order,
            preview_w,
            max_w,
            body,
        )
    }
}

pub(super) fn sc_pill(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    active: bool,
    action: crate::Msg,
) -> NodeId {
    let c = &t.colors;
    let sp = arena
        .animate_spring(
            0x5343_5049_0000_0000 ^ eayui_core::message_id(&action),
            if active { 1.0 } else { 0.0 },
        )
        .clamp(0.0, 1.0);
    let lbl = text_medium(
        arena,
        label,
        if active { c.text } else { c.text_muted },
        11.5,
    );
    let mut b = div()
        .row()
        .items_center()
        .px(10.0)
        .py(5.0)
        .rounded(t.radius.sm)
        .hover_bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .child(text_no_wrap(arena, lbl));
    if sp > 0.02 {
        b = b
            .bg(c.elevated.with_alpha(sp))
            .border(1.0, c.border_strong.with_alpha(sp));
    }
    b.build(arena)
}

pub(super) fn sc_metric(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    value: &str,
    delta: &str,
) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .grow(1.0)
        .basis(0.0)
        .min_w(130.0)
        .gap(4.0)
        .p(14.0)
        .rounded(t.radius.md)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([
            text(arena, label, c.text_muted, 11.0),
            text_semibold(arena, value, c.text, 18.0),
            text(arena, delta, c.accent, 11.0),
        ])
        .build(arena)
}

pub(super) fn sc_switch_row(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    desc: &str,
    on: bool,
    action: crate::Msg,
) -> NodeId {
    let c = &t.colors;
    let on_t = arena
        .animate_spring(
            0x5343_5357_0000_0000 ^ eayui_core::message_id(&action),
            if on { 1.0 } else { 0.0 },
        )
        .clamp(0.0, 1.0);
    let track = div()
        .row()
        .w(36.0)
        .h(20.0)
        .shrink_0()
        .p(2.0)
        .items_center()
        .justify_start()
        .rounded(t.radius.full)
        .bg(if on_t > 0.5 {
            c.accent.with_alpha(0.35 + 0.65 * on_t)
        } else {
            c.elevated
        })
        .border(
            1.0,
            if on_t > 0.5 {
                c.accent
            } else {
                c.border_strong
            },
        )
        .child(
            div()
                .w(14.0)
                .h(14.0)
                .rounded(t.radius.full)
                .bg(if on_t > 0.5 { c.canvas } else { c.text_muted })
                .translate(16.0 * on_t, 0.0)
                .build(arena),
        )
        .build(arena);
    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .px(12.0)
        .py(9.0)
        .rounded(t.radius.md)
        .bg(c.surface)
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .children([
            div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .children([
                    text_medium(arena, title, c.text, 12.5),
                    text(arena, desc, c.text_muted, 11.0),
                ])
                .build(arena),
            track,
        ])
        .build(arena)
}

pub(super) fn sc_check_item(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    checked: bool,
    action: crate::Msg,
) -> NodeId {
    let c = &t.colors;
    let ck = arena
        .animate_spring(
            0x5343_434B_0000_0000 ^ eayui_core::message_id(&action),
            if checked { 1.0 } else { 0.0 },
        )
        .clamp(0.0, 1.0);
    let box_node = div()
        .row()
        .w(18.0)
        .h(18.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(4.0)
        .bg(if ck > 0.05 {
            c.accent.with_alpha(ck)
        } else {
            c.canvas
        })
        .border(1.0, if ck > 0.5 { c.accent } else { c.border_strong })
        .children(if ck > 0.05 {
            vec![
                div()
                    .opacity(ck)
                    .scale(0.6 + 0.4 * ck)
                    .child(
                        Icon::new(IconKind::Check)
                            .size(11.0)
                            .color(c.canvas)
                            .build(arena, t),
                    )
                    .build(arena),
            ]
        } else {
            vec![]
        })
        .build(arena);
    div()
        .row()
        .w_full()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(8.5)
        .rounded(t.radius.md)
        .bg(if checked {
            c.elevated.with_alpha(0.6)
        } else {
            c.surface
        })
        .border(1.0, c.border)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .children([
            box_node,
            text(
                arena,
                label,
                if checked { c.text_muted } else { c.text },
                12.5,
            ),
        ])
        .build(arena)
}

#[allow(dead_code)]
pub(super) fn sc_bar(arena: &mut UiArena, t: &EayTheme, h: f32, pct: f32) -> NodeId {
    let c = &t.colors;
    let fill = pct.clamp(0.0, 1.0);
    let rem = (1.0 - fill).max(0.0);
    div()
        .row()
        .w_full()
        .h(h)
        .rounded(t.radius.full)
        .bg(c.elevated)
        .children([
            div()
                .grow(fill)
                .basis(0.0)
                .h(h)
                .rounded(t.radius.full)
                .bg(c.accent)
                .build(arena),
            div().grow(rem).basis(0.0).h(h).build(arena),
        ])
        .build(arena)
}

pub(super) fn sc_bar_spring(
    arena: &mut UiArena,
    t: &EayTheme,
    key: u64,
    h: f32,
    pct: f32,
) -> NodeId {
    let anim = arena
        .animate_spring(key, pct.clamp(0.0, 1.0))
        .clamp(0.0, 1.0);
    sc_bar(arena, t, h, anim)
}
