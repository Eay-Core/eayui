//! `Navbar` one-off subgroups (`indices 237..=244`): Search, Accounts and scopes,
//! Page headers, Meters and progress, Players and clocks, App toolbars,
//! Shops and services, Calls to action.

use super::{bar, brand, flag, icon_btn, key, page_stub, pick, set, toggle};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, auto_step_action, text_no_wrap,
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
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [..kids],
        )
    )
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
    ui!(arena, t =>
        Column(
            children: [
                trigger,
                if open {
                    Column(
                        absolute,
                        inset: (Some(38.0), None, None, Some(0.0)),
                        w: w,
                        p: 4.0,
                        gap: 1.0,
                        rounded: t.radius.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        shadow_lg,
                        z_index: 60,
                        children: [..items],
                    )
                }
            ],
        )
    )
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
    ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            px: 8.0,
            py: 6.0,
            rounded: t.radius.sm,
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            on_click: action,
            children: [
                if let Some(i) = icon {
                    Icon(i, size: 13.0, color: c.text_muted)
                }
                Row(
                    grow: 1.0,
                    child: Text(label, color: c.text, size: 12.5, no_wrap),
                ),
                if selected {
                    Icon(IconKind::Check, size: 13.0, color: c.accent)
                }
            ],
        )
    )
}

/// Horizontal meter: `ratio` filled in `col` over a `w`-wide track.
pub(super) fn meter(
    arena: &mut UiArena,
    t: &EayTheme,
    w: f32,
    ratio: f32,
    col: eayui_core::Rgba,
) -> NodeId {
    ui!(arena, t =>
        Row(
            w: w,
            h: 6.0,
            rounded: 3.0,
            bg: t.colors.elevated,
            child: Container(h_full, w: w * ratio.clamp(0.0, 1.0), rounded: 3.0, bg: col),
        )
    )
}

