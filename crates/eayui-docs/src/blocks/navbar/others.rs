//! `Navbar` one-off subgroups (`indices 237..=244`): Search, Accounts and scopes,
//! Page headers, Meters and progress, Players and clocks, App toolbars,
//! Shops and services, Calls to action.

use super::{
    bar, brand, btn, flag, group, icon_btn, key, page_stub, pick, set, spread, stage, toggle,
};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, auto_step_action, div, text, text_medium,
    text_mono, text_no_wrap, text_semibold,
};

#[path = "others_media.rs"]
mod media;

/// Renders one-off navbar `index` (`237..=244`) at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let compact = w < 640.0;
    let kids = match index {
        237 => search_first(arena, t, index, compact),
        238 => account_scope(arena, t, index, compact),
        239 => page_header(arena, t, index, compact),
        240 => usage_meter(arena, t, index, compact),
        241 => media::player(arena, t, index, compact),
        242 => media::app_toolbar(arena, t, index, compact),
        243 => media::storefront(arena, t, index, compact),
        _ => media::cta(arena, t, index, compact),
    };
    stage(arena, t, kids)
}

/// `trigger` with an absolute menu of `items` hanging below it when `open`.
pub(super) fn dropdown(
    arena: &mut UiArena,
    t: &EayTheme,
    trigger: NodeId,
    open: bool,
    items: Vec<NodeId>,
    w: f32,
) -> NodeId {
    let c = &t.colors;
    let mut kids = vec![trigger];
    if open {
        kids.push(
            div()
                .absolute()
                .inset(Some(38.0), None, None, Some(0.0))
                .col()
                .w(w)
                .p(4.0)
                .gap(1.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .shadow_lg()
                .z_index(60)
                .children(items)
                .build(arena),
        );
    }
    div().col().children(kids).build(arena)
}

/// Menu row: optional icon, label, and a check when `selected`.
pub(super) fn menu_row(
    arena: &mut UiArena,
    t: &EayTheme,
    label: &str,
    icon: Option<IconKind>,
    selected: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let mut kids = Vec::with_capacity(3);
    if let Some(i) = icon {
        kids.push(Icon::new(i).size(13.0).color(c.text_muted).build(arena, t));
    }
    let l = text(arena, label, c.text, 12.5);
    kids.push(
        div()
            .row()
            .grow(1.0)
            .child(text_no_wrap(arena, l))
            .build(arena),
    );
    if selected {
        kids.push(
            Icon::new(IconKind::Check)
                .size(13.0)
                .color(c.accent)
                .build(arena, t),
        );
    }
    div()
        .row()
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .children(kids)
        .build(arena)
}

/// Horizontal meter: `ratio` filled in `col` over a `w`-wide track.
pub(super) fn meter(
    arena: &mut UiArena,
    t: &EayTheme,
    w: f32,
    ratio: f32,
    col: eayui_core::Rgba,
) -> NodeId {
    let fill = div()
        .h_full()
        .w(w * ratio.clamp(0.0, 1.0))
        .rounded(3.0)
        .bg(col)
        .build(arena);
    div()
        .row()
        .w(w)
        .h(6.0)
        .rounded(3.0)
        .bg(t.colors.elevated)
        .child(fill)
        .build(arena)
}

fn search_first(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SCOPES: [&str; 4] = ["All", "Docs", "Code", "People"];
    const RECENT: [&str; 3] = ["rate limit headers", "deploy hooks", "billing webhooks"];
    let c = &t.colors;
    let scope = pick(arena, index, 0, SCOPES.len(), 0);
    let open = flag(arena, index, 1, true);

    let mut field_kids = vec![
        Icon::new(IconKind::Search)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, t),
    ];
    let chip_t = text_medium(arena, SCOPES[scope], c.accent, 11.5);
    field_kids.push(
        div()
            .row()
            .px(7.0)
            .py(2.0)
            .rounded(t.radius.sm)
            .bg(c.accent_subtle)
            .child(text_no_wrap(arena, chip_t))
            .build(arena),
    );
    let ph = text(arena, "Search everything…", c.text_muted, 13.0);
    field_kids.push(
        div()
            .row()
            .grow(1.0)
            .child(text_no_wrap(arena, ph))
            .build(arena),
    );
    if !compact {
        field_kids.push(text_mono(arena, "⌘K", c.text_muted, 10.5));
    }
    let field = div()
        .row()
        .items_center()
        .gap(8.0)
        .w_full()
        .px(10.0)
        .py(7.0)
        .rounded(t.radius.md)
        .bg(c.canvas)
        .border(1.0, if open { c.accent } else { c.border })
        .cursor(CursorStyle::Pointer)
        .on_click(toggle(index, 1))
        .children(field_kids)
        .build(arena);

    // Dropdown: scope chips + recent queries (picking one closes the panel).
    let chips: Vec<NodeId> = SCOPES
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let on = i == scope;
            let l = text_medium(
                arena,
                *s,
                if on { c.on_accent } else { c.text_secondary },
                12.0,
            );
            div()
                .row()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.full)
                .bg(if on { c.accent } else { c.elevated })
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(text_no_wrap(arena, l))
                .build(arena)
        })
        .collect();
    let mut items = vec![
        div()
            .row()
            .wrap()
            .gap(6.0)
            .p(6.0)
            .children(chips)
            .build(arena),
    ];
    items.push(text(arena, "Recent", c.text_muted, 11.0));
    for q in RECENT {
        items.push(menu_row(
            arena,
            t,
            q,
            Some(IconKind::Clock),
            false,
            toggle(index, 1),
        ));
    }
    let search = dropdown(
        arena,
        t,
        field,
        open,
        items,
        if compact { 240.0 } else { 420.0 },
    );
    let search = div()
        .col()
        .grow(1.0)
        .max_w(520.0)
        .child(search)
        .build(arena);

    let b = brand(arena, t, "Scout", IconKind::Compass);
    let avatar = div()
        .w(28.0)
        .h(28.0)
        .shrink_0()
        .rounded(99.0)
        .bg_linear(135.0, c.info, c.accent)
        .build(arena);
    let top = bar(arena, t, vec![b, search, avatar]);
    vec![top, page_stub(arena, t, 200.0)]
}

