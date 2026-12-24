//! `Navbar -> Mega menus` (`indices 229..=236`).
//!
//! Auto-state slots: `1` = click-opened menu (`0` closed, `i + 1` = menu `i`), `2` = selected
//! master-detail item, `3` = open mode (`0` hover, `1` click), `4` = hover-opened menu,
//! `5` = panel reveal spring, `6` = last shown menu, `7` = remembered panel height,
//! `10..` = hover-tracked list rows, `24..` = chevron springs, `27..` = triggers,
//! `30` = floating panel, `31` = bar.

use super::{bar, brand, icon_btn, key, page_stub, pick, set};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{BorderSides, CursorStyle, EayTheme, NodeId, UiArena};

#[path = "mega_panels.rs"]
mod panels;
use panels::tile;

/// `(icon, title, one-line description)` destination.
type Dest = (IconKind, &'static str, &'static str);

/// Renders mega-menu navbar `index` at preview width `w`.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, index: usize, w: f32) -> NodeId {
    let t = &app.theme;
    let narrow = w < 640.0;
    let (name, icon, menus, init): (&str, IconKind, &[&str], usize) = match index {
        229 => (
            "Inkwell",
            IconKind::Feather,
            &["Topics", "Formats", "Authors"],
            1,
        ),
        230 => ("Quarry", IconKind::Database, &["Products", "Resources"], 1),
        231 => ("Bastion", IconKind::Shield, &["Platform", "Enterprise"], 2),
        232 => ("Driftwood", IconKind::Anchor, &["Solutions", "Learn"], 1),
        233 => (
            "Meridian",
            IconKind::Compass,
            &["Platform", "Developers"],
            1,
        ),
        234 => ("Lantern", IconKind::Newspaper, &["Stories", "Guides"], 1),
        235 => (
            "Gridline",
            IconKind::LayoutGrid,
            &["Features", "Integrations"],
            1,
        ),
        _ => ("Cadence", IconKind::Workflow, &["Products", "Solutions"], 1),
    };
    let hover_mode = pick(arena, index, 3, 2, 0) == 0;
    let open = if hover_mode {
        // Open the hovered trigger; keep the current menu while the pointer is
        // still on the bar or inside the panel, close once it leaves both.
        let hovered =
            (0..menus.len()).find(|&i| arena.pointer_in(key(index, 27 + i as u64)).is_some());
        let inside = arena.pointer_in(key(index, 31)).is_some()
            || arena.pointer_in(key(index, 30)).is_some();
        let prev = arena.auto_f32(key(index, 4), 0.0) as usize;
        let o = match hovered {
            Some(i) => i + 1,
            None if inside => prev,
            None => 0,
        };
        arena.set_auto_f32(key(index, 4), o as f32);
        o
    } else {
        pick(arena, index, 1, menus.len() + 1, init)
    };
    let nav = ui!(arena, t =>
        Row(
            items_center,
            gap: 2.0,
            children: [
                for (i, label) in menus.iter().enumerate() {
                    trigger(arena, t, index, i, label, open == i + 1)
                }
            ],
        )
    );
    let logo = brand(arena, t, name, icon);
    // Very narrow bars keep the menu triggers and fold the CTA into an icon.
    let right = if w < 520.0 {
        icon_btn(arena, t, IconKind::ArrowRight, None)
    } else if index == 236 {
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Badge("Team plan", tone: BadgeTone::Accent),
                    Button("Upgrade", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                ],
            )
        )
    } else {
        let label = match index {
            229 => "Subscribe",
            231 => "Contact sales",
            _ => "Get started",
        };
        ui!(arena, t => Button(label, size: ControlSize::Sm, variant: ButtonVariant::Primary))
    };

    // Floating panel: springs in (fade + slide) and keeps the last menu while closing.
    let reveal = arena.animate_spring(key(index, 5), if open > 0 { 1.0 } else { 0.0 });
    if open > 0 {
        arena.set_auto_f32(key(index, 6), open as f32);
    }
    let shown = arena.auto_f32(key(index, 6), 0.0) as usize;

    // Reserve room under the bar so the floating panel never gets clipped by the stage.
    if reveal > 0.99
        && let Some(b) = arena.tracked_bounds(key(index, 30))
    {
        let prev = arena.auto_f32(key(index, 7), 0.0);
        arena.set_auto_f32(key(index, 7), prev.max(b.height));
    }
    let page_h = arena.auto_f32(key(index, 7), 260.0).max(140.0) + 24.0;
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, t.colors.border),
            bg: t.colors.canvas,
            clip,
            children: [
                panels::mode_switch(arena, t, index, hover_mode),
                Column(
                    w_full,
                    track_bounds: key(index, 31),
                    children: [
                        bar(arena, t, vec![logo, nav, right]),
                        if reveal > 0.01 && shown > 0 {
                            let m = shown - 1;
                            let bar_h = arena
                                .tracked_bounds(key(index, 31))
                                .map_or(50.0, |b| b.height);
                            let side = if narrow { 8.0 } else { 12.0 };
                            Container(
                                absolute,
                                inset: (Some(bar_h + 6.0), Some(side), None, Some(side)),
                                z_index: 30,
                                rounded: t.radius.lg,
                                border: (1.0, t.colors.border),
                                bg: t.colors.surface,
                                shadow_lg,
                                clip,
                                opacity: reveal.clamp(0.0, 1.0),
                                translate: (0.0, (1.0 - reveal) * -10.0),
                                track_bounds: key(index, 30),
                                child: match index {
                                    229 => {
                                        dest_grid(
                                            arena,
                                            t,
                                            CATEGORY[m.min(2)],
                                            if narrow { 1 } else { 3 },
                                        )
                                    }
                                    230 => panels::master_detail(arena, t, index, m, narrow),
                                    231 => trust(arena, t, m, narrow),
                                    232 => flyout(arena, t, m, narrow, w),
                                    233 => mega_columns(arena, t, m, narrow),
                                    234 => panels::featured(arena, t, m, narrow),
                                    235 => panels::card_grid(arena, t, m, narrow),
                                    _ => panels::suite(arena, t, m, narrow),
                                },
                            )
                        }
                    ],
                ),
                page_stub(arena, t, page_h),
            ],
        )
    )
}

