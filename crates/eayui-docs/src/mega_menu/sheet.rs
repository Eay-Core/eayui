//! The menu of narrow viewports: the header grows into a sheet over the whole page, with the
//! navbar menus as large titles that unfold.

use super::menus::{COUNT, menu, menu_of};
use super::{EASE, GROW_SECS, KEY};
use crate::blocks::Tune;
use crate::navbar::{HEADER_H, NARROW_W};
use crate::{DocsApp, Msg, Nav};
use eayui_components::{
    Button, ButtonVariant, ControlSize, Icon, IconKind, LiquidGlass, Separator, Switch,
};
use eayui_core::{
    AccessRole, Accessible, CursorStyle, NodeId, ScrollId, UiArena, div, text_medium, text_no_wrap,
    text_semibold,
};

const SHEET: u64 = KEY + 4;
const SECTION: u64 = KEY + 0x40;
const UNFOLD: u64 = KEY + 0x50;
const TURN: u64 = KEY + 0x60;
const SCROLL: ScrollId = 9410;
/// From this width two pages fit side by side.
const TWO_COLUMNS_W: f32 = 560.0;

impl DocsApp {
    /// Moves the sheet along: `0` closed, `1` open.
    pub(super) fn sheet_update(&self, arena: &mut UiArena) -> f32 {
        let open = self.nav.menu_open && arena.viewport_width < NARROW_W;
        let to = if open { 1.0 } else { 0.0 };
        let now = arena.animate_tween_from(SHEET, 0.0, to, GROW_SECS, EASE);
        if open || now >= 0.002 { now } else { 0.0 }
    }

    /// The header content of narrow viewports: the brand in the middle, search and menu right.
    pub(crate) fn render_narrow_bar(&self, arena: &mut UiArena, brand: NodeId) -> NodeId {
        let side = || div().row().grow(1.0).basis(0.0).items_center().gap(4.0);
        let left = side().build(arena);
        let search = self.search_field(arena, false, false);
        let menu = self.render_menu_btn(arena);
        let right = side().justify_end().children([search, menu]).build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .px(self.theme.space.md)
            .children([left, brand, right])
            .build(arena)
    }

