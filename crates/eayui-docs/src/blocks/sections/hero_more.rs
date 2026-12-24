//! Hero blocks `256..=261`: Developer, Stats, Bento, Waitlist, Testimonial, Pricing Teaser.

use super::*;
use eayui_components::AnimatedNumber;

/// Renders hero block `index` (`256..=261`) as stage children.
pub(super) fn render(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    match index {
        256 => developer(arena, t, index, narrow),
        257 => stats(arena, t, index, narrow),
        258 => bento(arena, t, index, narrow),
        259 => super::conv::waitlist(arena, t, index),
        260 => super::conv::testimonial(arena, t, index, narrow),
        _ => super::conv::pricing_teaser(arena, t, index, narrow),
    }
}

fn developer(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    const TABS: [(&str, &[&str]); 2] = [
        (
            "Install",
            &[
                "$ cargo add quillkv",
                "$ quill init --region eu-west",
                "✓ project ready in 1.8s",
            ],
        ),
        (
            "Usage",
            &[
                "let db = quillkv::connect(env!(\"QUILL_URL\"))?;",
                "db.put(\"user:42\", &profile).await?;",
                "let p: Profile = db.get(\"user:42\").await?;",
            ],
        ),
    ];
    let c = &t.colors;
    let tab = pick(arena, index, 0, TABS.len(), 0);
    // Slot 1 holds `tab + 1` once that tab's snippet was copied.
    let copied = pick(arena, index, 1, TABS.len() + 1, 0) == tab + 1;

    // What to paste: without the prompt and the lines the commands print.
    let snippet: Vec<&str> = TABS[tab]
        .1
        .iter()
        .filter(|l| !l.starts_with('✓'))
        .map(|l| l.trim_start_matches("$ "))
        .collect();
    let copy_it = set(index, 1, tab + 1);
    arena.copy_on_action(copy_it.id(), snippet.join("\n"));

    let tabs: Vec<NodeId> = TABS
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let on = i == tab;
            let l = text_medium(arena, *name, if on { c.text } else { c.text_muted }, 12.0);
            let l = text_no_wrap(arena, l);
            let mut b = div()
                .row()
                .px(10.0)
                .py(6.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .child(l);
            if on {
                b = b.border_sides(eayui_core::BorderSides::only(0.0, 0.0, 2.0, 0.0, c.accent));
            }
            b.build(arena)
        })
        .collect();
    let tabs = group(arena, 2.0, tabs);
    let copy_icon = Icon::new(if copied {
        IconKind::Check
    } else {
        IconKind::Copy
    })
    .size(12.0)
    .color(if copied { c.success } else { c.text_muted })
    .build(arena, t);
    let copy_l = text_medium(
        arena,
        if copied { "Copied" } else { "Copy" },
        c.text_muted,
        11.5,
    );
    let copy = div()
        .row()
        .items_center()
        .gap(5.0)
        .px(8.0)
        .py(4.0)
        .rounded(t.radius.sm)
        .hover_bg(c.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(copy_it)
        .children([copy_icon, copy_l])
        .build(arena);
    let head = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(8.0)
        .bg(c.elevated)
        .children([tabs, copy])
        .build(arena);
    let lines: Vec<NodeId> = TABS[tab]
        .1
        .iter()
        .map(|l| {
            let col = if l.starts_with('✓') {
                c.success
            } else {
                c.text
            };
            text_mono(arena, *l, col, 12.0)
        })
        .collect();
    let code = div()
        .col()
        .w_full()
        .gap(6.0)
        .p(14.0)
        .children(lines)
        .build(arena);
    let term = div()
        .col()
        .grow(1.2)
        .basis_0()
        .min_w(0.0)
        .w_full()
        .rounded(t.radius.lg)
        .border(1.0, c.border)
        .bg(c.surface)
        .clip()
        .children([head, code])
        .build(arena);

    let docs = btn(arena, t, "Read the docs", ButtonVariant::Primary);
    let gh = btn(arena, t, "View source", ButtonVariant::Outline);
    let kids = vec![
        eyebrow(arena, t, "Open source · MIT"),
        headline(
            arena,
            t,
            "A key-value store you can read in an afternoon",
            26.0,
        ),
        lede(
            arena,
            t,
            "Typed Rust client, single binary server, and backups that are just files.",
        ),
        group(arena, 8.0, vec![docs, gh]),
    ];
    let left = copy_col(arena, kids, false);
    let top = nav(arena, t, "QuillKV", IconKind::Terminal);
    vec![top, split(arena, narrow, left, term)]
}

