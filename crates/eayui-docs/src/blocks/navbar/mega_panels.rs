//! Panel bodies for Master-Detail, Featured Preview, Card Grid and Product Suite.

use super::*;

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

    let rows: Vec<NodeId> = items
        .iter()
        .enumerate()
        .map(|(i, (icon, title, tag, _))| {
            let on = i == shown;
            let row = dest(arena, t, (*icon, title, tag));
            let mut b = div()
                .col()
                .w_full()
                .rounded(t.radius.md)
                .track_bounds(row_k(i))
                .on_click(set(index, 2, i))
                .child(row);
            if on {
                b = b.bg(c.hover);
            }
            b.build(arena)
        })
        .collect();
    let mut list = div().col().gap(2.0).children(rows);
    list = if narrow {
        list.w_full()
    } else {
        list.w(260.0).shrink_0()
    };
    let list = list.build(arena);

    let (icon, title, tag, bullets) = items[shown];
    let big = tile(arena, t, icon, 44.0);
    let title = text_semibold(arena, title, c.text, 16.0);
    let tag = text(arena, tag, c.text_muted, 12.5);
    let head_copy = div().col().gap(2.0).children([title, tag]).build(arena);
    let head = group(arena, 12.0, vec![big, head_copy]);
    let mut kids = vec![head];
    for b in bullets {
        let tick = Icon::new(IconKind::Check)
            .size(13.0)
            .color(c.success)
            .build(arena, t);
        let l = text(arena, b, c.text_secondary, 12.5);
        kids.push(group(arena, 8.0, vec![tick, l]));
    }
    kids.push(btn(arena, t, "Explore", ButtonVariant::Outline));
    let detail = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .gap(10.0)
        .p(16.0)
        .rounded(t.radius.lg)
        .bg(c.elevated)
        .children(kids)
        .build(arena);

    let body = if narrow {
        div().col().w_full().gap(12.0).children([list, detail])
    } else {
        div().row().w_full().gap(16.0).children([list, detail])
    }
    .build(arena);
    panel(arena, t, vec![body])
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
    let links: Vec<NodeId> = LINKS[m].iter().map(|d| dest(arena, t, *d)).collect();
    let mut list = div().col().gap(2.0).children(links);
    list = if narrow {
        list.w_full()
    } else {
        list.w(250.0).shrink_0()
    };
    let list = list.build(arena);

    let (tag, title, excerpt, by) = FEATURE[m];
    let chip_t = text_mono(arena, tag, c.text, 10.0);
    let chip = div()
        .absolute()
        .inset(Some(10.0), None, None, Some(10.0))
        .px(8.0)
        .py(3.0)
        .rounded(t.radius.full)
        .bg(c.surface)
        .child(chip_t)
        .build(arena);
    let image = div()
        .w_full()
        .h(if narrow { 110.0 } else { 150.0 })
        .rounded(t.radius.md)
        .bg_linear(135.0, c.accent, c.info)
        .child(chip)
        .build(arena);
    let title = text_semibold(arena, title, c.text, 16.0);
    let excerpt = text(arena, excerpt, c.text_muted, 12.5);
    let avatar = div()
        .w(22.0)
        .h(22.0)
        .rounded(99.0)
        .bg_linear(135.0, c.warning, c.danger)
        .build(arena);
    let by = text(arena, by, c.text_secondary, 12.0);
    let author = group(arena, 8.0, vec![avatar, by]);
    let card = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .gap(10.0)
        .cursor(CursorStyle::Pointer)
        .children([image, title, excerpt, author])
        .build(arena);

    let body = if narrow {
        div().col().w_full().gap(14.0).children([list, card])
    } else {
        div().row().w_full().gap(20.0).children([list, card])
    }
    .build(arena);
    panel(arena, t, vec![body])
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
            let i = tile(arena, t, *icon, 30.0);
            let title = text_medium(arena, *title, c.text, 13.0);
            let desc = text(arena, *desc, c.text_muted, 12.0);
            div()
                .col()
                .w_full()
                .gap(8.0)
                .p(12.0)
                .rounded(t.radius.md)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .children([i, title, desc])
                .build(arena)
        })
        .collect();
    let grid = cols(arena, cards, if narrow { 2 } else { 4 }, 10.0);
    panel(arena, t, vec![grid])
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
            let mut kids = vec![heading(arena, t, job)];
            for (icon, title, desc, pro) in items {
                let row = dest(arena, t, (*icon, title, desc));
                if *pro {
                    let badge = Badge::new("Pro").tone(BadgeTone::Accent).build(arena, t);
                    kids.push(
                        div()
                            .row()
                            .items_center()
                            .justify_between()
                            .children([row, badge])
                            .build(arena),
                    );
                } else {
                    kids.push(row);
                }
            }
            div().col().gap(4.0).children(kids).build(arena)
        })
        .collect();
    let grid = cols(arena, groups, if narrow { 1 } else { 3 }, 12.0);

    let new = Badge::new("New").tone(BadgeTone::Success).build(arena, t);
    let date = text_mono(arena, "Mar 14", c.text_muted, 10.5);
    let head = group(arena, 8.0, vec![new, date]);
    let title = text_semibold(arena, "Cycles now roll over unfinished work", c.text, 13.0);
    let more = text_medium(arena, "Read the changelog →", c.accent, 12.0);
    let mut teaser = div()
        .col()
        .gap(8.0)
        .p(14.0)
        .rounded(t.radius.lg)
        .bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .children([head, title, more]);
    teaser = if narrow {
        teaser.w_full()
    } else {
        teaser.w(220.0).shrink_0()
    };
    let teaser = teaser.build(arena);
    let body = if narrow {
        div().col().w_full().gap(14.0).children([grid, teaser])
    } else {
        div()
            .row()
            .w_full()
            .items_start()
            .gap(16.0)
            .children([grid, teaser])
    }
    .build(arena);
    panel(arena, t, vec![body])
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
        let l = text_medium(arena, label, if on { c.text } else { c.text_muted }, 11.5);
        let l = text_no_wrap(arena, l);
        let mut b = div()
            .row()
            .px(10.0)
            .py(3.0)
            .rounded(t.radius.full)
            .cursor(CursorStyle::Pointer)
            .on_click(set(index, 3, v))
            .child(l);
        if on {
            b = b.bg(c.surface).border(1.0, c.border);
        }
        b.build(arena)
    };
    let hover = seg(arena, "Hover", hover_mode, 0);
    let click = seg(arena, "Click", !hover_mode, 1);
    let tray = div()
        .row()
        .p(2.0)
        .rounded(t.radius.full)
        .bg(c.elevated)
        .children([hover, click])
        .build(arena);
    let lbl = text(arena, "Open menus on", c.text_muted, 11.5);
    let lbl = text_no_wrap(arena, lbl);
    div()
        .row()
        .w_full()
        .items_center()
        .justify_end()
        .gap(8.0)
        .px(12.0)
        .py(6.0)
        .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .children([lbl, tray])
        .build(arena)
}
