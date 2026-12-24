//! Navbar menus: hovering a link grows the header downwards into a panel of pages. Moving to
//! another link reshapes the panel instead of closing it.

use crate::blocks::Tune;
use crate::navbar::{HEADER_H, WIDE_W};
use crate::{DocsApp, Msg, Nav};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, LiquidGlass};
use eayui_core::{
    AccessRole, Accessible, Action, BorderSides, CursorStyle, Easing, NodeId, UiArena, div, text,
    text_medium, text_no_wrap, text_semibold,
};
use menus::{COUNT, Menu, menu, menu_of};
use winit::keyboard::NamedKey;

mod menus;
mod sheet;

const KEY: u64 = 0x4D45_4741_0000_0000;
const HEIGHT: u64 = KEY + 1;
const OPEN: u64 = KEY + 2;
const PANEL: u64 = KEY + 3;
const TRIGGER: u64 = KEY + 0x10;
const CONTENT: u64 = KEY + 0x20;
const FADE: u64 = KEY + 0x100;

const EASE: Easing = Easing::CubicBezier(0.32, 0.72, 0.0, 1.0);
const GROW_SECS: f32 = 0.3;
const FADE_SECS: f32 = 0.22;
/// The old menu is gone before the new one is easy to read.
const OUT_SECS: f32 = 0.09;
/// How far a menu slides when another one takes its place.
const SLIDE: f32 = 28.0;

/// Which navbar menu is open, and how far it has grown.
#[derive(Clone, Copy, Default)]
pub(crate) struct Mega {
    pub(crate) open: Option<usize>,
    /// The menu in the panel, also while it closes.
    shown: usize,
    /// The menu that was there before.
    from: usize,
    /// Counts openings, so a menu does not fade from one of an earlier opening.
    opening: u64,
    /// Opened by a tap, which has no pointer that could leave.
    pinned: Option<usize>,
    /// Closed on purpose: stays closed until the pointer and the focus left the links.
    hold: bool,
    height: f32,
    /// `0` closed, `1` open.
    pub(crate) t: f32,
    /// The same for the sheet that narrow viewports have instead.
    pub(crate) sheet: f32,
}

impl Mega {
    /// Whether a menu is on screen, also while it closes.
    pub(crate) fn drawn(&self) -> bool {
        self.open.is_some() || self.t > 0.0 || self.sheet > 0.0
    }
}

impl DocsApp {
    /// A click on link `i`: opens its menu, or its page when the menu is open already.
    pub(crate) fn mega_click(&mut self, i: usize) {
        if self.mega.get().open == Some(i) {
            self.apply(Msg::Nav(menu(i).page));
        } else {
            let pinned = Some(i);
            self.mega.set(Mega {
                pinned,
                hold: false,
                ..self.mega.get()
            });
        }
    }

    /// Closes the menu until the pointer comes back to a link.
    pub(crate) fn mega_close(&self) {
        let mut m = self.mega.get();
        m.hold |= m.open.is_some();
        m.pinned = None;
        self.mega.set(m);
    }

    /// Decides which menu is open in this frame and moves the panel along.
    pub(crate) fn mega_update(&self, arena: &mut UiArena, enabled: bool) {
        let mut m = self.mega.get();
        let pointer = arena.pointer.pos;
        let link = pointer.and_then(|(x, y)| {
            let over = |i: &usize| {
                let bounds = arena.tracked_bounds(TRIGGER + *i as u64);
                bounds.is_some_and(|b| b.contains(x, y))
            };
            (0..COUNT).find(over)
        });
        let focused = arena
            .is_keyboard_focus_visible()
            .then(|| arena.focused_action())
            .flatten();
        let focus = focused.and_then(|id| {
            let is = |msg: Msg| Action::from(msg).id() == id;
            let on_link = (0..COUNT).find(|&i| is(Msg::MegaLink(i)));
            on_link.or(m.open.filter(|&i| {
                let menu = menu(i);
                let chips = menu.chips.1.iter().map(|c| c.1);
                let mut all = menu.entries.iter().map(|e| e.3).chain(chips);
                is(Msg::MegaOpen(i)) || all.any(is)
            }))
        });
        // The panel counts at its full size, so the pointer cannot outrun it.
        let top = self.overlay_h() - HEADER_H;
        let inside = pointer.is_some_and(|(_, y)| (top..self.overlay_h() + m.height).contains(&y));
        if pointer.is_some() {
            m.pinned = None;
        }
        let mut open = link.or(focus).or(m.open.filter(|_| inside)).or(m.pinned);
        if m.hold {
            m.hold = link.or(focus).is_some();
            open = None;
        }
        m.open = open.filter(|_| enabled);

        if let Some(i) = m.open
            && (i != m.shown || m.t <= 0.0)
        {
            if m.t <= 0.0 {
                m.opening += 1;
            }
            (m.from, m.shown) = (m.shown, i);
        }
        if m.open.is_some() {
            let size = arena.watched_size(CONTENT + m.shown as u64);
            m.height = size.map_or(0.0, |(_, h)| h);
        }
        let to = if m.open.is_some() { 1.0 } else { 0.0 };
        m.t = arena.animate_tween_from(OPEN, 0.0, to, GROW_SECS, EASE);
        if m.t < 0.002 && m.open.is_none() {
            m.t = 0.0;
        }
        m.sheet = self.sheet_update(arena);
        self.mega.set(m);
    }

