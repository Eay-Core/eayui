//! `Navbar` category blocks (`indices 200..=244`, 45 blocks), grouped as:
//! - `Link highlights` (9) — [`links`]
//! - `Surface and theme` (5) — [`surface`]
//! - `Cells and splits` (6) — [`cells`]
//! - `Two rows` (5) — [`two_rows`]
//! - `Mobile and drawers` (4) — [`mobile`]
//! - `Mega menus` (8) — [`mega`]
//! - Search, accounts, page headers, meters, players, toolbars, shops, CTAs (8) — [`others`]
//!
//! All interactivity uses arena auto-state keyed by [`key`], so no app state struct is needed.

mod catalog;
mod cells;
mod links;
mod mega;
mod mobile;
mod others;
mod surface;
mod two_rows;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_set_action, auto_toggle_action, div, text,
    text_medium, text_no_wrap, text_semibold,
};

/// Appends all 45 `Navbar` entries in canonical subgroup display order.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend_from_slice(catalog::ENTRIES);
}

impl DocsApp {
    /// Dispatches rendering for `Navbar` category blocks (`200..=244`).
    pub(crate) fn render_navbar_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        let w = self.block_preview_width(arena, index, max_w);
        let body = match index {
            200..=208 => links::render(self, arena, index, w),
            209..=213 => surface::render(self, arena, index, w),
            214..=219 => cells::render(self, arena, index, w),
            220..=224 => two_rows::render(self, arena, index, w),
            225..=228 => mobile::render(self, arena, index, w),
            229..=236 => mega::render(self, arena, index, w),
            237..=244 => others::render(self, arena, index, w),
            _ => return None,
        };
        let e = catalog::ENTRIES.iter().find(|e| e.index == index)?;
        Some(self.block_card(arena, index, e.slug, e.title, body, max_w, order))
    }
}

// ── Shared kit ──────────────────────────────────────────────────────────────

/// Primary routes reused by most bars.
pub(super) const ROUTES: [&str; 5] = ["Product", "Solutions", "Pricing", "Docs", "Company"];

/// Auto-state key for `slot` (`0..32`) of navbar block `index`.
#[must_use]
pub(super) const fn key(index: usize, slot: u64) -> u64 {
    0x4E42_0000 + (index as u64) * 32 + slot
}

/// Current value of the integer auto-state `slot`, clamped to `0..n`.
pub(super) fn pick(arena: &mut UiArena, index: usize, slot: u64, n: usize, init: usize) -> usize {
    arena.auto_int(key(index, slot), init as i64, 0, n.saturating_sub(1) as i64) as usize
}

/// Current value of the boolean auto-state `slot`.
pub(super) fn flag(arena: &mut UiArena, index: usize, slot: u64, init: bool) -> bool {
    arena.auto_bool(key(index, slot), init)
}

/// Click action setting integer `slot` to `v`.
#[must_use]
pub(super) const fn set(index: usize, slot: u64, v: usize) -> eayui_core::Action {
    eayui_core::Action::from_id(auto_set_action(key(index, slot), v as u16))
}

/// Click action flipping boolean `slot`.
#[must_use]
pub(super) const fn toggle(index: usize, slot: u64) -> eayui_core::Action {
    eayui_core::Action::from_id(auto_toggle_action(key(index, slot)))
}

/// Click action for a choice that changes more than one value: [`asked`] reads it.
#[must_use]
pub(super) const fn ask(index: usize, slot: u64, v: usize) -> eayui_core::Action {
    set(index, slot, v + 1)
}

/// [`set`] for the setters of components that count their rows, days or tabs themselves.
pub(super) fn set_each(index: usize, slot: u64) -> impl Fn(usize) -> eayui_core::AutoSet {
    move |value| {
        let key = key(index, slot);
        eayui_core::AutoSet { key, value }
    }
}

/// [`ask`] for the same setters.
pub(super) fn ask_each(index: usize, slot: u64) -> impl Fn(usize) -> eayui_core::AutoSet {
    let set = set_each(index, slot);
    move |i| set(i + 1)
}

/// What a click asked for with [`ask`] (below `n`), once.
pub(super) fn asked(arena: &mut UiArena, index: usize, slot: u64, n: usize) -> Option<usize> {
    let wanted = pick(arena, index, slot, n + 1, 0).checked_sub(1)?;
    put(arena, index, slot, 0);
    Some(wanted)
}

/// Sets integer `slot` to `v` now.
pub(super) fn put(arena: &mut UiArena, index: usize, slot: u64, v: usize) {
    arena.set_auto_int(key(index, slot), v as i64);
}

/// A short list in `slots`, of numbers from 1 to `max`; it starts as `init`.
pub(super) fn list(
    arena: &mut UiArena,
    index: usize,
    slots: std::ops::Range<u64>,
    max: usize,
    init: &[usize],
) -> Vec<usize> {
    let init = init.iter().copied().chain(std::iter::repeat(0));
    let all: Vec<_> = slots
        .zip(init)
        .map(|(slot, first)| pick(arena, index, slot, max + 1, first))
        .collect();
    all.into_iter().take_while(|v| *v > 0).collect()
}

