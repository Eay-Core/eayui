//! `Navbar -> Link highlights` (`indices 200..=208`).

use super::{ROUTES, bar, brand, flag, icon_btn, key, link, page_stub, pick, set, toggle};
use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, ControlSize, IconKind, NavIndicator, NavLink, NavLinks, ui,
};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, auto_drag_action, text_no_wrap,
};

/// [`NavLinks`] row whose link `i` sets slot 0 of block `index` to `i`.
pub(super) fn nav_links(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    links: impl IntoIterator<Item = NavLink<'static>>,
    active: usize,
    indicator: NavIndicator,
) -> NodeId {
    let links = links
        .into_iter()
        .enumerate()
        .map(|(i, l)| l.on_click(set(index, 0, i)));
    ui!(arena, t => NavLinks(key(index, 9), links, active: Some(active), indicator: indicator))
}

/// Plain-label links for [`nav_links`].
pub(super) fn labels(ls: &[&'static str]) -> impl Iterator<Item = NavLink<'static>> {
    ls.iter().map(|l| NavLink::new(*l))
}

/// Renders Link-highlight navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let c = &t.colors;
    let compact = w < 640.0;
    let links = if compact { &ROUTES[..3] } else { &ROUTES[..4] };
    let active = pick(arena, index, 0, 6, 0);

    let kids = match index {
        // Animated Underline / Hover Highlight share the glide row.
        200 | 202 => {
            let ind = if index == 200 {
                NavIndicator::Underline
            } else {
                NavIndicator::Highlight
            };
            let nav = nav_links(arena, t, index, labels(links), active, ind);
            let b = brand(arena, t, "Lumen", IconKind::Zap);
            let right = ui!(arena, t =>
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Button("Sign in", size: ControlSize::Sm, variant: ButtonVariant::Ghost),
                        Button(
                            "Start free",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                    ],
                )
            );
            let top = bar(arena, t, vec![b, nav, right]);
            vec![top, page_stub(arena, t, 140.0)]
        }
        201 => {
            let nav_items: Vec<NodeId> = links
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    if i != active {
                        return link(arena, t, l, false, set(index, 0, i));
                    }
                    ui!(arena, t =>
                        Row(
                            p: 1.5,
                            rounded: t.radius.full,
                            bg_linear: (90.0, c.accent, c.info),
                            child: Row(
                                px: 12.0,
                                py: 5.0,
                                rounded: t.radius.full,
                                bg: c.surface,
                                child: Text(*l, color: c.text, size: 13.0, weight: Medium, no_wrap),
                            ),
                        )
                    )
                })
                .collect();
            let top = ui!(arena, t =>
                Column(
                    w_full,
                    bg: c.surface,
                    children: [
                        Row(
                            w_full,
                            px: 16.0,
                            py: 10.0,
                            child: Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                children: [
                                    brand(arena, t, "Prism", IconKind::Layers),
                                    Row(items_center, gap: 2.0, children: [..nav_items]),
                                    Button(
                                        "Launch app",
                                        size: ControlSize::Sm,
                                        variant: ButtonVariant::Primary,
                                    ),
                                ],
                            ),
                        ),
                        Container(
                            w_full,
                            h: 1.5,
                            bg_linear: (90.0, c.accent.with_alpha(0.0), c.accent),
                        ),
                    ],
                )
            );
            vec![top, page_stub(arena, t, 140.0)]
        }
        203 => landing(arena, t, index, links, active),
        204 => {
            let top = ui!(arena, t =>
                Row(
                    w_full,
                    px: 24.0,
                    py: 18.0,
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text("fieldnote.", color: c.text, size: 15.0, weight: SemiBold),
                            Row(
                                items_center,
                                gap: 18.0,
                                children: [
                                    for (i, l) in links.iter().enumerate() {
                                        let lbl = if i == active {
                                            ui!(arena, t =>
                                                Text(
                                                    *l,
                                                    color: c.text,
                                                    size: 13.0,
                                                    weight: SemiBold,
                                                )
                                            )
                                        } else {
                                            ui!(arena, t =>
                                                Text(*l, color: c.text_muted, size: 13.0)
                                            )
                                        };
                                        Row(
                                            px: 4.0,
                                            py: 4.0,
                                            cursor: CursorStyle::Pointer,
                                            on_click: set(index, 0, i),
                                            child: text_no_wrap(arena, lbl),
                                        )
                                    }
                                ],
                            ),
                            Text("Contact →", color: c.text, size: 13.0, weight: Medium, no_wrap),
                        ],
                    ),
                )
            );
            vec![top, page_stub(arena, t, 140.0)]
        }
        205 => {
            let tray = nav_links(arena, t, index, labels(links), active, NavIndicator::Pill);
            let b = brand(arena, t, "Tidal", IconKind::Globe);
            let right = ui!(arena, t =>
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        icon_btn(arena, t, IconKind::Search, None),
                        Container(
                            w: 28.0,
                            h: 28.0,
                            rounded: 99.0,
                            bg_linear: (135.0, c.accent, c.info),
                        ),
                    ],
                )
            );
            let top = bar(arena, t, vec![b, tray, right]);
            vec![top, page_stub(arena, t, 140.0)]
        }
        206 => scroll_spy(arena, t, index),
        207 => segmented(arena, t, index, compact),
        _ => tabs_underline(arena, t, index, compact),
    };
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.canvas,
            clip,
            children: [..kids],
        )
    )
}