/// Menu trigger with a chevron that springs upside-down while its panel is open.
fn trigger(
    arena: &mut UiArena,
    t: &EayTheme,
    index: usize,
    i: usize,
    label: &str,
    on: bool,
) -> NodeId {
    let c = &t.colors;
    let spin = arena.animate_spring(key(index, 24 + i as u64), if on { 180.0 } else { 0.0 });
    let col = if on { c.text } else { c.text_muted };
    let next = if on { 0 } else { i + 1 };
    ui!(arena, t =>
        Row(
            items_center,
            shrink_0,
            gap: 4.0,
            px: 10.0,
            py: 6.0,
            rounded: t.radius.sm,
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            track_bounds: key(index, 27 + i as u64),
            on_click: set(index, 1, next),
            if on { bg: c.hover },
            children: [
                Text(label, color: col, size: 13.0, weight: Medium, no_wrap),
                Row(
                    rotate: spin,
                    child: Icon(IconKind::ChevronDown, size: 12.0, color: col),
                ),
            ],
        )
    )
}

/// Icon + title + description row with hover wash.
pub(super) fn dest(arena: &mut UiArena, t: &EayTheme, d: Dest) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            items_start,
            gap: 10.0,
            p: 8.0,
            rounded: t.radius.md,
            hover_bg: c.hover,
            cursor: CursorStyle::Pointer,
            children: [
                tile(arena, t, d.0, 32.0),
                Column(
                    grow: 1.0,
                    min_w: 0.0,
                    gap: 2.0,
                    children: [
                        Text(d.1, color: c.text, size: 13.0, weight: Medium),
                        Text(d.2, color: c.text_muted, size: 12.0),
                    ],
                ),
            ],
        )
    )
}

/// Lays `kids` out in rows of `n` equal columns.
pub(super) fn cols(arena: &mut UiArena, kids: Vec<NodeId>, n: usize, gap: f32) -> NodeId {
    let n = n.max(1);
    let mut rows = Vec::new();
    let mut it = kids.into_iter().peekable();
    while it.peek().is_some() {
        rows.push(ui!(arena =>
            Row(
                w_full,
                gap: gap,
                children: [
                    for _ in 0..n {
                        Column(grow: 1.0, basis_0, min_w: 0.0, children: [..it.next()])
                    }
                ],
            )
        ));
    }
    ui!(arena => Column(w_full, gap: gap, children: [..rows]))
}

fn dest_grid(arena: &mut UiArena, t: &EayTheme, items: &[Dest], n: usize) -> NodeId {
    let kids: Vec<NodeId> = items.iter().map(|d| dest(arena, t, *d)).collect();
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: t.colors.surface,
            children: [cols(arena, kids, n, 4.0)],
        )
    )
}

