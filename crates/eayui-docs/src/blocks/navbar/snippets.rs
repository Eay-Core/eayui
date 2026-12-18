//! Copyable `ui!` macro and Builder snippets for the Navbar blocks (`200..=244`).

use crate::code_syntax::CodeSyntax;

/// Returns the snippet pair matching the subgroup of navbar block `index`.
pub(super) fn navbar_snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let pair = match index {
        200..=219 => (BAR_UI, BAR_BUILDER),
        220..=224 => (TWO_ROW_UI, TWO_ROW_BUILDER),
        225..=228 => (DRAWER_UI, DRAWER_BUILDER),
        229..=236 => (MEGA_UI, MEGA_BUILDER),
        237..=244 => (TOOLBAR_UI, TOOLBAR_BUILDER),
        _ => return None,
    };
    Some(match syntax {
        CodeSyntax::UiMacro => pair.0,
        CodeSyntax::Builder => pair.1,
    })
}

const BAR_UI: &str = r#"use eayui_components::{Button, ButtonVariant, ui};
use eayui_core::{auto_set_action, CursorStyle};

const ROUTE_KEY: u64 = 0x4E42_0001;
let active = arena.auto_int(ROUTE_KEY, 0, 0, 3) as usize;

let navbar = ui!(arena, theme =>
    Row(
        w_full, items_center, justify_between,
        px: 16.0, py: 10.0,
        bg: theme.colors.surface,
        children: [
            Text("Lumen", weight: SemiBold, size: 14.0),
            Row(gap: 2.0, children: [
                for (i, label) in ["Product", "Pricing", "Docs", "Company"].iter().enumerate() {
                    Container(
                        px: 10.0, py: 6.0,
                        rounded: theme.radius.sm,
                        hover_bg: theme.colors.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: auto_set_action(ROUTE_KEY, i as u16),
                        child: Text(*label, color: if i == active {
                            theme.colors.text
                        } else {
                            theme.colors.text_muted
                        }),
                    )
                }
            ]),
            Button("Get started", variant: ButtonVariant::Primary),
        ],
    )
);"#;

const BAR_BUILDER: &str = r#"use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{auto_set_action, div, text, text_semibold, CursorStyle};

const ROUTE_KEY: u64 = 0x4E42_0001;
let active = arena.auto_int(ROUTE_KEY, 0, 0, 3) as usize;
let c = &theme.colors;