fn landing(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    links: &[&str],
    active: usize,
) -> Vec<NodeId> {
    let c = &t.colors;
    let top = ui!(arena, t =>
        Row(
            w_full,
            px: 20.0,
            py: 12.0,
            child: Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    brand(arena, t, "Halcyon", IconKind::Sparkles),
                    Row(
                        items_center,
                        gap: 2.0,
                        children: [
                            for (i, l) in links.iter().enumerate() {
                                link(arena, t, l, i == active, set(index, 0, i))
                            }
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Button("Log in", size: ControlSize::Sm, variant: ButtonVariant::Ghost),
                            Button(
                                "Book a demo",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                            ),
                        ],
                    ),
                ],
            ),
        )
    );
    let hero = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 12.0,
            px: 20.0,
            pt: 34.0,
            pb: 40.0,
            children: [
                Row(
                    items_center,
                    gap: 6.0,
                    px: 10.0,
                    py: 4.0,
                    rounded: t.radius.full,
                    border: (1.0, c.border),
                    bg: c.surface,
                    children: [
                        // Hero below the bar, with the announcement chip the bar links to.
                        Container(w: 6.0, h: 6.0, rounded: 99.0, bg: c.success),
                        Text(
                            "New · Workflows 2.4 is live  →",
                            color: c.text_secondary,
                            size: 11.5,
                            weight: Medium,
                            no_wrap,
                        ),
                    ],
                ),
                Text("Ship calmer releases", color: c.text, size: 26.0, weight: SemiBold),
                Text(
                    "Plan, review and roll out in one place — no spreadsheets.",
                    color: c.text_muted,
                    size: 13.5,
                ),
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Button(
                            "Start free",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Primary,
                        ),
                        Button(
                            "Take the tour",
                            size: ControlSize::Sm,
                            variant: ButtonVariant::Outline,
                        ),
                    ],
                ),
            ],
        )
    );
    vec![top, hero]
}