/// Replaces the [`list`] in `slots`.
pub(super) fn put_list(
    arena: &mut UiArena,
    index: usize,
    slots: std::ops::Range<u64>,
    items: &[usize],
) {
    for (i, slot) in slots.enumerate() {
        put(arena, index, slot, items.get(i).copied().unwrap_or(0));
    }
}

/// Accent tile + wordmark.
pub(super) fn brand(arena: &mut UiArena, t: &EayTheme, name: &str, icon: IconKind) -> NodeId {
    let c = &t.colors;
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(c.on_accent)
        .build(arena, t);
    let tile = div()
        .row()
        .items_center()
        .justify_center()
        .w(24.0)
        .h(24.0)
        .shrink_0()
        .rounded(7.0)
        .bg(c.accent)
        .child(glyph)
        .build(arena);
    let word = text_semibold(arena, name, c.text, 14.0);
    let word = text_no_wrap(arena, word);
    div()
        .row()
        .items_center()
        .gap(8.0)
        .shrink_0()
        .children([tile, word])
        .build(arena)
}

/// Plain text link with hover wash; `active` brightens and bolds it.
pub(super) fn link(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    active: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let lbl = if active {
        text_medium(arena, label, c.text, 13.0)
    } else {
        text(arena, label, c.text_muted, 13.0)
    };
    let lbl = text_no_wrap(arena, lbl);
    div()
        .row()
        .items_center()
        .shrink_0()
        .px(10.0)
        .py(6.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .child(lbl)
        .build(arena)
}

/// Small button in `variant`.
pub(super) fn btn(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    variant: ButtonVariant,
) -> NodeId {
    Button::new(label)
        .size(ControlSize::Sm)
        .variant(variant)
        .build(arena, t)
}

/// 30px square icon button; `action` makes it clickable.
pub(super) fn icon_btn(
    arena: &mut UiArena,
    t: &EayTheme,
    icon: IconKind,
    action: Option<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let glyph = Icon::new(icon)
        .size(15.0)
        .color(c.text_secondary)
        .build(arena, t);
    let mut b = div()
        .row()
        .items_center()
        .justify_center()
        .w(30.0)
        .h(30.0)
        .shrink_0()
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .child(glyph);
    if let Some(a) = action {
        b = b.cursor(CursorStyle::Pointer).on_click(a);
    }
    b.build(arena)
}

/// `left | center | right` bar row.
pub(super) fn spread(arena: &mut UiArena, kids: Vec<NodeId>) -> NodeId {
    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .children(kids)
        .build(arena)
}

/// Horizontal group with `gap`.
pub(super) fn group(arena: &mut UiArena, gap: f32, kids: Vec<NodeId>) -> NodeId {
    div()
        .row()
        .items_center()
        .gap(gap)
        .children(kids)
        .build(arena)
}

/// Skeleton page content so each navbar is shown in context.
pub(super) fn page_stub(arena: &mut UiArena, t: &EayTheme, h: f32) -> NodeId {
    let c = &t.colors;
    let line = |arena: &mut UiArena, w: f32, hh: f32| {
        div().w(w).h(hh).rounded(4.0).bg(c.elevated).build(arena)
    };
    let title = line(arena, 220.0, 14.0);
    let sub = line(arena, 320.0, 8.0);
    let sub2 = line(arena, 260.0, 8.0);
    let cards: Vec<NodeId> = (0..3)
        .map(|_| {
            div()
                .grow(1.0)
                .basis_0()
                .h(56.0)
                .rounded(t.radius.md)
                .border(1.0, c.border)
                .bg(c.surface)
                .build(arena)
        })
        .collect();
    let card_row = div().row().w_full().gap(10.0).children(cards).build(arena);
    div()
        .col()
        .w_full()
        .min_h(h)
        .p(20.0)
        .gap(10.0)
        .children([title, sub, sub2, card_row])
        .build(arena)
}

/// Rounded canvas holding a navbar and the page below it.
pub(super) fn stage(arena: &mut UiArena, t: &EayTheme, kids: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.canvas)
        .clip()
        .children(kids)
        .build(arena)
}

/// Standard surface bar: padded row with a bottom hairline.
pub(super) fn bar(arena: &mut UiArena, t: &EayTheme, kids: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    let inner = spread(arena, kids);
    div()
        .row()
        .w_full()
        .px(16.0)
        .py(10.0)
        .bg(c.surface)
        .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .child(inner)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_navbar_block_renders_at_desktop_and_mobile_width() {
        let app = DocsApp::default();
        for max_w in [1100.0, 360.0] {
            for e in catalog::ENTRIES {
                let mut arena = UiArena::default();
                assert!(
                    app.render_navbar_block(&mut arena, e.index, max_w, 0)
                        .is_some(),
                    "{}",
                    e.slug
                );
            }
        }
    }
}