fn search_first(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const SCOPES: [&str; 4] = ["All", "Docs", "Code", "People"];
    const RECENT: [&str; 3] = ["rate limit headers", "deploy hooks", "billing webhooks"];
    let c = &t.colors;
    let scope = pick(arena, index, 0, SCOPES.len(), 0);
    let open = flag(arena, index, 1, true);
    let field = ui!(arena, t =>
        Row(
            items_center,
            gap: 8.0,
            w_full,
            px: 10.0,
            py: 7.0,
            rounded: t.radius.md,
            bg: c.canvas,
            border: (1.0, if open { c.accent } else { c.border }),
            cursor: CursorStyle::Pointer,
            on_click: toggle(index, 1),
            children: [
                Icon(IconKind::Search, size: 14.0, color: c.text_muted),
                Row(
                    px: 7.0,
                    py: 2.0,
                    rounded: t.radius.sm,
                    bg: c.accent_subtle,
                    child: Text(
                        SCOPES[scope],
                        color: c.accent,
                        size: 11.5,
                        weight: Medium,
                        no_wrap,
                    ),
                ),
                Row(
                    grow: 1.0,
                    child: Text("Search everything…", color: c.text_muted, size: 13.0, no_wrap),
                ),
                if !compact {
                    Text("⌘K", color: c.text_muted, size: 10.5, family: Mono)
                }
            ],
        )
    );
    let mut items = vec![ui!(arena, t =>
        Row(
            wrap,
            gap: 6.0,
            p: 6.0,
            children: [
                // Dropdown: scope chips + recent queries (picking one closes the panel).
                for (i, s) in SCOPES.iter().enumerate() {
                    let on = i == scope;
                    Row(
                        px: 10.0,
                        py: 4.0,
                        rounded: t.radius.full,
                        bg: if on { c.accent } else { c.elevated },
                        cursor: CursorStyle::Pointer,
                        on_click: set(index, 0, i),
                        child: Text(
                            *s,
                            color: if on { c.on_accent } else { c.text_secondary },
                            size: 12.0,
                            weight: Medium,
                            no_wrap,
                        ),
                    )
                }
            ],
        )
    )];
    items.push(ui!(arena, t => Text("Recent", color: c.text_muted, size: 11.0)));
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
    let search = ui!(arena, t =>
        Column(
            grow: 1.0,
            max_w: 520.0,
            child: dropdown(arena, t, field, open, items, if compact { 240.0 } else { 420.0 }),
        )
    );

    let b = brand(arena, t, "Scout", IconKind::Compass);
    let avatar = ui!(arena, t =>
        Container(w: 28.0, h: 28.0, shrink_0, rounded: 99.0, bg_linear: (135.0, c.info, c.accent))
    );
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
        let trig = ui!(arena, t =>
            Row(
                items_center,
                gap: 6.0,
                px: 8.0,
                py: 6.0,
                rounded: t.radius.sm,
                hover_bg: c.hover,
                bg: if open == k { c.hover } else { c.surface.with_alpha(0.0) },
                cursor: CursorStyle::Pointer,
                on_click: set(index, 0, pack(if open == k { 0 } else { k }, org, proj, env)),
                children: [
                    label,
                    Icon(IconKind::ChevronDown, size: 12.0, color: c.text_muted),
                ],
            )
        );
        let items: Vec<NodeId> = opts
            .iter()
            .enumerate()
            .map(|(i, o)| menu_row(arena, t, o, None, i == cur, set(index, 0, with(k, i))))
            .collect();
        dropdown(arena, t, trig, open == k, items, 180.0)
    };
    let org_l = ui!(arena, t =>
        Row(
            items_center,
            gap: 7.0,
            children: [
                Container(w: 18.0, h: 18.0, rounded: 5.0, bg_linear: (135.0, c.accent, c.info)),
                Text(ORGS[org], color: c.text, size: 13.0, weight: Medium, no_wrap),
            ],
        )
    );
    let proj_l = ui!(arena, t =>
        Text(PROJECTS[proj], color: c.text, size: 13.0, weight: Medium, no_wrap)
    );
    let env_l = ui!(arena, t => Badge(ENVS[env].0, tone: ENVS[env].1));
    let env_names: Vec<&str> = ENVS.iter().map(|e| e.0).collect();
    let crumbs = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                switcher(arena, 1, org_l, &ORGS, org),
                Text("/", color: c.border_strong, size: 16.0),
                switcher(arena, 2, proj_l, &PROJECTS, proj),
                Text("/", color: c.border_strong, size: 16.0),
                switcher(arena, 3, env_l, &env_names, env),
            ],
        )
    );
    let right = ui!(arena, t =>
        Row(
            items_center,
            gap: 6.0,
            children: [
                if !compact {
                    Button("Feedback", size: ControlSize::Sm, variant: ButtonVariant::Ghost)
                }
                Button("Deploy", size: ControlSize::Sm, variant: ButtonVariant::Primary),
            ],
        )
    );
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
    // Clicking the badge cycles the status so the tone change is visible.
    let badge = ui!(arena, t => Badge(STATUS[status].0, tone: STATUS[status].1));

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
    let header = ui!(arena, t =>
        Row(
            w_full,
            px: 20.0,
            py: 16.0,
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
            child: Row(
                wrap,
                w_full,
                items_end,
                justify_between,
                gap: 12.0,
                children: [
                    Column(
                        gap: 6.0,
                        children: [
                            Row(
                                items_center,
                                gap: 6.0,
                                children: [
                                    for (i, cr) in ["Projects", "Atlas", "Releases"].iter().enumerate() {
                                        if i > 0 {
                                            Icon(
                                                IconKind::ChevronRight,
                                                size: 12.0,
                                                color: c.text_muted,
                                            )
                                        }
                                        let col = if i == 2 {
                                            c.text_secondary
                                        } else {
                                            c.text_muted
                                        };
                                        Text(*cr, color: col, size: 12.0, no_wrap),
                                    }
                                ],
                            ),
                            Row(
                                items_center,
                                gap: 10.0,
                                children: [
                                    Text(
                                        "v2.4 release notes",
                                        color: c.text,
                                        size: 20.0,
                                        weight: SemiBold,
                                    ),
                                    Row(
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(index, 0, (status + 1) % STATUS.len()),
                                        child: badge,
                                    ),
                                ],
                            ),
                            Text("Edited 4 minutes ago by Nia", color: c.text_muted, size: 12.0),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            if !compact {
                                Button(
                                    "Preview",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Outline,
                                )
                            }
                            Button(
                                "Publish",
                                size: ControlSize::Sm,
                                variant: ButtonVariant::Primary,
                            ),
                            dropdown(arena, t, overflow, more, items, 160.0),
                        ],
                    ),
                ],
            ),
        )
    );
    vec![header, page_stub(arena, t, 150.0)]
}

