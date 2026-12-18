//! `Navbar -> Mega menus` (`indices 229..=236`).
//!
//! Auto-state slots: `1` = click-opened menu (`0` closed, `i + 1` = menu `i`), `2` = selected
//! master-detail item, `3` = open mode (`0` hover, `1` click), `4` = hover-opened menu,
//! `5` = panel reveal spring, `6` = last shown menu, `7` = remembered panel height,
//! `10..` = hover-tracked list rows, `24..` = chevron springs, `27..` = triggers,
//! `30` = floating panel, `31` = bar.

use super::{bar, brand, btn, group, icon_btn, key, page_stub, pick, set, stage};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, ButtonVariant, Icon, IconKind};
use eayui_core::{
    BorderSides, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

#[path = "mega_panels.rs"]
mod panels;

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

    let triggers: Vec<NodeId> = menus
        .iter()
        .enumerate()
        .map(|(i, label)| trigger(arena, t, index, i, label, open == i + 1))
        .collect();
    let nav = group(arena, 2.0, triggers);
    let logo = brand(arena, t, name, icon);
    // Very narrow bars keep the menu triggers and fold the CTA into an icon.
    let right = if w < 520.0 {
        icon_btn(arena, t, IconKind::ArrowRight, None)
    } else if index == 236 {
        let plan = Badge::new("Team plan")
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let up = btn(arena, t, "Upgrade", ButtonVariant::Primary);
        group(arena, 8.0, vec![plan, up])
    } else {
        let label = match index {
            229 => "Subscribe",
            231 => "Contact sales",
            _ => "Get started",
        };
        btn(arena, t, label, ButtonVariant::Primary)
    };
    let top = bar(arena, t, vec![logo, nav, right]);

    // Floating panel: springs in (fade + slide) and keeps the last menu while closing.
    let reveal = arena.animate_spring(key(index, 5), if open > 0 { 1.0 } else { 0.0 });
    if open > 0 {
        arena.set_auto_f32(key(index, 6), open as f32);
    }
    let shown = arena.auto_f32(key(index, 6), 0.0) as usize;
    let mut header_kids = vec![top];
    if reveal > 0.01 && shown > 0 {
        let m = shown - 1;
        let content = match index {
            229 => dest_grid(arena, t, CATEGORY[m.min(2)], if narrow { 1 } else { 3 }),
            230 => panels::master_detail(arena, t, index, m, narrow),
            231 => trust(arena, t, m, narrow),
            232 => flyout(arena, t, m, narrow, w),
            233 => mega_columns(arena, t, m, narrow),
            234 => panels::featured(arena, t, m, narrow),
            235 => panels::card_grid(arena, t, m, narrow),
            _ => panels::suite(arena, t, m, narrow),
        };
        let bar_h = arena
            .tracked_bounds(key(index, 31))
            .map_or(50.0, |b| b.height);
        let side = if narrow { 8.0 } else { 12.0 };
        header_kids.push(
            div()
                .absolute()
                .inset(Some(bar_h + 6.0), Some(side), None, Some(side))
                .z_index(30)
                .rounded(t.radius.lg)
                .border(1.0, t.colors.border)
                .bg(t.colors.surface)
                .shadow_lg()
                .clip()
                .opacity(reveal.clamp(0.0, 1.0))
                .translate(0.0, (1.0 - reveal) * -10.0)
                .track_bounds(key(index, 30))
                .child(content)
                .build(arena),
        );
    }
    let header = div()
        .col()
        .w_full()
        .track_bounds(key(index, 31))
        .children(header_kids)
        .build(arena);

    // Reserve room under the bar so the floating panel never gets clipped by the stage.
    if reveal > 0.99
        && let Some(b) = arena.tracked_bounds(key(index, 30))
    {
        let prev = arena.auto_f32(key(index, 7), 0.0);
        arena.set_auto_f32(key(index, 7), prev.max(b.height));
    }
    let page_h = arena.auto_f32(key(index, 7), 260.0).max(140.0) + 24.0;
    let mode = panels::mode_switch(arena, t, index, hover_mode);
    let page = page_stub(arena, t, page_h);
    stage(arena, t, vec![mode, header, page])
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
    let lbl = text_medium(arena, label, col, 13.0);
    let lbl = text_no_wrap(arena, lbl);
    let chev = Icon::new(IconKind::ChevronDown)
        .size(12.0)
        .color(col)
        .build(arena, t);
    let chev = div().row().rotate(spin).child(chev).build(arena);
    let next = if on { 0 } else { i + 1 };
    let mut b = div()
        .row()
        .items_center()
        .shrink_0()
        .gap(4.0)
        .px(10.0)
        .py(6.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .track_bounds(key(index, 27 + i as u64))
        .on_click(set(index, 1, next))
        .children([lbl, chev]);
    if on {
        b = b.bg(c.hover);
    }
    b.build(arena)
}

/// Full-width panel under the bar (normal flow, so the stage grows with it).
pub(super) fn panel(arena: &mut UiArena, t: &EayTheme, kids: Vec<NodeId>) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .p(16.0)
        .gap(14.0)
        .bg(c.surface)
        .children(kids)
        .build(arena)
}