let links: Vec<_> = ["Product", "Pricing", "Docs", "Company"]
    .iter()
    .enumerate()
    .map(|(i, label)| {
        let col = if i == active { c.text } else { c.text_muted };
        let lbl = text(arena, *label, col, 13.0);
        div()
            .px(10.0)
            .py(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(auto_set_action(ROUTE_KEY, i as u16))
            .child(lbl)
            .build(arena)
    })
    .collect();

let brand = text_semibold(arena, "Lumen", c.text, 14.0);
let nav = div().row().gap(2.0).children(links).build(arena);
let cta = Button::new("Get started")
    .size(ControlSize::Sm)
    .variant(ButtonVariant::Primary)
    .build(arena, theme);
let navbar = div()
    .row()
    .w_full()
    .items_center()
    .justify_between()
    .px(16.0)
    .py(10.0)
    .bg(c.surface)
    .children([brand, nav, cta])
    .build(arena);"#;

const TWO_ROW_UI: &str = r#"use eayui_components::ui;
use eayui_core::{auto_set_action, BorderSides};

let section = arena.auto_int(SECTION_KEY, 0, 0, 3) as usize;

let header = ui!(arena, theme =>
    Column(w_full, bg: theme.colors.surface, children: [
        // Row 1: brand + utilities
        Row(w_full, justify_between, px: 16.0, py: 10.0, children: [
            Text("Fieldnote", weight: SemiBold),
            Row(gap: 8.0, children: [Text("Help"), Text("Sign in")]),
        ]),
        // Row 2: section tabs
        Row(gap: 4.0, px: 12.0, children: [
            for (i, s) in SECTIONS.iter().enumerate() {
                Container(
                    px: 10.0, py: 8.0,
                    border_sides: BorderSides::only(0.0, 0.0, 2.0, 0.0,
                        if i == section { theme.colors.accent } else { theme.colors.surface }),
                    on_click: auto_set_action(SECTION_KEY, i as u16),
                    child: Text(*s),
                )
            }
        ]),
    ])
);"#;

const TWO_ROW_BUILDER: &str = r#"use eayui_core::{auto_set_action, div, text, BorderSides, CursorStyle};

let section = arena.auto_int(SECTION_KEY, 0, 0, 3) as usize;
let c = &theme.colors;

let tabs: Vec<_> = SECTIONS
    .iter()
    .enumerate()
    .map(|(i, s)| {
        let on = i == section;
        let lbl = text(arena, *s, if on { c.text } else { c.text_muted }, 13.0);
        div()
            .px(10.0)
            .py(8.0)
            .border_sides(BorderSides::only(0.0, 0.0, 2.0, 0.0,
                if on { c.accent } else { c.surface }))
            .cursor(CursorStyle::Pointer)
            .on_click(auto_set_action(SECTION_KEY, i as u16))
            .child(lbl)
            .build(arena)
    })
    .collect();

let top = div().row().w_full().justify_between().px(16.0).py(10.0)
    .children([brand, utilities]).build(arena);
let bottom = div().row().gap(4.0).px(12.0).children(tabs).build(arena);
let header = div().col().w_full().bg(c.surface).children([top, bottom]).build(arena);"#;

const DRAWER_UI: &str = r#"use eayui_components::{Icon, IconKind, ui};
use eayui_core::auto_toggle_action;

let open = arena.auto_bool(DRAWER_KEY, false);
let slide = arena.animate_spring(DRAWER_KEY, if open { 1.0 } else { 0.0 });

let phone = ui!(arena, theme =>
    Column(w: 360.0, h: 560.0, clip, children: [
        Row(w_full, justify_between, px: 14.0, py: 12.0, children: [
            Text("Kestrel", weight: SemiBold),
            Container(on_click: auto_toggle_action(DRAWER_KEY),
                child: Icon(IconKind::Menu)),
        ]),
        // Drawer slides in from the left over a scrim.
        if slide > 0.01 {
            Column(absolute, w: 280.0, h_full,
                translate: (-280.0 * (1.0 - slide), 0.0),
                bg: theme.colors.surface,
                children: [ /* grouped links */ ])
        }
    ])
);"#;

const DRAWER_BUILDER: &str = r#"use eayui_core::{auto_toggle_action, div};

let open = arena.auto_bool(DRAWER_KEY, false);
let slide = arena.animate_spring(DRAWER_KEY, if open { 1.0 } else { 0.0 });

let scrim = div()
    .absolute()
    .inset_all(0.0)
    .bg(theme.colors.canvas.with_alpha(0.6 * slide))
    .on_click(auto_toggle_action(DRAWER_KEY))
    .build(arena);
let drawer = div()
    .absolute()
    .inset(Some(0.0), None, Some(0.0), Some(0.0))
    .w(280.0)
    .translate(-280.0 * (1.0 - slide), 0.0)
    .bg(theme.colors.surface)
    .children(links)
    .build(arena);"#;

const MEGA_UI: &str = r#"use eayui_components::ui;
use eayui_core::{auto_set_action, auto_toggle_action};

// 0 = closed, 1.. = which top-level menu is open.
let open = arena.auto_int(MENU_KEY, 0, 0, 4) as usize;

let header = ui!(arena, theme =>
    Column(w_full, children: [
        Row(w_full, justify_between, px: 16.0, py: 10.0, children: [
            Text("Quarry", weight: SemiBold),
            Row(gap: 2.0, children: [
                for (i, m) in MENUS.iter().enumerate() {
                    Container(px: 10.0, py: 6.0,
                        on_click: auto_set_action(MENU_KEY, if open == i + 1 { 0 } else { i as u16 + 1 }),
                        child: Text(m.label))
                }
            ]),
        ]),
        if open > 0 {
            Row(w_full, p: 16.0, gap: 24.0, bg: theme.colors.surface,
                children: [ /* columns for MENUS[open - 1] */ ])
        }
    ])
);"#;

const MEGA_BUILDER: &str = r#"use eayui_core::{auto_set_action, div, text};

let open = arena.auto_int(MENU_KEY, 0, 0, 4) as usize;
let triggers: Vec<_> = MENUS
    .iter()
    .enumerate()
    .map(|(i, m)| {
        let next = if open == i + 1 { 0 } else { i as u16 + 1 };
        let lbl = text(arena, m.label, theme.colors.text, 13.0);
        div().px(10.0).py(6.0)
            .on_click(auto_set_action(MENU_KEY, next))
            .child(lbl)
            .build(arena)
    })
    .collect();

let mut rows = vec![bar_with(triggers)];
if open > 0 {
    rows.push(mega_panel(arena, theme, &MENUS[open - 1]));
}
let header = div().col().w_full().children(rows).build(arena);"#;

const TOOLBAR_UI: &str = r#"use eayui_components::{Button, ButtonVariant, Icon, IconKind, ui};

let header = ui!(arena, theme =>
    Row(w_full, items_center, justify_between, px: 16.0, py: 10.0,
        bg: theme.colors.surface,
        children: [
            Row(gap: 8.0, items_center, children: [
                Text("Acme"), Text("/"), Text("Production", weight: Medium),
            ]),
            Row(gap: 8.0, children: [
                Icon(IconKind::Search),
                Button("Share", variant: ButtonVariant::Primary),
            ]),
        ],
    )
);"#;

const TOOLBAR_BUILDER: &str = r#"use eayui_components::{Button, ButtonVariant, ControlSize};
use eayui_core::{div, text};

let c = &theme.colors;
let crumbs = div().row().items_center().gap(8.0).children([
    text(arena, "Acme", c.text_muted, 13.0),
    text(arena, "/", c.text_muted, 13.0),
    text(arena, "Production", c.text, 13.0),
]).build(arena);
let share = Button::new("Share")
    .size(ControlSize::Sm)
    .variant(ButtonVariant::Primary)
    .build(arena, theme);
let header = div()
    .row()
    .w_full()
    .items_center()
    .justify_between()
    .px(16.0)
    .py(10.0)
    .bg(c.surface)
    .children([crumbs, share])
    .build(arena);"#;