fn usage_meter(arena: &mut UiArena, t: &EayTheme, index: usize, compact: bool) -> Vec<NodeId> {
    const STEPS: [&str; 4] = ["Connect", "Import", "Review", "Launch"];
    let c = &t.colors;
    let step = pick(arena, index, 0, STEPS.len(), 1);
    let sk = key(index, 0);

    let ratio = 0.72;
    let row = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Row(
                    items_center,
                    gap: 16.0,
                    children: [
                        brand(arena, t, "Tally", IconKind::Gauge),
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                for (i, s) in STEPS.iter().enumerate() {
                                    if i > 0 {
                                        let done = i <= step;
                                        Container(
                                            w: 18.0,
                                            h: 2.0,
                                            rounded: 1.0,
                                            bg: if done { c.accent } else { c.border },
                                        )
                                    }
                                    let (bg, fg) = if i < step {
                                        (c.accent, c.on_accent)
                                    } else if i == step {
                                        (c.accent_subtle, c.accent)
                                    } else {
                                        (c.elevated, c.text_muted)
                                    };
                                    Row(
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            Row(
                                                items_center,
                                                justify_center,
                                                w: 20.0,
                                                h: 20.0,
                                                rounded: 99.0,
                                                bg: bg,
                                                border: (if i == step { 1.0 } else { 0.0 }, c.accent),
                                                child: if i < step {
                                                    Icon(IconKind::Check, size: 11.0, color: fg)
                                                } else {
                                                    Text(
                                                        (i + 1).to_string(),
                                                        color: fg,
                                                        size: 10.5,
                                                        family: Mono,
                                                    )
                                                },
                                            ),
                                            if !compact {
                                                let l = if i == step {
                                                    ui!(arena, t =>
                                                        Text(
                                                            *s,
                                                            color: c.text,
                                                            size: 12.5,
                                                            weight: Medium,
                                                        )
                                                    )
                                                } else {
                                                    ui!(arena, t =>
                                                        Text(*s, color: c.text_muted, size: 12.5)
                                                    )
                                                };
                                                text_no_wrap(arena, l)
                                            }
                                        ],
                                    ),
                                }
                            ],
                        ),
                    ],
                ),
                Row(
                    items_center,
                    gap: 14.0,
                    children: [
                        Column(
                            gap: 4.0,
                            children: [
                                // 7.2k of 10k
                                Text(
                                    "7.2k / 10k req",
                                    color: c.text_secondary,
                                    size: 11.0,
                                    family: Mono,
                                ),
                                meter(
                                    arena,
                                    t,
                                    if compact { 70.0 } else { 120.0 },
                                    ratio,
                                    c.warning,
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Button(
                                    "Back",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Ghost,
                                    on_click: eayui_core::Action::from_id(auto_step_action(sk, -1)),
                                ),
                                Button(
                                    if step + 1 == STEPS.len() { "Finish" } else { "Next" },
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Primary,
                                    on_click: eayui_core::Action::from_id(auto_step_action(sk, 1)),
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    );
    let top = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            px: 16.0,
            py: 10.0,
            bg: c.surface,
            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
            child: row,
        )
    );
    vec![top, page_stub(arena, t, 140.0)]
}
