//! Blocks for everyday screens, one file per category (`indices 71..=73` and `300..=436`): from
//! articles and authentication to teams and todo lists.
//!
//! Each file owns its entries and renderers. State lives in the arena (see the
//! [`crate::blocks::navbar`] kit: `key`, `pick`, `flag`, `set`, `toggle`).

mod account;
mod agent_desk;
mod agent_dots;
mod agent_voice;
mod ai_agent;
mod ai_answers;
mod amplifier;
mod articles;
mod auth;
mod awards;
mod beats;
mod before_after;
mod card_payment;
mod careers;
mod carousel;
mod chat;
mod chat_groups;
mod checkout;
mod common_day;
mod comparison;
mod contact;
mod countdown;
mod crud;
mod dashboard;
mod dashboard_live;
mod departures;
mod device_screens;
mod devices;
mod dialogs;
mod diff_review;
mod discussion;
mod error_pages;
mod events;
mod files;
mod focus;
mod forms;
mod forms_in_place;
mod forms_live;
mod gallery;
mod gauges;
mod gift;
mod grouped_table;
mod habits;
mod integration;
mod invoices;
mod keyboard_shop;
mod logos;
mod map;
mod monitoring;
mod music;
mod newsletter;
mod notifications;
mod nusantara;
mod play_screens;
mod process;
mod product_cards;
mod profile;
mod puzzle;
mod referral;
mod release_notes;
mod reviews;
mod search;
mod settings;
mod settings_roles;
mod shifts;
mod skeletons;
mod sleep_app;
mod slow_requests;
mod stepper;
mod storage;
mod store;
mod stream;
mod studio;
mod success;
mod team;
mod todo;
mod video;
mod vote;
mod wearables;
mod web3;
mod wip_board;

use super::navbar::{asked, flag, key, pick, set, toggle};
use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Icon, IconKind, Separator,
    TextInput, ui,
};
use eayui_core::{
    AccessRole, Accessible, Action, CursorStyle, EayTheme, Gradient, NodeId, Rgba, UiArena,
    auto_step_action, text_no_wrap,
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

/// The blocks of one category.
type Family = &'static [(BlockEntry, Render)];

const FAMILIES: [Family; 75] = [
    account::FAMILY,
    agent_desk::FAMILY,
    agent_dots::FAMILY,
    agent_voice::FAMILY,
    ai_agent::FAMILY,
    ai_answers::FAMILY,
    amplifier::FAMILY,
    articles::FAMILY,
    auth::FAMILY,
    awards::FAMILY,
    beats::FAMILY,
    before_after::FAMILY,
    card_payment::FAMILY,
    careers::FAMILY,
    carousel::FAMILY,
    chat::FAMILY,
    checkout::FAMILY,
    common_day::FAMILY,
    comparison::FAMILY,
    contact::FAMILY,
    countdown::FAMILY,
    crud::FAMILY,
    dashboard::FAMILY,
    departures::FAMILY,
    devices::FAMILY,
    dialogs::FAMILY,
    diff_review::FAMILY,
    discussion::FAMILY,
    error_pages::FAMILY,
    events::FAMILY,
    files::FAMILY,
    focus::FAMILY,
    forms::FAMILY,
    forms_live::FAMILY,
    gallery::FAMILY,
    gauges::FAMILY,
    gift::FAMILY,
    grouped_table::FAMILY,
    habits::FAMILY,
    integration::FAMILY,
    invoices::FAMILY,
    keyboard_shop::FAMILY,
    logos::FAMILY,
    map::FAMILY,
    monitoring::FAMILY,
    music::FAMILY,
    newsletter::FAMILY,
    notifications::FAMILY,
    nusantara::FAMILY,
    play_screens::FAMILY,
    process::FAMILY,
    product_cards::FAMILY,
    profile::FAMILY,
    referral::FAMILY,
    release_notes::FAMILY,
    reviews::FAMILY,
    search::FAMILY,
    settings::FAMILY,
    shifts::FAMILY,
    skeletons::FAMILY,
    sleep_app::FAMILY,
    slow_requests::FAMILY,
    stepper::FAMILY,
    storage::FAMILY,
    store::FAMILY,
    stream::FAMILY,
    studio::FAMILY,
    success::FAMILY,
    team::FAMILY,
    todo::FAMILY,
    video::FAMILY,
    vote::FAMILY,
    wearables::FAMILY,
    web3::FAMILY,
    wip_board::FAMILY,
];

/// Appends every everyday entry.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend(FAMILIES.iter().flat_map(|f| *f).map(|(e, _)| *e));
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
            .flat_map(|f| *f)
            .find(|(e, _)| e.index == index)?;
        let w = self.block_preview_width(arena, index, max_w);
        let t = &self.theme;
        let body = render(arena, &Cx { t, i: index, w });
        Some(self.block_card(arena, index, e.slug, e.title, body, max_w, order))
    }
}