fn account_scope(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const ORGS: [&str; 3] = ["Acme Labs", "Fernway", "Personal"];
    const PROJECTS: [&str; 3] = ["web-app", "billing-api", "docs-site"];
    const ENVS: [(&str, BadgeTone); 3] = [
        ("Production", BadgeTone::Success),
        ("Staging", BadgeTone::Warning),
        ("Preview", BadgeTone::Info),
    ];
    let c = &t.colors;
    // One int packs `open + 4 * (org + 3 * (proj + 3 * env))`: a click fires only the
    // innermost action, so picking an item must also close its menu in one write.
    let code = pick(arena, index, 0, 4 * 27, 0);
    let (open, sel) = (code % 4, code / 4);
    let (org, proj, env) = (sel % 3, (sel / 3) % 3, sel / 9);
    let pack = |open: usize, o: usize, p: usize, e: usize| open + 4 * (o + 3 * (p + 3 * e));
    let with = |k: usize, i: usize| match k {
        1 => pack(0, i, proj, env),
        2 => pack(0, org, i, env),
        _ => pack(0, org, proj, i),
    };

    // Trigger `k` (1..=3) toggles its own menu; clicking an item sets its slot.
    let switcher = |arena: &mut UiArena, k: usize, label: NodeId, opts: &[&str], cur: usize| {
        let chev = Icon::new(IconKind::ChevronDown)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, t);
        let trig = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(8.0)
            .py(6.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .bg(if open == k {
                c.hover
            } else {
                c.surface.with_alpha(0.0)
            })
            .cursor(CursorStyle::Pointer)
            .on_click(set(
                index,
                0,
                pack(if open == k { 0 } else { k }, org, proj, env),
            ))
            .children([label, chev])
            .build(arena);
        let items: Vec<NodeId> = opts
            .iter()
            .enumerate()
            .map(|(i, o)| menu_row(arena, t, o, None, i == cur, set(index, 0, with(k, i))))
            .collect();
        dropdown(arena, t, trig, open == k, items, 180.0)
    };

    let tile = div()
        .w(18.0)
        .h(18.0)
        .rounded(5.0)
        .bg_linear(135.0, c.accent, c.info)
        .build(arena);
    let org_t = text_medium(arena, ORGS[org], c.text, 13.0);
    let org_t = text_no_wrap(arena, org_t);
    let org_l = group(arena, 7.0, vec![tile, org_t]);
    let org_sw = switcher(arena, 1, org_l, &ORGS, org);
    let proj_t = text_medium(arena, PROJECTS[proj], c.text, 13.0);
    let proj_l = text_no_wrap(arena, proj_t);
    let proj_sw = switcher(arena, 2, proj_l, &PROJECTS, proj);
    let env_l = Badge::new(ENVS[env].0).tone(ENVS[env].1).build(arena, t);
    let env_names: Vec<&str> = ENVS.iter().map(|e| e.0).collect();
    let env_sw = switcher(arena, 3, env_l, &env_names, env);

    let s1 = text(arena, "/", c.border_strong, 16.0);
    let s2 = text(arena, "/", c.border_strong, 16.0);
    let crumbs = group(arena, 2.0, vec![org_sw, s1, proj_sw, s2, env_sw]);
    let mut right = vec![];
    if !compact {
        right.push(btn(arena, t, "Feedback", ButtonVariant::Ghost));
    }
    right.push(btn(arena, t, "Deploy", ButtonVariant::Primary));
    let right = group(arena, 6.0, right);
    let top = bar(arena, t, vec![crumbs, right]);
    vec![top, page_stub(arena, t, 170.0)]
}