/// Accent icon tile.
pub(super) fn tile(arena: &mut UiArena, t: &EayTheme, icon: IconKind, size: f32) -> NodeId {
    let c = &t.colors;
    let glyph = Icon::new(icon)
        .size(size * 0.5)
        .color(c.accent)
        .build(arena, t);
    div()
        .row()
        .items_center()
        .justify_center()
        .w(size)
        .h(size)
        .shrink_0()
        .rounded(t.radius.md)
        .bg(c.accent_subtle)
        .child(glyph)
        .build(arena)
}

/// Icon + title + description row with hover wash.
pub(super) fn dest(arena: &mut UiArena, t: &EayTheme, d: Dest) -> NodeId {
    let c = &t.colors;
    let icon = tile(arena, t, d.0, 32.0);
    let title = text_medium(arena, d.1, c.text, 13.0);
    let desc = text(arena, d.2, c.text_muted, 12.0);
    let copy = div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .children([title, desc])
        .build(arena);
    div()
        .row()
        .items_start()
        .gap(10.0)
        .p(8.0)
        .rounded(t.radius.md)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .children([icon, copy])
        .build(arena)
}

/// Lays `kids` out in rows of `n` equal columns.
pub(super) fn cols(arena: &mut UiArena, kids: Vec<NodeId>, n: usize, gap: f32) -> NodeId {
    let n = n.max(1);
    let mut rows = Vec::new();
    let mut it = kids.into_iter().peekable();
    while it.peek().is_some() {
        let mut cells: Vec<NodeId> = Vec::with_capacity(n);
        for _ in 0..n {
            let cell = div().col().grow(1.0).basis_0().min_w(0.0);
            cells.push(match it.next() {
                Some(k) => cell.child(k).build(arena),
                None => cell.build(arena),
            });
        }
        rows.push(div().row().w_full().gap(gap).children(cells).build(arena));
    }
    div().col().w_full().gap(gap).children(rows).build(arena)
}

fn dest_grid(arena: &mut UiArena, t: &EayTheme, items: &[Dest], n: usize) -> NodeId {
    let kids: Vec<NodeId> = items.iter().map(|d| dest(arena, t, *d)).collect();
    let grid = cols(arena, kids, n, 4.0);
    panel(arena, t, vec![grid])
}