// ── Shared kit ──────────────────────────────────────────────────────────────

/// Catalog entry from `(index, slug, short name, title)` and `(category, sub-category)`.
const fn entry(
    (index, slug, short_name, title): (usize, &'static str, &'static str, &'static str),
    (category, subgroup): (BlockCategory, &'static str),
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
        subgroup,
        summary,
        overview,
        widgets,
        faqs: &[STD_FAQ_THEME, STD_FAQ_RESPONSIVE],
    }
}

/// Bordered canvas with even padding.
fn page(arena: &mut UiArena, cx: &Cx, kids: Vec<NodeId>) -> NodeId {
    let pad = if cx.narrow() { 16.0 } else { 28.0 };
    ui!(arena, cx.t =>
        Column(
            w_full,
            rounded: cx.t.radius.lg,
            border: (1.0, cx.t.colors.border),
            bg: cx.t.colors.canvas,
            clip,
            children: [
                Column(w_full, p: pad, gap: 20.0, children: [..kids]),
            ],
        )
    )
}

/// Surface with a border, for a part of the page that belongs together.
fn card(arena: &mut UiArena, cx: &Cx, kids: Vec<NodeId>) -> NodeId {
    ui!(arena, cx.t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: cx.t.radius.lg,
            bg: cx.t.colors.surface,
            border: (1.0, cx.t.colors.border),
            children: [..kids],
        )
    )
}

/// Whether `text` looks like a whole mail address.
fn is_mail(text: &str) -> bool {
    let parts = text.trim().split_once('@');
    parts.is_some_and(|(name, host)| {
        !name.is_empty() && host.split('.').all(|p| !p.is_empty()) && host.contains('.')
    })
}

/// The canvas with one card of at most `width` in the middle, over a dimmed page.
fn over_page(arena: &mut UiArena, cx: &Cx, width: f32, card: NodeId) -> NodeId {
    ui!(arena, cx.t =>
        Column(
            w_full,
            rounded: cx.t.radius.lg,
            border: (1.0, cx.t.colors.border),
            bg: cx.t.colors.canvas,
            clip,
            children: [
                Row(
                    w_full,
                    justify_center,
                    px: 16.0,
                    py: if cx.narrow() { 16.0 } else { 40.0 },
                    bg: cx.t.colors.elevated.with_alpha(0.45),
                    child: Container(w_full, max_w: width, child: card),
                ),
            ],
        )
    )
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
        return ui!(arena, cx.t => Column(w_full, gap: 16.0, children: [..kids]));
    }
    ui!(arena, cx.t =>
        Row(
            w_full,
            items_start,
            gap: 24.0,
            children: [
                Column(grow: left_grow, basis_0, min_w: 0.0, gap: 16.0, children: [..left]),
                Column(grow: right_grow, basis_0, min_w: 0.0, gap: 16.0, children: [..right]),
            ],
        )
    )
}

/// Heading with a line of muted text under it.
fn heading(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str, size: f32) -> NodeId {
    ui!(arena, t =>
        Column(
            w_full,
            min_w: 0.0,
            gap: 5.0,
            children: [
                Text(title, color: t.colors.text, size: size, weight: SemiBold),
                Text(sub, color: t.colors.text_muted, size: 13.0),
            ],
        )
    )
}

/// Bold line over a muted one, filling the space left in a row.
fn two_lines(arena: &mut UiArena, t: &EayTheme, title: &str, sub: &str) -> NodeId {
    ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 2.0,
            children: [
                Text(title, color: t.colors.text, size: 13.0, weight: Medium),
                Text(sub, color: t.colors.text_muted, size: 11.5),
            ],
        )
    )
}

fn rule(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    Separator::horizontal().build(arena, t)
}

/// Filter pill.
fn chip(arena: &mut UiArena, t: &EayTheme, label: &str, on: bool, action: Action) -> NodeId {
    let c = &t.colors;
    let (fg, bg) = if on {
        (c.on_accent, c.accent)
    } else {
        (c.text_secondary, c.surface)
    };
    ui!(arena, t =>
        Row(
            items_center,
            shrink_0,
            px: 12.0,
            py: 6.0,
            rounded: t.radius.full,
            bg: bg,
            border: (1.0, if on { c.accent } else { c.border }),
            cursor: CursorStyle::Pointer,
            press_effect: action,
            on_click: action,
            child: Text(label, color: fg, size: 12.0, weight: Medium, no_wrap),
        )
    )
}