    /// Two lines that turn into a cross.
    fn render_menu_btn(&self, arena: &mut UiArena) -> NodeId {
        let t = self.mega.get().sheet;
        let lines = [-1.0, 1.0].map(|side: f32| {
            div()
                .absolute()
                .inset(Some(19.25), None, None, Some(11.0))
                .w(18.0)
                .h(1.5)
                .rounded(1.0)
                .bg(self.theme.colors.text)
                .translate(0.0, side * 3.5 * (1.0 - t))
                .rotate(side * 45.0 * t)
                .build(arena)
        });
        let open = self.nav.menu_open;
        div()
            .w(40.0)
            .h(40.0)
            .shrink_0()
            .rounded(self.theme.radius.md)
            .hover_bg(self.theme.colors.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(Msg::ToggleNavMenu)
            .accessible(Accessible::new(AccessRole::Button, "Menu").expanded(open))
            .children(lines)
            .build(arena)
    }

    /// The sheet under the header, while it is open or closing.
    pub(crate) fn render_nav_sheet(&self, arena: &mut UiArena) -> Option<NodeId> {
        let grown = self.mega.get().sheet;
        if grown <= 0.0 {
            return None;
        }
        let (t, c) = (&self.theme, &self.theme.colors);
        let mut kids: Vec<NodeId> = (0..COUNT)
            .map(|i| self.render_sheet_section(arena, i))
            .collect();
        kids.push(div().h(8.0).shrink_0().build(arena));
        kids.push(Separator::horizontal().build(arena, t));
        kids.push(div().h(8.0).shrink_0().build(arena));
        kids.extend(self.render_sheet_footer(arena));
        let list = div()
            .col()
            .w_full()
            .shrink_0()
            .px(t.space.lg)
            .pt(12.0)
            .pb(40.0)
            .opacity(grown)
            .translate(0.0, (grown - 1.0) * 14.0)
            .children(kids)
            .build(arena);

        // As with the menus of wide viewports, glass is one sheet behind the header.
        let (head, z) = if self.nav.glass {
            (HEADER_H, 49)
        } else {
            (0.0, 60)
        };
        let top = self.overlay_h() - head;
        let room = (arena.viewport_height - self.overlay_h()).max(0.0);
        let body = div()
            .col()
            .w_full()
            .h(room)
            .shrink_0()
            .scroll_y(SCROLL)
            .child(list)
            .build(arena);
        let sheet = div()
            .col()
            .absolute()
            .inset(Some(top), Some(0.0), None, Some(0.0))
            .h(head + room * grown)
            .pt(head)
            .clip()
            .z_index(z)
            .blocks_pointer()
            .child(body);
        let sheet = if self.nav.glass {
            // Large words need a calm ground, so the page only shimmers through.
            let glass = LiquidGlass::THICK
                .dark(t.is_dark())
                .tinted(c.canvas.with_alpha(0.72));
            sheet.liquid_glass(Tune::read(arena).tuned(glass, false))
        } else {
            sheet.bg(c.surface)
        };
        Some(sheet.build(arena))
    }

    fn render_sheet_section(&self, arena: &mut UiArena, i: usize) -> NodeId {
        let (t, c) = (&self.theme, &self.theme.colors);
        let menu = menu(i);
        let (label, button) = (menu.label, menu.button);
        let open = self.nav.menu_section == Some(i);
        let lit = open || menu_of(self.route) == Some(i);
        let to = if open { 1.0 } else { 0.0 };
        let turn = arena.animate_tween(TURN + i as u64, to, GROW_SECS, EASE);

        let color = if lit { c.text } else { c.text_secondary };
        let title = text_semibold(arena, label, color, 27.0);
        let chevron = Icon::new(IconKind::ChevronDown)
            .size(16.0)
            .color(c.text_muted)
            .build(arena, t);
        let chevron = div().rotate(180.0 * turn).child(chevron).build(arena);
        let head = div()
            .row()
            .w_full()
            .h(52.0)
            .shrink_0()
            .items_center()
            .justify_between()
            .cursor(CursorStyle::Pointer)
            .on_click(Msg::NavSection(i))
            .accessible(Accessible::new(AccessRole::Button, label).expanded(open))
            .children([text_no_wrap(arena, title), chevron])
            .build(arena);

        let size = arena.watched_size(SECTION + i as u64);
        let full = size.map_or(0.0, |(_, h)| h);
        let to = if open { full } else { 0.0 };
        let height = arena.animate_tween_from(UNFOLD + i as u64, 0.0, to, GROW_SECS, EASE);
        let mut kids = vec![head];
        if open || height > 0.5 {
            let columns = if arena.viewport_width < TWO_COLUMNS_W {
                1
            } else {
                2
            };
            let mut rows = self.render_mega_rows(arena, menu, columns);
            rows.push(
                Button::new(button)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .trailing_icon(IconKind::ArrowRight)
                    .on_click(Msg::MegaOpen(i))
                    .build(arena, t),
            );
            let rows = div()
                .col()
                .absolute()
                .inset(Some(0.0), Some(0.0), None, Some(0.0))
                .items_start()
                .gap(6.0)
                .pt(4.0)
                .pb(16.0)
                .track_bounds(SECTION + i as u64)
                .opacity(turn)
                .children(rows)
                .build(arena);
            let fold = div().w_full().h(height).shrink_0().clip().child(rows);
            kids.push(fold.build(arena));
        }
        div().col().w_full().shrink_0().children(kids).build(arena)
    }

    /// What the header has no room for: theme, glass and the two buttons.
    fn render_sheet_footer(&self, arena: &mut UiArena) -> [NodeId; 3] {
        let (t, c) = (&self.theme, &self.theme.colors);
        let dark = self.theme_studio.mode.is_dark();
        let modes = [("Light", false), ("Dark", true)].map(|(label, is)| {
            let on = dark == is;
            let color = if on { c.text } else { c.text_muted };
            let words = text_medium(arena, label, color, 12.5);
            let mode = div()
                .row()
                .px(14.0)
                .py(6.0)
                .rounded(t.radius.full)
                .accessible(Accessible::new(AccessRole::Button, label).selected(on))
                .child(text_no_wrap(arena, words));
            let mode = if on {
                mode.bg(c.elevated)
            } else {
                mode.hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Msg::CycleTheme)
            };
            mode.build(arena)
        });
        let modes = div()
            .row()
            .p(2.0)
            .rounded(t.radius.full)
            .border(1.0, c.border)
            .children(modes)
            .build(arena);
        let colors = self.render_theme_studio_nav_btn(arena);
        let glass = Switch::new("", self.nav.glass)
            .on_click(Msg::ToggleGlass)
            .build(arena, t);
        let [theme, glass] = [
            ("Theme", vec![colors, modes]),
            ("Liquid glass", vec![glass]),
        ]
        .map(|(label, controls)| {
            let label = text_medium(arena, label, c.text_secondary, 15.0);
            let controls = div().row().items_center().gap(8.0).children(controls);
            let controls = controls.build(arena);
            div()
                .row()
                .w_full()
                .h(52.0)
                .shrink_0()
                .items_center()
                .justify_between()
                .children([label, controls])
                .build(arena)
        });
        let start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .on_click(Msg::Nav(Nav::Docs))
            .build(arena, t);
        let github = Button::new("GitHub")
            .variant(ButtonVariant::Outline)
            .leading_icon(IconKind::GitHub)
            .on_click(Msg::OpenGithub)
            .build(arena, t);
        let version = self.version_pill(arena);
        let buttons = div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .pt(12.0)
            .children([start, github, version])
            .build(arena);
        [theme, glass, buttons]
    }
}
