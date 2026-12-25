//! Panel bodies for Master-Detail, Featured Preview, Card Grid and Product Suite.

use super::*;
use eayui_components::{Button, ControlSize, ui};

/// Master-detail item: icon, title, tagline, three highlights.
type Item = (IconKind, &'static str, &'static str, [&'static str; 3]);

const MASTER: [&[Item]; 2] = [
    &[
        (
            IconKind::Database,
            "Warehouse",
            "Columnar storage that scales",
            [
                "Separate compute and storage",
                "Time-travel queries for 30 days",
                "Pay per second of compute",
            ],
        ),
        (
            IconKind::Activity,
            "Pipelines",
            "Streaming and batch ETL",
            [
                "200+ managed connectors",
                "Exactly-once delivery",
                "Backfills without downtime",
            ],
        ),
        (
            IconKind::Code,
            "Notebooks",
            "Collaborative SQL + Python",
            [
                "Live cursors and comments",
                "Schedule any cell",
                "Version history per notebook",
            ],
        ),
        (
            IconKind::ChartBar,
            "Dashboards",
            "Live, shareable charts",
            [
                "Embeds with row-level access",
                "Alerts on any metric",
                "Refresh down to one minute",
            ],
        ),
    ],
    &[
        (
            IconKind::BookOpen,
            "Documentation",
            "Guides and API reference",
            [
                "Searchable, versioned docs",
                "Copy-ready snippets",
                "Runnable examples",
            ],
        ),
        (
            IconKind::LayoutGrid,
            "Templates",
            "Start from a working model",
            [
                "Revenue, product and ops packs",
                "One-click install",
                "Maintained by our data team",
            ],
        ),
        (
            IconKind::Users,
            "Community",
            "18,000 analysts and engineers",
            [
                "Weekly office hours",
                "Regional meetups",
                "Answers within a day",
            ],
        ),
    ],
];

/// Left list + right detail pane; hover previews, click pins the selection.
pub(super) fn master_detail(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    m: usize,
    narrow: bool,
) -> NodeId {
    let c = &t.colors;
    let items = MASTER[m.min(1)];
    let row_k = |i: usize| key(index, 10 + i as u64);
    let selected = pick(arena, index, 2, items.len(), 0);
    let hovered = (0..items.len()).find(|&i| arena.pointer_in(row_k(i)).is_some());
    let shown = hovered.unwrap_or(selected).min(items.len() - 1);
    let list = ui!(arena, t =>
        Column(
            gap: 2.0,
            if narrow { w_full } else { w: 260.0, shrink_0 },
            children: [
                for (i, (icon, title, tag, _)) in items.iter().enumerate() {
                    let on = i == shown;
                    Column(
                        w_full,
                        rounded: t.radius.md,
                        track_bounds: row_k(i),
                        on_click: set(index, 2, i),
                        if on { bg: c.hover },
                        child: dest(arena, t, (*icon, title, tag)),
                    )
                }
            ],
        )
    );

    let (icon, title, tag, bullets) = items[shown];
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: c.surface,
            children: [
                Container(
                    if narrow { col, w_full, gap: 12.0 } else { row, w_full, gap: 16.0 },
                    children: [
                        list,
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            gap: 10.0,
                            p: 16.0,
                            rounded: t.radius.lg,
                            bg: c.elevated,
                            children: [
                                Row(
                                    items_center,
                                    gap: 12.0,
                                    children: [
                                        tile(arena, t, icon, 44.0),
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    title,
                                                    color: c.text,
                                                    size: 16.0,
                                                    weight: SemiBold,
                                                ),
                                                Text(tag, color: c.text_muted, size: 12.5),
                                            ],
                                        ),
                                    ],
                                ),
                                for b in bullets {
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Icon(IconKind::Check, size: 13.0, color: c.success),
                                            Text(b, color: c.text_secondary, size: 12.5),
                                        ],
                                    )
                                }
                                Button(
                                    "Explore",
                                    size: ControlSize::Sm,
                                    variant: ButtonVariant::Outline,
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

/// Links on the left, a large featured article on the right.
pub(super) fn featured(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool) -> NodeId {
    const LINKS: [[Dest; 4]; 2] = [
        [
            (IconKind::Newspaper, "Latest", "Fresh from the newsroom"),
            (IconKind::Flame, "Most read", "What everyone is sharing"),
            (IconKind::Map, "Field notes", "Reporting from the ground"),
            (IconKind::Heart, "Letters", "Readers write back"),
        ],
        [
            (
                IconKind::Target,
                "Getting started",
                "Your first week, mapped",
            ),
            (IconKind::GitBranch, "Workflows", "Patterns that scale"),
            (
                IconKind::Puzzle,
                "Integrations",
                "Connect the tools you use",
            ),
            (IconKind::Clock, "Quick tips", "Two-minute reads"),
        ],
    ];
    const FEATURE: [(&str, &str, &str, &str); 2] = [
        (
            "ESSAY",
            "The quiet return of the small software studio",
            "Why tiny teams are shipping the tools big companies buy.",
            "Mara Ilves · 8 min read",
        ),
        (
            "GUIDE",
            "A calmer on-call: rotations that people keep",
            "Handoffs, runbooks and the alerts worth waking up for.",
            "Theo Brandt · 11 min read",
        ),
    ];
    let c = &t.colors;
    let m = m.min(1);

    let (tag, title, excerpt, by) = FEATURE[m];
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: c.surface,
            children: [
                Container(
                    if narrow { col, w_full, gap: 14.0 } else { row, w_full, gap: 20.0 },
                    children: [
                        Column(
                            gap: 2.0,
                            if narrow { w_full } else { w: 250.0, shrink_0 },
                            children: [
                                for d in LINKS[m].iter() {
                                    dest(arena, t, *d)
                                }
                            ],
                        ),
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            gap: 10.0,
                            cursor: CursorStyle::Pointer,
                            children: [
                                Container(
                                    w_full,
                                    h: if narrow { 110.0 } else { 150.0 },
                                    rounded: t.radius.md,
                                    bg_linear: (135.0, c.accent, c.info),
                                    child: Container(
                                        absolute,
                                        inset: (Some(10.0), None, None, Some(10.0)),
                                        px: 8.0,
                                        py: 3.0,
                                        rounded: t.radius.full,
                                        bg: c.surface,
                                        child: Text(tag, color: c.text, size: 10.0, family: Mono),
                                    ),
                                ),
                                Text(title, color: c.text, size: 16.0, weight: SemiBold),
                                Text(excerpt, color: c.text_muted, size: 12.5),
                                Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Container(
                                            w: 22.0,
                                            h: 22.0,
                                            rounded: 99.0,
                                            bg_linear: (135.0, c.warning, c.danger),
                                        ),
                                        Text(by, color: c.text_secondary, size: 12.0),
                                    ],
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

/// Grid of bordered icon cards.
pub(super) fn card_grid(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool) -> NodeId {
    const CARDS: [&[Dest]; 2] = [
        &[
            (IconKind::Zap, "Automations", "Trigger work from any event"),
            (IconKind::Bot, "Assistants", "Draft replies in your voice"),
            (
                IconKind::Calendar,
                "Scheduling",
                "Shared calendars, no clashes",
            ),
            (IconKind::Inbox, "Shared inbox", "One queue for the team"),
            (IconKind::ChartBar, "Reports", "Weekly numbers, auto-sent"),
            (IconKind::Lock, "Permissions", "Roles down to the field"),
            (IconKind::Globe, "Localisation", "32 languages built in"),
            (IconKind::Search, "Search", "Find anything in a keystroke"),
        ],
        &[
            (IconKind::Mail, "Email", "Two-way sync with any inbox"),
            (
                IconKind::CreditCard,
                "Payments",
                "Invoices that collect themselves",
            ),
            (IconKind::Folder, "Storage", "Attach files from any drive"),
            (IconKind::Plug, "Custom apps", "Build on the open API"),
        ],
    ];
    let c = &t.colors;
    let cards: Vec<NodeId> = CARDS[m.min(1)]
        .iter()
        .map(|(icon, title, desc)| {
            ui!(arena, t =>
                Column(
                    w_full,
                    gap: 8.0,
                    p: 12.0,
                    rounded: t.radius.md,
                    border: (1.0, c.border),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    children: [
                        tile(arena, t, *icon, 30.0),
                        Text(*title, color: c.text, size: 13.0, weight: Medium),
                        Text(*desc, color: c.text_muted, size: 12.0),
                    ],
                )
            )
        })
        .collect();
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: c.surface,
            children: [cols(arena, cards, if narrow { 2 } else { 4 }, 10.0)],
        )
    )
}

/// Products grouped by job, with a changelog teaser.
pub(super) fn suite(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool) -> NodeId {
    /// `(job, [(icon, product, description, pro_only)])`.
    type Job = (
        &'static str,
        [(IconKind, &'static str, &'static str, bool); 2],
    );
    const JOBS: [[Job; 3]; 2] = [
        [
            (
                "PLAN",
                [
                    (IconKind::Map, "Roadmaps", "Quarters at a glance", false),
                    (IconKind::Target, "Goals", "Outcomes, not output", true),
                ],
            ),
            (
                "BUILD",
                [
                    (IconKind::Inbox, "Issues", "Triage in seconds", false),
                    (IconKind::Clock, "Cycles", "Two-week rhythm", false),
                ],
            ),
            (
                "SHIP",
                [
                    (
                        IconKind::Rocket,
                        "Releases",
                        "Notes write themselves",
                        false,
                    ),
                    (
                        IconKind::ChartBar,
                        "Insights",
                        "Velocity you can trust",
                        true,
                    ),
                ],
            ),
        ],
        [
            (
                "TEAMS",
                [
                    (
                        IconKind::Code,
                        "Engineering",
                        "From ticket to deploy",
                        false,
                    ),
                    (IconKind::Palette, "Design", "Specs next to the work", false),
                ],
            ),
            (
                "SIZE",
                [
                    (IconKind::Rocket, "Startups", "Free up to 10 seats", false),
                    (
                        IconKind::Building,
                        "Enterprise",
                        "SSO, audit, residency",
                        true,
                    ),
                ],
            ),
            (
                "SWITCH",
                [
                    (
                        IconKind::GitBranch,
                        "Import",
                        "Bring your backlog over",
                        false,
                    ),
                    (IconKind::Users, "Onboarding", "Guided rollout", true),
                ],
            ),
        ],
    ];
    let c = &t.colors;
    let groups: Vec<NodeId> = JOBS[m.min(1)]
        .iter()
        .map(|(job, items)| {
            ui!(arena, t =>
                Column(
                    gap: 4.0,
                    children: [
                        heading(arena, t, job),
                        for (icon, title, desc, pro) in items {
                            let row = dest(arena, t, (*icon, title, desc));
                            if *pro {
                                Row(
                                    items_center,
                                    justify_between,
                                    children: [
                                        row,
                                        Badge("Pro", tone: BadgeTone::Accent),
                                    ],
                                )
                            } else {
                                row
                            }
                        }
                    ],
                )
            )
        })
        .collect();
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: c.surface,
            children: [
                Container(
                    if narrow {
                        col,
                        w_full,
                        gap: 14.0,
                    } else {
                        row,
                        w_full,
                        items_start,
                        gap: 16.0,
                    },
                    children: [
                        cols(arena, groups, if narrow { 1 } else { 3 }, 12.0),
                        Column(
                            gap: 8.0,
                            p: 14.0,
                            rounded: t.radius.lg,
                            bg: c.elevated,
                            cursor: CursorStyle::Pointer,
                            if narrow { w_full } else { w: 220.0, shrink_0 },
                            children: [
                                Row(
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Badge("New", tone: BadgeTone::Success),
                                        Text(
                                            "Mar 14",
                                            color: c.text_muted,
                                            size: 10.5,
                                            family: Mono,
                                        ),
                                    ],
                                ),
                                Text(
                                    "Cycles now roll over unfinished work",
                                    color: c.text,
                                    size: 13.0,
                                    weight: SemiBold,
                                ),
                                Text(
                                    "Read the changelog →",
                                    color: c.accent,
                                    size: 12.0,
                                    weight: Medium,
                                ),
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

/// "Open menus on: Hover | Click" demo switch above the bar.
pub(super) fn mode_switch(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    hover_mode: bool,
) -> NodeId {
    let c = &t.colors;
    let seg = |arena: &mut UiArena, label: &str, on: bool, v: usize| {
        ui!(arena, t =>
            Row(
                px: 10.0,
                py: 3.0,
                rounded: t.radius.full,
                cursor: CursorStyle::Pointer,
                on_click: set(index, 3, v),
                if on { bg: c.surface, border: (1.0, c.border) },
                child: Text(
                    label,
                    color: if on { c.text } else { c.text_muted },
                    size: 11.5,
                    weight: Medium,
                    no_wrap,
                ),
            )
        )
    };
    ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_end,
            gap: 8.0,
            px: 12.0,
            py: 6.0,
            border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
            children: [
                Text("Open menus on", color: c.text_muted, size: 11.5, no_wrap),
                Row(
                    p: 2.0,
                    rounded: t.radius.full,
                    bg: c.elevated,
                    children: [
                        seg(arena, "Hover", hover_mode, 0),
                        seg(arena, "Click", !hover_mode, 1),
                    ],
                ),
            ],
        )
    )
}

/// Accent icon tile.
pub(super) fn tile(arena: &mut UiArena, t: &EayTheme, icon: IconKind, size: f32) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            items_center,
            justify_center,
            w: size,
            h: size,
            shrink_0,
            rounded: t.radius.md,
            bg: c.accent_subtle,
            child: Icon(icon, size: size * 0.5, color: c.accent),
        )
    )
}
