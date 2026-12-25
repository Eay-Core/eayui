//! What fills the disk, and what can go.

use super::*;
use eayui_components::{Checkbox, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            412,
            "files-storage",
            "Storage",
            "Storage That Can Be Cleaned",
        ),
        (BlockCategory::Files, "Storage"),
        "One bar for everything, and a list of what nobody needs.",
        "Tick what may go and the button says how much room that makes. The bar shrinks when it is gone, and one tap brings it all back.",
        &["checkbox", "button"],
    ),
    storage,
)];

/// Room in all, in megabytes.
const ROOM: u32 = 50_000;
/// What it is, and the megabytes that always stay.
const KINDS: [(&str, u32); 4] = [
    ("Films", 9_800),
    ("Pictures", 11_200),
    ("Music", 4_300),
    ("Papers", 1_900),
];
/// Name, why it may go, its kind and its megabytes.
const ITEMS: [(&str, &str, usize, u32); 6] = [
    ("Workshop, 9 takes", "Take 10 is the good one", 0, 6_400),
    ("Harbour, raw", "Exported in March", 0, 4_100),
    ("Two hundred blurred ones", "Nothing to see", 1, 1_850),
    ("Pictures you have twice", "One of each stays", 1, 2_300),
    (
        "Podcasts you have heard",
        "The oldest is from 2023",
        2,
        1_200,
    ),
    ("Old invoices", "Older than ten years", 3, 150),
];

fn size(mb: u32) -> String {
    if mb < 1_000 {
        format!("{mb} MB")
    } else {
        format!("{:.1} GB", mb as f32 / 1_000.0)
    }
}

fn storage(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // One bit for each thing that is gone.
    let gone = pick(arena, cx.i, 6, 1 << ITEMS.len(), 0);
    let ticked = [0, 1, 2, 3, 4, 5].map(|k| flag(arena, cx.i, k, k == 0 || k == 3));
    let is_gone = |k: usize| gone & (1 << k) != 0;
    let mut used = KINDS.map(|k| k.1);
    let (mut frees, mut next) = (0, gone);
    for (k, item) in ITEMS.iter().enumerate() {
        if is_gone(k) {
            continue;
        }
        used[item.2] += item.3;
        if ticked[k] {
            frees += item.3;
            next |= 1 << k;
        }
    }
    let sum: u32 = used.iter().sum();
    let colors = [0, 1, 2, 3].map(|k| c.chart[k]);

    let mut parts = Vec::new();
    for (k, mb) in used.iter().enumerate() {
        let share = *mb as f32 / ROOM as f32;
        let share = arena.animate_spring(key(cx.i, 8 + k as u64), share);
        parts.push((share.max(0.0), colors[k]));
    }
    let rest = 1.0 - parts.iter().map(|p| p.0).sum::<f32>();
    parts.push((rest.max(0.0), c.elevated));
    let parts: Vec<_> = parts
        .into_iter()
        .map(|(share, color)| ui!(arena, t => Container(grow: share, basis_0, h_full, bg: color)))
        .collect();
    let mut names = Vec::new();
    for (k, (name, _)) in KINDS.iter().enumerate() {
        names.push(ui!(arena, t =>
            Row(
                items_center,
                gap: 7.0,
                children: [
                    Container(w: 9.0, h: 9.0, rounded: 3.0, bg: colors[k]),
                    Text(*name, color: c.text_secondary, size: 12.5),
                    Text(size(used[k]), color: c.text_muted, size: 12.0, family: Mono, no_wrap),
                ],
            )
        ));
    }
    let title = format!("{} of {} used", size(sum), size(ROOM));
    let top = vec![
        heading(
            arena,
            t,
            &title,
            &format!("{} free", size(ROOM - sum)),
            22.0,
        ),
        ui!(arena, t =>
            Row(w_full, h: 18.0, gap: 2.0, rounded: 9.0, clip, children: [..parts])
        ),
        ui!(arena, t => Row(w_full, wrap, gap: 18.0, children: [..names])),
    ];

    let mut list = vec![ui!(arena, t =>
        Text("What could go", color: c.text, size: 15.0, weight: SemiBold)
    )];
    for (k, (name, why, kind, mb)) in ITEMS.iter().enumerate() {
        if is_gone(k) {
            continue;
        }
        let act = toggle(cx.i, k as u64);
        let kids = vec![
            Checkbox::from_bool(ticked[k]).on_click(act).build(arena, t),
            two_lines(arena, t, name, why),
            ui!(arena, t =>
                Row(
                    items_center,
                    shrink_0,
                    gap: 7.0,
                    children: [
                        Container(w: 7.0, h: 7.0, rounded: 2.0, bg: colors[*kind]),
                        Text(size(*mb), color: c.text_muted, size: 12.0, family: Mono, no_wrap),
                    ],
                )
            ),
        ];
        list.push(choice(arena, t, (name, ticked[k]), kids, act));
    }
    if next == gone && gone + 1 == 1 << ITEMS.len() {
        list.push(ui!(arena, t =>
            Text("Nothing. It is as tidy as it gets.", color: c.text_muted, size: 13.0)
        ));
    }
    let label = if frees > 0 {
        format!("Free up {}", size(frees))
    } else {
        "Tick what may go".to_string()
    };
    list.push(ui!(arena, t =>
        Row(
            w_full,
            wrap,
            gap: 10.0,
            children: [
                Button(
                    label,
                    disabled: frees == 0,
                    leading_icon: IconKind::Trash,
                    on_click: set(cx.i, 6, next),
                ),
                if gone > 0 {
                    Button(
                        "Bring it all back",
                        variant: ButtonVariant::Ghost,
                        on_click: set(cx.i, 6, 0),
                    )
                }
            ],
        )
    ));
    let top = card(arena, cx, top);
    let list = card(arena, cx, list);
    page(arena, cx, vec![top, list])
}