fn page_header(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const STATUS: [(&str, BadgeTone); 3] = [
        ("Draft", BadgeTone::Neutral),
        ("In review", BadgeTone::Warning),
        ("Published", BadgeTone::Success),
    ];
    let c = &t.colors;
    let status = pick(arena, index, 0, STATUS.len(), 1);
    let more = flag(arena, index, 1, false);

    let mut crumbs = Vec::new();
    for (i, cr) in ["Projects", "Atlas", "Releases"].iter().enumerate() {
        if i > 0 {
            crumbs.push(
                Icon::new(IconKind::ChevronRight)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t),
            );
        }
        let col = if i == 2 {
            c.text_secondary
        } else {
            c.text_muted
        };
        let l = text(arena, *cr, col, 12.0);
        crumbs.push(text_no_wrap(arena, l));
    }
    let crumbs = group(arena, 6.0, crumbs);

    let title = text_semibold(arena, "v2.4 release notes", c.text, 20.0);
    // Clicking the badge cycles the status so the tone change is visible.
    let badge = Badge::new(STATUS[status].0)
        .tone(STATUS[status].1)
        .build(arena, t);
    let badge = div()
        .row()
        .cursor(CursorStyle::Pointer)
        .on_click(set(index, 0, (status + 1) % STATUS.len()))
        .child(badge)
        .build(arena);
    let title_row = group(arena, 10.0, vec![title, badge]);
    let meta = text(arena, "Edited 4 minutes ago by Nia", c.text_muted, 12.0);
    let left = div()
        .col()
        .gap(6.0)
        .children([crumbs, title_row, meta])
        .build(arena);

    let overflow = icon_btn(arena, t, IconKind::MoreHorizontal, Some(toggle(index, 1)));
    let items = vec![
        menu_row(
            arena,
            t,
            "Duplicate",
            Some(IconKind::Layers),
            false,
            toggle(index, 1),
        ),
        menu_row(
            arena,
            t,
            "Share link",
            Some(IconKind::Share2),
            false,
            toggle(index, 1),
        ),
        menu_row(
            arena,
            t,
            "Archive",
            Some(IconKind::Folder),
            false,
            toggle(index, 1),
        ),
    ];
    let overflow = dropdown(arena, t, overflow, more, items, 160.0);
    let mut actions = vec![];
    if !compact {
        actions.push(btn(arena, t, "Preview", ButtonVariant::Outline));
    }
    actions.push(btn(arena, t, "Publish", ButtonVariant::Primary));
    actions.push(overflow);
    let actions = group(arena, 6.0, actions);
    let row = div()
        .row()
        .wrap()
        .w_full()
        .items_end()
        .justify_between()
        .gap(12.0)
        .children([left, actions])
        .build(arena);
    let header = div()
        .row()
        .w_full()
        .px(20.0)
        .py(16.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .child(row)
        .build(arena);
    vec![header, page_stub(arena, t, 150.0)]
}

