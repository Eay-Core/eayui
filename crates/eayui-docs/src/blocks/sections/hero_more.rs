//! Hero blocks `256..=261`: Developer, Stats, Bento, Waitlist, Testimonial, Pricing Teaser.

use super::*;
use eayui_components::AnimatedNumber;
use eayui_components::ui;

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
    let term = ui!(arena, t =>
        Column(
            grow: 1.2,
            basis_0,
            min_w: 0.0,
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.surface,
            clip,
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    px: 8.0,
                    bg: c.elevated,
                    children: [
                        Row(
                            items_center,
                            gap: 2.0,
                            children: [
                                for (i, (name, _)) in TABS.iter().enumerate() {
                                    let on = i == tab;
                                    Row(
                                        px: 10.0,
                                        py: 6.0,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(index, 0, i),
                                        if on {
                                            border_sides: eayui_core::BorderSides::only(
                                                0.0, 0.0, 2.0, 0.0, c.accent,
                                            ),
                                        },
                                        child: Text(
                                            *name,
                                            color: if on { c.text } else { c.text_muted },
                                            size: 12.0,
                                            weight: Medium,
                                            no_wrap,
                                        ),
                                    )
                                }
                            ],
                        ),
                        Row(
                            items_center,
                            gap: 5.0,
                            px: 8.0,
                            py: 4.0,
                            rounded: t.radius.sm,
                            hover_bg: c.hover,
                            cursor: CursorStyle::Pointer,
                            on_click: copy_it,
                            children: [
                                Icon(
                                    if copied { IconKind::Check } else { IconKind::Copy },
                                    size: 12.0,
                                    color: if copied { c.success } else { c.text_muted },
                                ),
                                Text(
                                    if copied { "Copied" } else { "Copy" },
                                    color: c.text_muted,
                                    size: 11.5,
                                    weight: Medium,
                                ),
                            ],
                        ),
                    ],
                ),
                Column(
                    w_full,
                    gap: 6.0,
                    p: 14.0,
                    children: [
                        for l in TABS[tab].1.iter() {
                            let col = if l.starts_with('✓') { c.success } else { c.text };
                            Text(*l, color: col, size: 12.0, family: Mono)
                        }
                    ],
                ),
            ],
        )
    );
    let kids = vec![
        eyebrow(arena, t, "Open source · MIT"),
        ui!(arena, t =>
            Text(
                "A key-value store you can read in an afternoon",
                color: c.text,
                size: 26.0,
                weight: Bold,
            )
        ),
        ui!(arena, t =>
            Text(
                "Typed Rust client, single binary server, and backups that are just files.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        ui!(arena, t =>
            Row(
                items_center,
                gap: 8.0,
                children: [
                    Button("Read the docs", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                    Button("View source", size: ControlSize::Sm, variant: ButtonVariant::Outline),
                ],
            )
        ),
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
    let cards: Vec<NodeId> = STATS
        .iter()
        .enumerate()
        .map(|(i, (label, pre, suf, vals))| {
            let decimals = if i == 0 {
                0
            } else {
                if i == 2 { 2 } else { 1 }
            };
            ui!(arena, t =>
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 4.0,
                    p: 16.0,
                    rounded: t.radius.lg,
                    border: (1.0, c.border),
                    bg: c.surface,
                    children: [
                        AnimatedNumber(
                            key(index, 10 + i as u64),
                            vals[p],
                            prefix: *pre,
                            suffix: *suf,
                            decimals: decimals,
                            size: 26.0,
                            weight: eayui_core::FontWeight::Bold,
                        ),
                        Text(*label, color: c.text_muted, size: 12.0),
                    ],
                )
            )
        })
        .collect();
    let content = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 14.0,
            p: if narrow { 20.0 } else { 36.0 },
            children: [
                eyebrow(arena, t, "Logistics, measured"),
                Text("Every parcel on the fastest lane", color: c.text, size: 30.0, weight: Bold),
                Text(
                    "Live numbers from teams routing with us. Pick a period to compare.",
                    color: c.text_muted,
                    size: 14.0,
                ),
                Row(
                    items_center,
                    gap: 4.0,
                    children: [
                        for (i, name) in PERIODS.iter().enumerate() {
                            let v = if i == p {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            };
                            Button(
                                *name,
                                size: ControlSize::Sm,
                                variant: v,
                                on_click: set(index, 0, i),
                            )
                        }
                    ],
                ),
                if narrow {
                    Column(w_full, gap: 10.0, children: [..cards])
                } else {
                    Row(w_full, gap: 12.0, children: [..cards])
                }
                Button(
                    "Route your first order",
                    size: ControlSize::Sm,
                    variant: ButtonVariant::Primary,
                ),
            ],
        )
    );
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
            ui!(arena, t =>
                Column(
                    grow: if on { 1.6 } else { 1.0 },
                    basis_0,
                    min_w: 0.0,
                    min_h: if on { 120.0 } else { 96.0 },
                    gap: 8.0,
                    p: 14.0,
                    rounded: t.radius.lg,
                    border: (1.0, if on { c.accent } else { c.border }),
                    bg: c.surface,
                    hover_lift: 2.0,
                    cursor: CursorStyle::Pointer,
                    on_click: set(index, 0, i),
                    children: [
                        Row(
                            items_center,
                            justify_center,
                            w: 30.0,
                            h: 30.0,
                            rounded: t.radius.md,
                            bg: if on { c.accent } else { c.accent_subtle },
                            child: Icon(
                                *icon,
                                size: 16.0,
                                color: if on { c.on_accent } else { c.accent },
                            ),
                        ),
                        Text(*title, color: c.text, size: 13.5, weight: SemiBold),
                        if on {
                            Text(*desc, color: c.text_muted, size: 12.0)
                        }
                    ],
                )
            )
        })
        .collect();
    let row2 = tiles.split_off(2);
    let grid = ui!(arena, t =>
        Column(
            grow: 1.2,
            basis_0,
            min_w: 0.0,
            w_full,
            gap: 10.0,
            children: [
                Row(w_full, gap: 10.0, children: [..tiles]),
                Row(w_full, gap: 10.0, children: [..row2]),
            ],
        )
    );
    let start = ui!(arena, t =>
        Button("Try it free", size: ControlSize::Sm, variant: ButtonVariant::Primary)
    );
    let kids = vec![
        eyebrow(arena, t, "Support, rebuilt"),
        ui!(arena, t =>
            Text("Answer faster without hiring faster", color: c.text, size: 28.0, weight: Bold)
        ),
        ui!(arena, t =>
            Text(
                "Four building blocks that turn a busy inbox into a calm queue. Click one to learn more.",
                color: c.text_muted,
                size: 14.0,
            )
        ),
        start,
    ];
    let left = copy_col(arena, kids, false);
    let top = nav(arena, t, "Helpwise", IconKind::Sparkles);
    vec![top, split(arena, narrow, left, grid)]
}