fn scroll_spy(arena: &mut UiArena, t: &EayTheme, index: usize) -> Vec<NodeId> {
    const SECTIONS: [&str; 4] = ["Overview", "Features", "Pricing", "FAQ"];
    let c = &t.colors;
    let rk = key(index, 1);
    let ratio = arena.auto_ratio(rk, 0.18);
    let cur = ((ratio * SECTIONS.len() as f32) as usize).min(SECTIONS.len() - 1);
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, s) in SECTIONS.iter().enumerate() {
                    let on = i == cur;
                    let lbl = if on { ui!(arena, t =>
                        Text(*s, color: c.text, size: 13.0, weight: Medium)
                    ) } else { ui!(arena, t => Text(*s, color: c.text_muted, size: 13.0)) };
                    Row(
                        items_center,
                        gap: 6.0,
                        px: 8.0,
                        py: 6.0,
                        rounded: t.radius.sm,
                        bg: if on { c.accent_subtle } else { c.surface.with_alpha(0.0) },
                        children: [
                            Container(
                                w: 6.0,
                                h: 6.0,
                                rounded: 99.0,
                                bg: if on { c.accent } else { c.border_strong },
                            ),
                            text_no_wrap(arena, lbl),
                        ],
                    )
                }
            ],
        )
    );
    let b = brand(arena, t, "Atlas", IconKind::Compass);
    let pct = ui!(arena, t =>
        Text(
            format!("{:>3}%", (ratio * 100.0) as u32),
            color: c.text_muted,
            size: 11.0,
            family: Mono,
        )
    );
    let top = bar(arena, t, vec![b, nav, pct]);

    // The progress rail doubles as a scrubber standing in for page scroll.
    let fill = ui!(arena, t => Container(w_full, h: 2.0, bg: c.accent));
    let rail = ui!(arena, t =>
        Row(
            w_full,
            h: 10.0,
            items_start,
            cursor: CursorStyle::Pointer,
            on_drag: eayui_core::Action::from_id(auto_drag_action(rk)),
            children: [
                Row(w: 0.0, grow: ratio.max(0.001), child: fill),
                Container(grow: (1.0 - ratio).max(0.001)),
            ],
        )
    );
    let page = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            children: [
                Text(
                    "Drag the rail under the bar to scroll the page",
                    color: c.text_muted,
                    size: 12.0,
                ),
                Row(
                    w_full,
                    gap: 8.0,
                    children: [
                        for (i, s) in SECTIONS.iter().enumerate() {
                            let on = i == cur;
                            Column(
                                grow: 1.0,
                                basis_0,
                                gap: 8.0,
                                p: 12.0,
                                rounded: t.radius.md,
                                border: (1.0, if on { c.accent } else { c.border }),
                                children: [
                                    Text(
                                        *s,
                                        color: if on { c.text } else { c.text_muted },
                                        size: 13.0,
                                        weight: SemiBold,
                                    ),
                                    Container(
                                        w_full,
                                        h: 6.0,
                                        rounded: 3.0,
                                        bg: if on { c.accent_subtle } else { c.elevated },
                                    ),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    );
    vec![top, rail, page]
}

fn segmented(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SEGS: [(&str, IconKind, u32); 4] = [
        ("Inbox", IconKind::Inbox, 12),
        ("Mentions", IconKind::AtSign, 3),
        ("Assigned", IconKind::User, 5),
        ("Archive", IconKind::Folder, 0),
    ];
    let active = pick(arena, index, 0, SEGS.len(), 0);
    let segs = SEGS
        .iter()
        .map(|(l, icon, n)| NavLink::new(*l).icon(*icon).count(*n));
    let seg = ui!(arena, t =>
        NavLinks(
            key(index, 9),
            segs.enumerate().map(|(i, l)| l.on_click(set(index, 0, i))),
            active: Some(active),
            indicator: NavIndicator::Pill,
            icons_only: compact,
        )
    );
    let b = brand(arena, t, "Relay", IconKind::Mail);
    let compose = ui!(arena, t =>
        Button("Compose", size: ControlSize::Sm, variant: ButtonVariant::Primary)
    );
    let top = bar(arena, t, vec![b, seg, compose]);
    vec![top, page_stub(arena, t, 140.0)]
}

fn tabs_underline(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const TABS: [&str; 5] = ["Overview", "Deployments", "Logs", "Analytics", "Settings"];
    let c = &t.colors;
    let tabs = if compact { &TABS[..3] } else { &TABS[..] };
    let active = pick(arena, index, 0, tabs.len(), 0);
    let bell_on = flag(arena, index, 2, true);
    let bell = icon_btn(arena, t, IconKind::Bell, Some(toggle(index, 2)));
    let header = ui!(arena, t =>
        Column(
            w_full,
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
            children: [
                Row(
                    w_full,
                    px: 16.0,
                    pt: 12.0,
                    pb: 6.0,
                    child: Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Row(
                                items_center,
                                gap: 10.0,
                                children: [
                                    brand(arena, t, "Kiln", IconKind::Flame),
                                    Text("/", color: c.border_strong, size: 16.0),
                                    Text(
                                        "marketing-site",
                                        color: c.text,
                                        size: 13.0,
                                        weight: Medium,
                                        no_wrap,
                                    ),
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 6.0,
                                children: [
                                    if bell_on {
                                        Row(
                                            children: [
                                                bell,
                                                Container(
                                                    absolute,
                                                    inset: (Some(6.0), Some(6.0), None, None),
                                                    w: 6.0,
                                                    h: 6.0,
                                                    rounded: 99.0,
                                                    bg: c.danger,
                                                ),
                                            ],
                                        )
                                    } else {
                                        bell
                                    }
                                    Container(
                                        w: 26.0,
                                        h: 26.0,
                                        rounded: 99.0,
                                        bg_linear: (135.0, c.warning, c.danger),
                                    ),
                                ],
                            ),
                        ],
                    ),
                ),
                Row(
                    w_full,
                    px: 4.0,
                    child: nav_links(arena, t, index, labels(tabs), active, NavIndicator::Tab),
                ),
            ],
        )
    );
    vec![header, page_stub(arena, t, 140.0)]
}