    /// The links of the navbar.
    pub(crate) fn render_mega_links(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let c = &self.theme.colors;
        let m = self.mega.get();
        let mut links = Vec::with_capacity(COUNT);
        for i in 0..COUNT {
            let menu = menu(i);
            let (open, active) = (m.open == Some(i), menu_of(self.route) == Some(i));
            let color = if open || active { c.text } else { c.text_muted };
            let label = text_medium(arena, menu.label, color, 13.5);
            let mark = if active { 1.0 } else { 0.0 };
            let bar = div()
                .w_full()
                .h(2.0)
                .rounded(1.0)
                .bg(c.accent.with_alpha(mark))
                .build(arena);
            let act = Action::from(Msg::MegaLink(i));
            arena.bind_focus_key_focus(
                act.id(),
                NamedKey::ArrowDown,
                Action::from(Msg::MegaOpen(i)).id(),
            );
            let info = Accessible::new(AccessRole::Link, menu.label)
                .current(active)
                .expanded(open);
            links.push(
                div()
                    .col()
                    .shrink_0()
                    .items_center()
                    .gap(4.0)
                    .px(10.0)
                    .pt(8.0)
                    .rounded(self.theme.radius.md)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .track_bounds(TRIGGER + i as u64)
                    .accessible(info)
                    .children([text_no_wrap(arena, label), bar])
                    .build(arena),
            );
        }
        links
    }

    /// The panel under the header, while a menu is open or closing.
    pub(crate) fn render_mega_panel(&self, arena: &mut UiArena) -> Option<NodeId> {
        let m = self.mega.get();
        if m.open.is_none() && m.t <= 0.0 {
            return None;
        }
        // Glass has a rim, so there the header and its menu are one sheet behind the links.
        let (head, z) = if self.nav.glass {
            (HEADER_H, 49)
        } else {
            (0.0, 60)
        };
        let (t, c) = (&self.theme, &self.theme.colors);
        let to = if m.open.is_some() { m.height } else { 0.0 };
        let height = arena.animate_tween_from(HEIGHT, 0.0, to, GROW_SECS, EASE);

        // The open menu comes last, so it is on top of the ones that fade out.
        let mut layers = Vec::new();
        for i in (0..COUNT).filter(|&i| i != m.shown).chain([m.shown]) {
            let on = i == m.shown;
            let key = FADE + m.opening * COUNT as u64 + i as u64;
            let to = if on { 1.0 } else { 0.0 };
            let fade = arena.animate_tween(key, to, if on { FADE_SECS } else { OUT_SECS }, EASE);
            if fade <= 0.01 && !on {
                continue;
            }
            // Menus move like cards in a row: in from their own side, out to it.
            let side = if on {
                m.shown as f32 - m.from as f32
            } else {
                i as f32 - m.shown as f32
            };
            let x = (1.0 - fade) * SLIDE * side.clamp(-1.0, 1.0);
            let body = self.render_mega_menu(arena, i);
            layers.push(
                div()
                    .absolute()
                    .inset(Some(head), Some(0.0), None, Some(0.0))
                    .row()
                    .justify_center()
                    .track_bounds(CONTENT + i as u64)
                    .opacity(fade * m.t)
                    .translate(x, (m.t - 1.0) * 14.0)
                    .child(body)
                    .build(arena),
            );
        }
        let panel = div()
            .w_full()
            .h(head + height)
            .shrink_0()
            .clip()
            .blocks_pointer()
            .track_bounds(PANEL)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children(layers);
        let panel = if self.nav.glass {
            let glass = LiquidGlass::THICK.dark(t.is_dark());
            panel.liquid_glass(Tune::read(arena).tuned(glass, false))
        } else {
            panel.bg(c.surface)
        };
        let panel = panel.build(arena);
        let mut scrim = div().w_full().grow(1.0).bg(c.canvas.with_alpha(0.7 * m.t));
        if m.pinned.is_some() {
            scrim = scrim.on_click(Msg::MegaClose);
        }
        let scrim = scrim.build(arena);
        Some(
            div()
                .col()
                .absolute()
                .inset(
                    Some(self.overlay_h() - head),
                    Some(0.0),
                    Some(0.0),
                    Some(0.0),
                )
                .z_index(z)
                .children([panel, scrim])
                .build(arena),
        )
    }

