//! `Cells and splits` part 2: Priority Plus and Split Layout (child of `cells.rs`).

use super::*;

pub(super) fn priority_plus(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    w: f32,
) -> Vec<NodeId> {
    const ALL: [&str; 8] = [
        "Home",
        "Projects",
        "Issues",
        "Docs",
        "Changelog",
        "Analytics",
        "Team",
        "Billing",
    ];
    let c = &t.colors;
    // Real link widths come from an invisible measuring row laid out last frame;
    // the estimate only covers the very first frame.
    let measured = |arena: &UiArena, i: usize, l: &str| {
        arena
            .tracked_bounds(key(index, 10 + i as u64))
            .map_or(l.len() as f32 * 7.0 + 22.0, |b| b.width + 2.0)
    };
    let mut budget = w - 32.0 - 120.0 - 110.0 - 80.0;
    let fits = ALL
        .iter()
        .enumerate()
        .take_while(|(i, l)| {
            budget -= measured(arena, *i, l);
            budget >= 0.0
        })
        .count()
        .max(1);
    // One int holds `active * 2 + open`, so picking from the menu also closes it
    // (a click only fires the innermost action).
    let code = pick(arena, index, 2, ALL.len() * 2, 0);
    let active = code / 2;
    let open = code % 2 == 1 && fits < ALL.len();
    // Parked far off-stage (the stage clips it), so it never takes clicks or hover.
    let probes: Vec<NodeId> = ALL
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let lbl = text_medium(arena, *l, c.text, 13.0);
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .shrink_0()
                .px(10.0)
                .py(6.0)
                .track_bounds(key(index, 10 + i as u64))
                .child(lbl)
                .build(arena)
        })
        .collect();
    let measure_row = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(-5000.0))
        .row()
        .children(probes)
        .build(arena);

    let mut items: Vec<NodeId> = ALL[..fits]
        .iter()
        .enumerate()
        .map(|(i, l)| link(arena, t, l, i == active, set(index, 2, i * 2)))
        .collect();
    let hidden = ALL.len() - fits;
    if hidden > 0 {
        let more_on = active >= fits;
        let l = text_medium(
            arena,
            format!("More ({hidden})"),
            if more_on { c.text } else { c.text_muted },
            13.0,
        );
        let l = text_no_wrap(arena, l);
        let chev = Icon::new(IconKind::ChevronDown)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, t);
        let mut more_kids = vec![l, chev];
        if open {
            let rows: Vec<NodeId> = ALL[fits..]
                .iter()
                .enumerate()
                .map(|(j, label)| {
                    let i = fits + j;
                    let lbl = text(
                        arena,
                        *label,
                        if i == active {
                            c.text
                        } else {
                            c.text_secondary
                        },
                        13.0,
                    );
                    div()
                        .row()
                        .w_full()
                        .px(10.0)
                        .py(7.0)
                        .rounded(t.radius.sm)
                        .bg(if i == active {
                            c.hover
                        } else {
                            c.elevated.with_alpha(0.0)
                        })
                        .hover_bg(c.hover)
                        .cursor(CursorStyle::Pointer)
                        .on_click(set(index, 2, i * 2))
                        .child(lbl)
                        .build(arena)
                })
                .collect();
            more_kids.push(
                div()
                    .absolute()
                    .inset(Some(36.0), Some(0.0), None, None)
                    .col()
                    .w(170.0)
                    .p(4.0)
                    .rounded(t.radius.md)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .shadow_lg()
                    .z_index(40)
                    .children(rows)
                    .build(arena),
            );
        }
        items.push(
            div()
                .row()
                .items_center()
                .gap(4.0)
                .px(10.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .bg(if open {
                    c.hover
                } else {
                    c.surface.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 2, active * 2 + usize::from(!open)))
                .children(more_kids)
                .build(arena),
        );
    }
    let nav = group(arena, 2.0, items);
    let b = brand(arena, t, "Cobalt", IconKind::Layers);
    let go = btn(arena, t, "New project", ButtonVariant::Primary);
    let top = bar(arena, t, vec![b, nav, go]);
    let hint = text(
        arena,
        format!(
            "{fits} of {} links fit — switch Desktop / Tablet / Mobile to reflow",
            ALL.len()
        ),
        c.text_muted,
        12.0,
    );
    let hint = div().row().px(20.0).pt(14.0).child(hint).build(arena);
    vec![top, hint, page_stub(arena, t, 120.0), measure_row]
}

pub(super) fn split_layout(arena: &mut UiArena, t: &EayTheme, index: usize, w: f32) -> Vec<NodeId> {
    let c = &t.colors;
    let cell = |arena: &mut UiArena, kids: Vec<NodeId>, grow: bool| {
        let mut d = div()
            .row()
            .items_center()
            .gap(10.0)
            .px(12.0)
            .py(7.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .children(kids);
        if grow {
            d = d.grow(1.0).justify_between();
        }
        d.build(arena)
    };
    let n = if w < 640.0 { 2 } else { 4 };
    let b = brand(arena, t, "Ledger", IconKind::Briefcase);
    let links = links_from(arena, t, index, &ROUTES[..n], 0);
    let nav = group(arena, 2.0, links);
    let left = cell(arena, vec![b, nav], true);

    let search = icon_btn(arena, t, IconKind::Search, None);
    let bell = icon_btn(arena, t, IconKind::Bell, None);
    let ws_on = flag(arena, index, 1, false);
    let av = div()
        .w(22.0)
        .h(22.0)
        .rounded(6.0)
        .bg_linear(135.0, c.success, c.info)
        .build(arena);
    let ws_l = text_medium(
        arena,
        if ws_on { "Personal" } else { "Acme Inc." },
        c.text,
        12.5,
    );
    let ws_l = text_no_wrap(arena, ws_l);
    let chev = Icon::new(IconKind::ChevronDown)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, t);
    let ws = div()
        .row()
        .items_center()
        .gap(6.0)
        .px(6.0)
        .py(3.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children([av, ws_l, chev])
        .build(arena);
    let right = cell(arena, vec![search, bell, ws], false);
    let top = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .p(8.0)
        .children([left, right])
        .build(arena);
    vec![top, page_stub(arena, t, 140.0)]
}