/// Small uppercase section heading.
pub(super) fn heading(arena: &mut UiArena, t: &EayTheme, s: &str) -> NodeId {
    let l = text_semibold(arena, s, t.colors.text_muted, 11.0);
    text_no_wrap(arena, l)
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
    let proof = cols(arena, proof, if narrow { 1 } else { 2 }, 4.0);
    let stats: Vec<NodeId> = [
        ("99.99%", "uptime, last 12 months"),
        ("4.2B", "events a day"),
        ("38", "Fortune 500 teams"),
    ]
    .iter()
    .map(|(v, l)| {
        let v = text_semibold(arena, *v, c.text, 18.0);
        let l = text(arena, *l, c.text_muted, 11.5);
        div().col().gap(2.0).children([v, l]).build(arena)
    })
    .collect();
    let stats = div()
        .row()
        .wrap()
        .gap(24.0)
        .px(8.0)
        .children(stats)
        .build(arena);
    let left = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(14.0)
        .children([heading(arena, t, "SECURITY & COMPLIANCE"), proof, stats])
        .build(arena);

    let title = text_semibold(arena, "Talk to sales", c.text, 15.0);
    let desc = text(
        arena,
        "Volume pricing, a security review and a named success manager.",
        c.text_secondary,
        12.5,
    );
    let call = btn(arena, t, "Book a call", ButtonVariant::Primary);
    let reply = text_mono(arena, "Avg. reply under 2 hours", c.text_muted, 10.5);
    let mut card = div()
        .col()
        .gap(10.0)
        .p(16.0)
        .rounded(t.radius.lg)
        .bg(c.accent_subtle)
        .border(1.0, c.border)
        .children([title, desc, call, reply]);
    card = if narrow {
        card.w_full()
    } else {
        card.w(240.0).shrink_0()
    };
    let card = card.build(arena);
    let body = if narrow {
        div()
            .col()
            .w_full()
            .gap(14.0)
            .children([left, card])
            .build(arena)
    } else {
        div()
            .row()
            .w_full()
            .gap(18.0)
            .children([left, card])
            .build(arena)
    };
    panel(arena, t, vec![body])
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
    let list: Vec<NodeId> = LISTS[m.min(1)].iter().map(|d| dest(arena, t, *d)).collect();
    let list = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(2.0)
        .children(list)
        .build(arena);

    let (tag, title, meta) = FEATURE[m.min(1)];
    let thumb = div()
        .w_full()
        .h(72.0)
        .rounded(t.radius.md)
        .bg_linear(135.0, c.accent, c.info)
        .build(arena);
    let tag = text_mono(arena, tag, c.accent, 10.0);
    let title = text_semibold(arena, title, c.text, 13.5);
    let meta = text(arena, meta, c.text_muted, 11.5);
    let card = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(8.0)
        .p(10.0)
        .rounded(t.radius.md)
        .bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .children([thumb, tag, title, meta])
        .build(arena);

    let inner = if narrow {
        div().col().w_full().gap(10.0).children([list, card])
    } else {
        div().row().w_full().gap(12.0).children([list, card])
    }
    .build(arena);
    // Compact flyout card anchored under the triggers instead of a full-width sheet.
    let fly = div()
        .col()
        .w((w - 32.0).min(560.0))
        .p(10.0)
        .rounded(t.radius.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .shadow_lg()
        .child(inner)
        .build(arena);
    div()
        .row()
        .w_full()
        .justify_center()
        .px(16.0)
        .pt(8.0)
        .child(fly)
        .build(arena)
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
            let mut kids = vec![heading(arena, t, h)];
            for l in links {
                let lbl = text(arena, *l, c.text_secondary, 13.0);
                kids.push(
                    div()
                        .row()
                        .py(4.0)
                        .cursor(CursorStyle::Pointer)
                        .hover_bg(c.hover)
                        .rounded(t.radius.sm)
                        .child(lbl)
                        .build(arena),
                );
            }
            div().col().gap(4.0).children(kids).build(arena)
        })
        .collect();
    let grid = cols(arena, columns, if narrow { 2 } else { 4 }, 16.0);

    let dot = div().w(7.0).h(7.0).rounded(99.0).bg(c.success).build(arena);
    let status = text(arena, "All systems normal", c.text_secondary, 12.0);
    let status = group(arena, 6.0, vec![dot, status]);
    let changelog = text(arena, "Changelog", c.text_secondary, 12.0);
    let sales = text_medium(arena, "Contact sales →", c.accent, 12.0);
    let links = group(arena, 16.0, vec![changelog, sales]);
    let footer = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .rounded(t.radius.md)
        .bg(c.elevated)
        .children([status, links])
        .build(arena);
    panel(arena, t, vec![grid, footer])
}