    fn render_mega_menu(&self, arena: &mut UiArena, i: usize) -> NodeId {
        let (t, c) = (&self.theme, &self.theme.colors);
        let menu = menu(i);
        let words = [
            text_semibold(arena, menu.title, c.text, 21.0),
            text(arena, menu.text, c.text_secondary, 13.5),
            div().h(6.0).build(arena),
            Button::new(menu.button)
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .trailing_icon(IconKind::ArrowRight)
                .on_click(Msg::MegaOpen(i))
                .build(arena, t),
        ];
        let words = div()
            .col()
            .w(250.0)
            .shrink_0()
            .items_start()
            .gap(8.0)
            .children(words)
            .build(arena);

        let rows = self.render_mega_rows(arena, menu, 2);
        let grid = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(6.0)
            .children(rows)
            .build(arena);
        // Little room: the pages matter more than the words.
        let kids = if arena.viewport_width < WIDE_W {
            vec![grid]
        } else {
            vec![words, grid]
        };
        div()
            .row()
            .w_full()
            .max_w(1040.0)
            .gap(40.0)
            .px(t.space.xl)
            .pt(20.0)
            .pb(32.0)
            .children(kids)
            .build(arena)
    }

    /// The pages of `menu`, `columns` to a row, and its chips.
    fn render_mega_rows(&self, arena: &mut UiArena, menu: Menu, columns: usize) -> Vec<NodeId> {
        let (t, c) = (&self.theme, &self.theme.colors);
        let tile = c.canvas.with_alpha(if self.nav.glass { 0.45 } else { 1.0 });
        let mut rows = Vec::new();
        for pair in menu.entries.chunks(columns) {
            let tiles: Vec<NodeId> = pair
                .iter()
                .map(|&(icon, title, about, msg)| {
                    let icon = Icon::new(icon).size(16.0).color(c.text).build(arena, t);
                    let icon = div()
                        .row()
                        .w(34.0)
                        .h(34.0)
                        .shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded(t.radius.md)
                        .bg(c.elevated)
                        .child(icon)
                        .build(arena);
                    let words = [
                        text_medium(arena, title, c.text, 13.5),
                        text(arena, about, c.text_muted, 12.5),
                    ];
                    let words = div().col().min_w(0.0).gap(2.0).children(words).build(arena);
                    div()
                        .row()
                        .grow(1.0)
                        .basis(0.0)
                        .min_w(0.0)
                        .items_center()
                        .gap(12.0)
                        .p(10.0)
                        .rounded(t.radius.lg)
                        .bg(tile)
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(msg)
                        .accessible(Accessible::new(AccessRole::Link, title))
                        .children([icon, words])
                        .build(arena)
                })
                .collect();
            rows.push(div().row().w_full().gap(6.0).children(tiles).build(arena));
        }
        let (name, chips) = menu.chips;
        if !chips.is_empty() {
            let name = text(arena, name, c.text_muted, 12.5);
            let name = div().w(78.0).shrink_0().child(name).build(arena);
            let mut kids = vec![name];
            for (label, msg) in chips {
                let words = text_medium(arena, label, c.text, 12.5);
                kids.push(
                    div()
                        .row()
                        .shrink_0()
                        .px(11.0)
                        .py(5.0)
                        .rounded(t.radius.full)
                        .bg(c.elevated)
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(msg)
                        .accessible(Accessible::new(AccessRole::Link, label))
                        .child(text_no_wrap(arena, words))
                        .build(arena),
                );
            }
            let row = div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .gap(6.0)
                .px(14.0)
                .py(12.0)
                .rounded(t.radius.lg)
                .bg(tile)
                .children(kids)
                .build(arena);
            rows.push(row);
        }
        rows
    }

    /// The page behind the button of menu `i`.
    pub(crate) fn mega_page(i: usize) -> Nav {
        menu(i).page
    }
}

#[cfg(test)]
mod tests;
