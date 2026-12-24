//! Modular showcase blocks of the `/blocks` categories (`indices 30..=62`).
//! Their state lives in the arena.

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
mod testimonials;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use eayui_components::{Checkbox, Switch};
use eayui_core::{
    Action, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap,
    text_semibold,
};

/// The selected tab or filter of `block`.
fn tab(arena: &mut UiArena, block: usize) -> usize {
    pick(arena, block, 0, 16, 0)
}

/// Whether switch `bit` of `block` is on. The first one starts on, so nothing opens empty.
fn is_on(arena: &mut UiArena, block: usize, bit: u8) -> bool {
    // The onboarding checklist and the control center start with two.
    let first = bit == 0 || (bit == 1 && matches!(block, 55 | 58));
    flag(arena, block, 1 + u64::from(bit), first)
}

/// Click action selecting tab `opt` of `block`.
const fn act_tab(block: usize, opt: usize) -> Action {
    set(block, 0, opt)
}

/// Click action flipping switch `bit` of `block`.
const fn act_toggle(block: usize, bit: u8) -> Action {
    toggle(block, 1 + bit as u64)
}

/// Appends all 33 showcase catalog entries (`indices 30..=62`) into `out`.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend_from_slice(marketing_entries::ENTRIES);
    out.extend_from_slice(app_entries::ENTRIES);
}

impl DocsApp {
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
            BlockMeta { index, slug, title },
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
    action: Action,
) -> NodeId {
    let c = &t.colors;
    let sp = arena
        .animate_spring(
            0x5343_5049_0000_0000 ^ action.id(),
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
    action: Action,
) -> NodeId {
    Switch::new(title, on)
        .description(desc)
        .card(true)
        .full_width(true)
        .on_click(action)
        .build(arena, t)
}

pub(super) fn sc_check_item(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    checked: bool,
    action: Action,
) -> NodeId {
    Checkbox::from_bool(checked)
        .label(label)
        .card(true)
        .full_width(true)
        .on_click(action)
        .build(arena, t)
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