fn usage_meter(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const STEPS: [&str; 4] = ["Connect", "Import", "Review", "Launch"];
    let c = &t.colors;
    let step = pick(arena, index, 0, STEPS.len(), 1);
    let sk = key(index, 0);

    let mut nodes = Vec::new();
    for (i, s) in STEPS.iter().enumerate() {
        if i > 0 {
            let done = i <= step;
            nodes.push(
                div()
                    .w(18.0)
                    .h(2.0)
                    .rounded(1.0)
                    .bg(if done { c.accent } else { c.border })
                    .build(arena),
            );
        }
        let (bg, fg) = if i < step {
            (c.accent, c.on_accent)
        } else if i == step {
            (c.accent_subtle, c.accent)
        } else {
            (c.elevated, c.text_muted)
        };
        let mark = if i < step {
            Icon::new(IconKind::Check)
                .size(11.0)
                .color(fg)
                .build(arena, t)
        } else {
            text_mono(arena, (i + 1).to_string(), fg, 10.5)
        };
        let dot = div()
            .row()
            .items_center()
            .justify_center()
            .w(20.0)
            .h(20.0)
            .rounded(99.0)
            .bg(bg)
            .border(if i == step { 1.0 } else { 0.0 }, c.accent)
            .child(mark)
            .build(arena);
        let mut kids = vec![dot];
        if !compact {
            let l = if i == step {
                text_medium(arena, *s, c.text, 12.5)
            } else {
                text(arena, *s, c.text_muted, 12.5)
            };
            kids.push(text_no_wrap(arena, l));
        }
        nodes.push(group(arena, 6.0, kids));
    }
    let stepper = group(arena, 6.0, nodes);
    let back = Button::new("Back")
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Ghost)
        .on_click(eayui_core::Action::from_id(auto_step_action(sk, -1)))
        .build(arena, t);
    let next = Button::new(if step + 1 == STEPS.len() {
        "Finish"
    } else {
        "Next"
    })
    .size(ControlSize::Sm)
    .variant(ButtonVariant::Primary)
    .on_click(eayui_core::Action::from_id(auto_step_action(sk, 1)))
    .build(arena, t);
    let nav = group(arena, 6.0, vec![back, next]);

    let ratio = 0.72; // 7.2k of 10k
    let lbl = text_mono(arena, "7.2k / 10k req", c.text_secondary, 11.0);
    let m = meter(
        arena,
        t,
        if compact { 70.0 } else { 120.0 },
        ratio,
        c.warning,
    );
    let usage = div().col().gap(4.0).children([lbl, m]).build(arena);

    let b = brand(arena, t, "Tally", IconKind::Gauge);
    let left = group(arena, 16.0, vec![b, stepper]);
    let right = group(arena, 14.0, vec![usage, nav]);
    let row = spread(arena, vec![left, right]);
    let top = div()
        .row()
        .wrap()
        .w_full()
        .px(16.0)
        .py(10.0)
        .bg(c.surface)
        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .child(row)
        .build(arena);
    vec![top, page_stub(arena, t, 140.0)]
}