/// Small uppercase section heading.
pub(super) fn heading(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    ui!(arena, t => Text(s, color: t.colors.text_muted, size: 11.0, weight: SemiBold, no_wrap))
}

const CATEGORY: [&[Dest]; 3] = [
    &[
        (IconKind::Cpu, "Engineering", "Systems, tooling and craft"),
        (IconKind::Palette, "Design", "Interfaces, type and colour"),
        (
            IconKind::Briefcase,
            "Business",
            "Strategy, pricing and growth",
        ),
        (IconKind::Users, "Culture", "Teams, hiring and remote work"),
        (IconKind::Shield, "Security", "Threats, audits and privacy"),
        (IconKind::Sparkles, "AI", "Models, agents and evaluation"),
    ],
    &[
        (IconKind::FileText, "Essays", "Long reads, once a week"),
        (
            IconKind::Headphones,
            "Podcast",
            "Conversations with builders",
        ),
        (IconKind::Video, "Video", "Short walkthroughs and talks"),
        (IconKind::Mail, "Newsletter", "The Friday digest"),
    ],
    &[
        (IconKind::Star, "Staff picks", "Editors' favourite writers"),
        (IconKind::Users, "Contributors", "Over 200 guest authors"),
        (
            IconKind::Plus,
            "Write for us",
            "Pitch a story in five minutes",
        ),
    ],
];

fn trust(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool) -> NodeId {
    const PLATFORM: [Dest; 4] = [
        (
            IconKind::Server,
            "Hosting",
            "Managed regions on three clouds",
        ),
        (IconKind::Webhook, "Webhooks", "Signed, retried, replayable"),
        (IconKind::Terminal, "CLI", "Script every workspace action"),
        (
            IconKind::Gauge,
            "Observability",
            "Traces, metrics and alerts",
        ),
    ];
    const PROOF: [Dest; 4] = [
        (
            IconKind::ShieldCheck,
            "SOC 2 Type II",
            "Audited every year by an independent firm",
        ),
        (
            IconKind::Key,
            "SAML SSO & SCIM",
            "Okta, Entra ID and Google Workspace",
        ),
        (
            IconKind::FileText,
            "Audit logs",
            "Every action, exportable for 400 days",
        ),
        (IconKind::Lock, "Data residency", "EU, US and APAC regions"),
    ];
    if m == 0 {
        return dest_grid(arena, t, &PLATFORM, if narrow { 1 } else { 2 });
    }
    let c = &t.colors;
    let proof: Vec<NodeId> = PROOF.iter().map(|d| dest(arena, t, *d)).collect();
    let left = ui!(arena, t =>
        Column(
            grow: 1.0,
            basis_0,
            min_w: 0.0,
            gap: 14.0,
            children: [
                Text(
                    "SECURITY & COMPLIANCE",
                    color: c.text_muted,
                    size: 11.0,
                    weight: SemiBold,
                    no_wrap,
                ),
                cols(arena, proof, if narrow { 1 } else { 2 }, 4.0),
                Row(
                    wrap,
                    gap: 24.0,
                    px: 8.0,
                    children: [
                        for (v, l) in [
                            ("99.99%", "uptime, last 12 months"),
                            ("4.2B", "events a day"),
                            ("38", "Fortune 500 teams"),
                        ]
                        .iter() {
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(*v, color: c.text, size: 18.0, weight: SemiBold),
                                    Text(*l, color: c.text_muted, size: 11.5),
                                ],
                            )
                        }
                    ],
                ),
            ],
        )
    );
    let card = ui!(arena, t =>
        Column(
            gap: 10.0,
            p: 16.0,
            rounded: t.radius.lg,
            bg: c.accent_subtle,
            border: (1.0, c.border),
            if narrow { w_full } else { w: 240.0, shrink_0 },
            children: [
                Text("Talk to sales", color: c.text, size: 15.0, weight: SemiBold),
                Text(
                    "Volume pricing, a security review and a named success manager.",
                    color: c.text_secondary,
                    size: 12.5,
                ),
                Button("Book a call", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                Text("Avg. reply under 2 hours", color: c.text_muted, size: 10.5, family: Mono),
            ],
        )
    );
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            bg: c.surface,
            children: [
                if narrow {
                    Column(w_full, gap: 14.0, children: [left, card])
                } else {
                    Row(w_full, gap: 18.0, children: [left, card])
                }
            ],
        )
    )
}

