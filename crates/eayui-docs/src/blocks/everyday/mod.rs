//! Blocks for everyday screens, one file per category (`indices 300..=323`): articles,
//! contact, dialogs, discussion, error pages, files, forms, gallery, notifications, profile,
//! release notes and store.
//!
//! Each file owns its entries, renderers and snippets. State lives in the arena (see the
//! [`crate::blocks::navbar`] kit: `key`, `pick`, `flag`, `set`, `toggle`).

mod articles;
mod contact;
mod dialogs;
mod discussion;
mod error_pages;
mod files;
mod forms;
mod gallery;
mod notifications;
mod profile;
mod release_notes;
mod store;

use super::navbar::{flag, group, key, pick, set, spread, stage, toggle};
use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use crate::code_syntax::CodeSyntax;
use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Icon, IconKind, Separator,
};
use eayui_core::{
    Action, CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena, auto_step_action, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Theme, block index and preview width a block is drawn with.
struct Cx<'a> {
    t: &'a EayTheme,
    i: usize,
    w: f32,
}

impl Cx<'_> {
    /// Whether the preview is too narrow for two columns.
    fn narrow(&self) -> bool {
        self.w < 640.0
    }
}

type Render = fn(&mut UiArena, &Cx) -> NodeId;

/// The blocks of one category and the code shown for them.
struct Family {
    blocks: &'static [(BlockEntry, Render)],
    ui: &'static str,
    builder: &'static str,
}

const FAMILIES: [Family; 12] = [
    articles::FAMILY,
    contact::FAMILY,
    dialogs::FAMILY,
    discussion::FAMILY,
    error_pages::FAMILY,
    files::FAMILY,
    forms::FAMILY,
    gallery::FAMILY,
    notifications::FAMILY,
    profile::FAMILY,
    release_notes::FAMILY,
    store::FAMILY,
];

/// Appends every everyday entry.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend(FAMILIES.iter().flat_map(|f| f.blocks).map(|(e, _)| *e));
}

/// Copyable snippet for everyday block `index`.
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let f = FAMILIES
        .iter()
        .find(|f| f.blocks.iter().any(|(e, _)| e.index == index))?;
    Some(match syntax {
        CodeSyntax::UiMacro => f.ui,
        CodeSyntax::Builder => f.builder,
    })
}

impl DocsApp {
    /// Draws everyday block `index`.
    pub(crate) fn render_everyday_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        let (e, render) = FAMILIES
            .iter()
            .flat_map(|f| f.blocks)
            .find(|(e, _)| e.index == index)?;
        let w = self.block_preview_width(arena, index, max_w);
        let t = &self.theme;
        let body = render(arena, &Cx { t, i: index, w });
        Some(self.block_card(arena, index, e.slug, e.title, e.summary, body, max_w, order))
    }
}

// ── Shared kit ──────────────────────────────────────────────────────────────

/// Catalog entry from `(index, slug, short name, title)`.
const fn entry(
    (index, slug, short_name, title): (usize, &'static str, &'static str, &'static str),
    category: BlockCategory,
    summary: &'static str,
    overview: &'static str,
    widgets: &'static [&'static str],
) -> BlockEntry {
    BlockEntry {
        index,
        slug,
        short_name,
        title,
        category,
        subgroup: None,
        summary,
        overview,
        widgets,
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    }
}

/// Bordered canvas with even padding.
fn page(arena: &mut UiArena, cx: &Cx, kids: Vec<NodeId>) -> NodeId {
    let pad = if cx.narrow() { 16.0 } else { 28.0 };
    let inner = div()
        .col()
        .w_full()
        .p(pad)
        .gap(20.0)
        .children(kids)
        .build(arena);
    stage(arena, cx.t, vec![inner])
}

/// The canvas with one card of at most `width` in the middle, over a dimmed page.
fn over_page(arena: &mut UiArena, cx: &Cx, width: f32, card: NodeId) -> NodeId {
    let card = div().w_full().max_w(width).child(card).build(arena);
    let inner = div()
        .row()
        .w_full()
        .justify_center()
        .px(16.0)
        .py(40.0)
        .bg(cx.t.colors.elevated.with_alpha(0.45))
        .child(card)
        .build(arena);
    stage(arena, cx.t, vec![inner])
}

/// Raised surface.
fn panel(arena: &mut UiArena, t: &EayTheme, gap: f32, kids: Vec<NodeId>) -> NodeId {
    div()
        .col()
        .w_full()
        .p(16.0)
        .gap(gap)
        .rounded(t.radius.lg)
        .bg(t.colors.surface)
        .border(1.0, t.colors.border)
        .children(kids)
        .build(arena)
}

/// Column that shares its row with weight `grow`.
fn column(arena: &mut UiArena, grow: f32, gap: f32, kids: Vec<NodeId>) -> NodeId {
    div()
        .col()
        .grow(grow)
        .basis_0()
        .min_w(0.0)
        .gap(gap)
        .children(kids)
        .build(arena)
}

/// Two parts side by side, or stacked when the preview is narrow.
fn split(
    arena: &mut UiArena,
    cx: &Cx,
    (left, left_grow): (Vec<NodeId>, f32),
    (right, right_grow): (Vec<NodeId>, f32),
) -> NodeId {
    if cx.narrow() {
        let kids = left.into_iter().chain(right);
        return div().col().w_full().gap(16.0).children(kids).build(arena);
    }
    let kids = [
        column(arena, left_grow, 16.0, left),
        column(arena, right_grow, 16.0, right),
    ];
    div()
        .row()
        .w_full()
        .items_start()
        .gap(24.0)
        .children(kids)
        .build(arena)
}