/// Row that lights up under the pointer and runs `action`; `on` marks the chosen one.
fn choice(
    arena: &mut UiArena,
    t: &EayTheme,
    (label, on): (&str, bool),
    kids: Vec<NodeId>,
    action: Action,
) -> NodeId {
    let c = &t.colors;
    let edge = if on { c.accent } else { c.border };
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            p: 10.0,
            rounded: t.radius.md,
            bg: if on { c.accent_subtle } else { c.surface },
            border: (1.0, edge),
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            on_click: action,
            accessible: Accessible::new(AccessRole::Button, label).selected(on),
            children: [..kids],
        )
    )
}

/// The round mark of a [`choice`]: ticked, or an empty ring.
fn mark(arena: &mut UiArena, t: &EayTheme, on: bool) -> NodeId {
    let c = &t.colors;
    if on {
        return ui!(arena, t => Icon(IconKind::CircleCheck, size: 18.0, color: c.accent));
    }
    ui!(arena, t =>
        Container(w: 16.0, h: 16.0, shrink_0, m: 1.0, rounded: 8.0, border: (1.5, c.border_strong))
    )
}

/// What is typed in the field of `slot`, which starts as `start`.
fn typed(arena: &mut UiArena, cx: &Cx, slot: u64, start: &str) -> String {
    arena.auto_field(key(cx.i, slot), start, None).0
}

/// The field whose text [`typed`] reads from the same `slot`.
fn field<'a>(cx: &Cx, slot: u64, label: &'a str, value: &'a str) -> TextInput<'a> {
    TextInput::new(value).label(label).field_id(key(cx.i, slot))
}

/// Card for the end of a task, with a button that starts it again.
fn finished(
    arena: &mut UiArena,
    cx: &Cx,
    (icon, color): (IconKind, Rgba),
    (title, sub): (&str, &str),
    (again, action): (&str, Action),
) -> NodeId {
    let card = ui!(arena, cx.t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: cx.t.radius.lg,
            bg: cx.t.colors.surface,
            border: (1.0, cx.t.colors.border),
            children: [
                tile(arena, cx.t, icon, color, 46.0),
                heading(arena, cx.t, title, sub, 18.0),
                Button(
                    again,
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    on_click: action,
                ),
            ],
        )
    );
    over_page(arena, cx, 420.0, card)
}

/// Icon on a soft square tile.
fn tile(arena: &mut UiArena, t: &EayTheme, icon: IconKind, color: Rgba, side: f32) -> NodeId {
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: side,
            h: side,
            shrink_0,
            rounded: side * 0.28,
            bg: color.with_alpha(0.14),
            child: Icon(icon, size: side * 0.46, color: color),
        )
    )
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
        ui!(arena =>
            Container(
                absolute,
                inset: (Some(height * top), Some(right), Some(-height), Some(left)),
                rounded: height,
                bg: color,
            )
        )
    };
    let unit = height / 200.0;
    let shift = (seed % 3) as f32 * 26.0 * unit;
    ui!(arena =>
        Container(
            w_full,
            h: height,
            rounded: radius,
            clip,
            bg_gradient: Gradient::linear_stops(180.0, &[deep, mid, light]),
            children: [
                Container(
                    absolute,
                    inset: (Some(height * 0.2), Some(34.0 * unit + shift), None, None),
                    w: sun,
                    h: sun,
                    rounded: sun,
                    bg: light,
                ),
                hill(arena, 60.0 * unit + shift, -90.0 * unit, 0.58, mid.lerp(deep, 0.45)),
                hill(arena, -70.0 * unit, 50.0 * unit + shift, 0.7, deep),
            ],
        )
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_more;
#[cfg(test)]
mod tests_tools;

#[cfg(test)]
mod render_tests {
    use super::*;

    #[test]
    fn every_everyday_block_renders_at_desktop_and_mobile_width() {
        let app = DocsApp::default();
        for max_w in [1100.0, 360.0] {
            for (e, _) in FAMILIES.iter().flat_map(|f| *f) {
                let mut arena = UiArena::default();
                let node = app.render_everyday_block(&mut arena, e.index, max_w, 0);
                assert!(node.is_some(), "{}", e.slug);
            }
        }
    }
}