fn stats(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    const PERIODS: [&str; 3] = ["30 days", "90 days", "1 year"];
    const STATS: [(&str, &str, &str, [f64; 3]); 3] = [
        ("Orders routed", "", "", [48_210.0, 151_904.0, 612_480.0]),
        ("On-time rate", "", "%", [97.4, 96.8, 97.1]),
        ("Saved per order", "$", "", [1.84, 1.92, 2.07]),
    ];
    let c = &t.colors;
    let p = pick(arena, index, 0, PERIODS.len(), 0);
    let periods: Vec<NodeId> = PERIODS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let v = if i == p {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            };
            action_btn(arena, t, name, v, set(index, 0, i))
        })
        .collect();
    let periods = group(arena, 4.0, periods);
    let cards: Vec<NodeId> = STATS
        .iter()
        .enumerate()
        .map(|(i, (label, pre, suf, vals))| {
            let decimals = if i == 0 {
                0
            } else {
                if i == 2 { 2 } else { 1 }
            };
            let n = AnimatedNumber::new(key(index, 10 + i as u64), vals[p])
                .prefix(*pre)
                .suffix(*suf)
                .decimals(decimals)
                .size(26.0)
                .weight(eayui_core::FontWeight::Bold)
                .build(arena, t);
            let l = text(arena, *label, c.text_muted, 12.0);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .gap(4.0)
                .p(16.0)
                .rounded(t.radius.lg)
                .border(1.0, c.border)
                .bg(c.surface)
                .children([n, l])
                .build(arena)
        })
        .collect();
    let grid = if narrow {
        div().col().w_full().gap(10.0).children(cards).build(arena)
    } else {
        div().row().w_full().gap(12.0).children(cards).build(arena)
    };
    let start = btn(arena, t, "Route your first order", ButtonVariant::Primary);
    let content = div()
        .col()
        .w_full()
        .items_center()
        .gap(14.0)
        .p(if narrow { 20.0 } else { 36.0 })
        .children([
            eyebrow(arena, t, "Logistics, measured"),
            headline(arena, t, "Every parcel on the fastest lane", 30.0),
            lede(
                arena,
                t,
                "Live numbers from teams routing with us. Pick a period to compare.",
            ),
            periods,
            grid,
            start,
        ])
        .build(arena);
    let top = nav(arena, t, "Laneway", IconKind::MapPin);
    vec![top, content]
}

fn bento(arena: &mut UiArena, t: &EayTheme, index: usize, narrow: bool) -> Vec<NodeId> {
    const TILES: [(IconKind, &str, &str); 4] = [
        (
            IconKind::Bot,
            "Assistants",
            "Drafts replies from your own help centre.",
        ),
        (
            IconKind::Workflow,
            "Automations",
            "Route, tag and escalate without code.",
        ),
        (
            IconKind::Plug,
            "Integrations",
            "Two-way sync with the tools you already use.",
        ),
        (
            IconKind::Shield,
            "Guardrails",
            "PII redaction and audit trails on by default.",
        ),
    ];
    let c = &t.colors;
    let sel = pick(arena, index, 0, TILES.len(), 0);
    let mut tiles: Vec<NodeId> = TILES
        .iter()
        .enumerate()
        .map(|(i, (icon, title, desc))| {
            let on = i == sel;
            let ic = Icon::new(*icon)
                .size(16.0)
                .color(if on { c.on_accent } else { c.accent })
                .build(arena, t);
            let ic = div()
                .row()
                .items_center()
                .justify_center()
                .w(30.0)
                .h(30.0)
                .rounded(t.radius.md)
                .bg(if on { c.accent } else { c.accent_subtle })
                .child(ic)
                .build(arena);
            let tt = text_semibold(arena, *title, c.text, 13.5);
            let mut kids = vec![ic, tt];
            if on {
                kids.push(text(arena, *desc, c.text_muted, 12.0));
            }
            div()
                .col()
                .grow(if on { 1.6 } else { 1.0 })
                .basis_0()
                .min_w(0.0)
                .min_h(if on { 120.0 } else { 96.0 })
                .gap(8.0)
                .p(14.0)
                .rounded(t.radius.lg)
                .border(1.0, if on { c.accent } else { c.border })
                .bg(c.surface)
                .hover_lift(2.0)
                .cursor(CursorStyle::Pointer)
                .on_click(set(index, 0, i))
                .children(kids)
                .build(arena)
        })
        .collect();
    let row2 = tiles.split_off(2);
    let r1 = div().row().w_full().gap(10.0).children(tiles).build(arena);
    let r2 = div().row().w_full().gap(10.0).children(row2).build(arena);
    let grid = div()
        .col()
        .grow(1.2)
        .basis_0()
        .min_w(0.0)
        .w_full()
        .gap(10.0)
        .children([r1, r2])
        .build(arena);
    let start = btn(arena, t, "Try it free", ButtonVariant::Primary);
    let kids = vec![
        eyebrow(arena, t, "Support, rebuilt"),
        headline(arena, t, "Answer faster without hiring faster", 28.0),
        lede(
            arena,
            t,
            "Four building blocks that turn a busy inbox into a calm queue. Click one to learn more.",
        ),
        start,
    ];
    let left = copy_col(arena, kids, false);
    let top = nav(arena, t, "Helpwise", IconKind::Sparkles);
    vec![top, split(arena, narrow, left, grid)]
}