/// Heading with a line of muted text under it.
fn heading(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str, size: f32) -> NodeId {
    let kids = [
        text_semibold(arena, title, t.colors.text, size),
        text(arena, sub, t.colors.text_muted, 13.0),
    ];
    div()
        .col()
        .w_full()
        .min_w(0.0)
        .gap(5.0)
        .children(kids)
        .build(arena)
}

/// Bold line over a muted one, filling the space left in a row.
fn two_lines(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str) -> NodeId {
    let kids = [
        text_medium(arena, title, t.colors.text, 13.0),
        text(arena, sub, t.colors.text_muted, 11.5),
    ];
    div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(2.0)
        .children(kids)
        .build(arena)
}

fn row(arena: &mut UiArena, gap: f32, kids: Vec<NodeId>) -> NodeId {
    div()
        .row()
        .w_full()
        .items_center()
        .gap(gap)
        .children(kids)
        .build(arena)
}

fn wrapped(arena: &mut UiArena, gap: f32, kids: Vec<NodeId>) -> NodeId {
    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(gap)
        .children(kids)
        .build(arena)
}

fn muted(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    text(arena, s, t.colors.text_muted, 12.0)
}

/// One-line caption in the monospace face.
fn mono(arena: &mut UiArena, t: &EayTheme, s: impl Into<String>) -> NodeId {
    let n = text_mono(arena, s, t.colors.text_muted, 11.0);
    text_no_wrap(arena, n)
}

fn rule(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    Separator::horizontal().build(arena, t)
}

fn button(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    action: Action,
) -> NodeId {
    Button::new(label)
        .variant(variant)
        .size(ButtonSize::Sm)
        .on_click(action)
        .build(arena, t)
}

/// Filter pill.
fn chip(arena: &mut UiArena, t: &EayTheme, label: &str, on: bool, action: Action) -> NodeId {
    let c = &t.colors;
    let (fg, bg) = if on {
        (c.on_accent, c.accent)
    } else {
        (c.text_secondary, c.surface)
    };
    let l = text_medium(arena, label, fg, 12.0);
    let l = text_no_wrap(arena, l);
    div()
        .row()
        .items_center()
        .shrink_0()
        .px(12.0)
        .py(6.0)
        .rounded(t.radius.full)
        .bg(bg)
        .border(1.0, if on { c.accent } else { c.border })
        .cursor(CursorStyle::Pointer)
        .press_effect(action)
        .on_click(action)
        .child(l)
        .build(arena)
}

/// Icon on a soft square tile.
fn tile(arena: &mut UiArena, t: &EayTheme, icon: IconKind, color: Rgba, side: f32) -> NodeId {
    let glyph = Icon::new(icon)
        .size(side * 0.46)
        .color(color)
        .build(arena, t);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(side)
        .h(side)
        .shrink_0()
        .rounded(side * 0.28)
        .bg(color.with_alpha(0.14))
        .child(glyph)
        .build(arena)
}

fn face(arena: &mut UiArena, t: &EayTheme, name: &str, px: f32) -> NodeId {
    Avatar::new(name).custom_size(px).build(arena, t)
}

fn badge(arena: &mut UiArena, t: &EayTheme, label: &str, tone: BadgeTone) -> NodeId {
    Badge::new(label).tone(tone).build(arena, t)
}

/// A painted landscape that stands in for a photo; `seed` picks its colours.
fn scenery(arena: &mut UiArena, seed: usize, height: f32, radius: f32) -> NodeId {
    const SKIES: [[u32; 3]; 8] = [
        [0x1E3A5F, 0xE98A5B, 0xF6D7A7],
        [0x0E4D64, 0x4FB0A5, 0xD7F0D0],
        [0x3B1F4A, 0xB44A6E, 0xF4A776],
        [0x243B6B, 0x6E8FD8, 0xE4ECFB],
        [0x4A2C17, 0xC98A3B, 0xF8E3B0],
        [0x123524, 0x5E9B5A, 0xE6EFB8],
        [0x2B2B45, 0x7B6BC9, 0xF0C5DF],
        [0x5A1F2B, 0xD9604C, 0xFBD9B8],
    ];
    let [deep, mid, light] = SKIES[seed % SKIES.len()].map(Rgba::hex);
    let sun = height * 0.3;
    let hill = |arena: &mut UiArena, left: f32, right: f32, top: f32, color: Rgba| {
        div()
            .absolute()
            .inset(Some(height * top), Some(right), Some(-height), Some(left))
            .rounded(height)
            .bg(color)
            .build(arena)
    };
    let unit = height / 200.0;
    let shift = (seed % 3) as f32 * 26.0 * unit;
    let kids = [
        div()
            .absolute()
            .inset(Some(height * 0.2), Some(34.0 * unit + shift), None, None)
            .w(sun)
            .h(sun)
            .rounded(sun)
            .bg(light)
            .build(arena),
        hill(
            arena,
            60.0 * unit + shift,
            -90.0 * unit,
            0.58,
            mid.lerp(deep, 0.45),
        ),
        hill(arena, -70.0 * unit, 50.0 * unit + shift, 0.7, deep),
    ];
    div()
        .w_full()
        .h(height)
        .rounded(radius)
        .clip()
        .bg_gradient(Gradient::linear_stops(180.0, &[deep, mid, light]))
        .children(kids)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_everyday_block_renders_at_desktop_and_mobile_width() {
        let app = DocsApp::default();
        for max_w in [1100.0, 360.0] {
            for (e, _) in FAMILIES.iter().flat_map(|f| f.blocks) {
                let mut arena = UiArena::default();
                let node = app.render_everyday_block(&mut arena, e.index, max_w, 0);
                assert!(node.is_some(), "{}", e.slug);
            }
        }
    }
}