fn flyout(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool, w: f32) -> NodeId {
    const LISTS: [[Dest; 3]; 2] = [
        [
            (IconKind::Rocket, "Startups", "Launch with sane defaults"),
            (IconKind::Building, "Agencies", "One login, every client"),
            (IconKind::Store, "Retail", "Stock, orders and staff"),
        ],
        [
            (IconKind::BookOpen, "Guides", "Step-by-step playbooks"),
            (IconKind::Video, "Webinars", "Live every other Thursday"),
            (IconKind::MessageSquare, "Forum", "Ask the community"),
        ],
    ];
    const FEATURE: [(&str, &str, &str); 2] = [
        (
            "CASE STUDY",
            "How a 12-person studio cut invoicing to one afternoon",
            "6 min read →",
        ),
        (
            "GUIDE",
            "Migrating from spreadsheets in a weekend",
            "12 min read →",
        ),
    ];
    let c = &t.colors;

    let (tag, title, meta) = FEATURE[m.min(1)];
    // Compact flyout card anchored under the triggers instead of a full-width sheet.
    let fly = ui!(arena, t =>
        Column(
            w: (w - 32.0).min(560.0),
            p: 10.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            shadow_lg,
            child: Container(
                if narrow { col, w_full, gap: 10.0 } else { row, w_full, gap: 12.0 },
                children: [
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 2.0,
                        children: [
                            for d in LISTS[m.min(1)].iter() {
                                dest(arena, t, *d)
                            }
                        ],
                    ),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 8.0,
                        p: 10.0,
                        rounded: t.radius.md,
                        bg: c.elevated,
                        cursor: CursorStyle::Pointer,
                        children: [
                            Container(
                                w_full,
                                h: 72.0,
                                rounded: t.radius.md,
                                bg_linear: (135.0, c.accent, c.info),
                            ),
                            Text(tag, color: c.accent, size: 10.0, family: Mono),
                            Text(title, color: c.text, size: 13.5, weight: SemiBold),
                            Text(meta, color: c.text_muted, size: 11.5),
                        ],
                    ),
                ],
            ),
        )
    );
    ui!(arena, t => Row(w_full, justify_center, px: 16.0, pt: 8.0, child: fly))
}

fn mega_columns(arena: &mut UiArena, t: &EayTheme, m: usize, narrow: bool) -> NodeId {
    const MENUS: [[(&str, [&str; 4]); 4]; 2] = [
        [
            ("BUILD", ["Editor", "Components", "Themes", "Assets"]),
            ("RUN", ["Hosting", "Edge cache", "Cron jobs", "Secrets"]),
            ("OBSERVE", ["Logs", "Traces", "Uptime", "Alerts"]),
            (
                "COLLABORATE",
                ["Reviews", "Comments", "Roles", "Audit trail"],
            ),
        ],
        [
            (
                "START",
                ["Quickstart", "Tutorials", "Examples", "Templates"],
            ),
            ("REFERENCE", ["REST API", "SDKs", "CLI", "Webhooks"]),
            ("COMMUNITY", ["Forum", "Discord", "Meetups", "Champions"]),
            ("SUPPORT", ["Status", "Changelog", "Help centre", "Contact"]),
        ],
    ];
    let c = &t.colors;
    let columns: Vec<NodeId> = MENUS[m.min(1)]
        .iter()
        .map(|(h, links)| {
            ui!(arena, t =>
                Column(
                    gap: 4.0,
                    children: [
                        Text(*h, color: c.text_muted, size: 11.0, weight: SemiBold, no_wrap),
                        for l in links {
                            Row(
                                py: 4.0,
                                cursor: CursorStyle::Pointer,
                                hover_bg: c.hover,
                                rounded: t.radius.sm,
                                child: Text(*l, color: c.text_secondary, size: 13.0),
                            )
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
                cols(arena, columns, if narrow { 2 } else { 4 }, 16.0),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    justify_between,
                    gap: 8.0,
                    px: 12.0,
                    py: 8.0,
                    rounded: t.radius.md,
                    bg: c.elevated,
                    children: [
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Container(w: 7.0, h: 7.0, rounded: 99.0, bg: c.success),
                                Text("All systems normal", color: c.text_secondary, size: 12.0),
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 16.0,
                            children: [
                                Text("Changelog", color: c.text_secondary, size: 12.0),
                                Text(
                                    "Contact sales →",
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
