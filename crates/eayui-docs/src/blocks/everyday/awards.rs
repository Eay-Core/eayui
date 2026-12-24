//! Awards: a shelf of medals, and a vote for the next one.

use super::*;
use eayui_components::ui;
use eayui_core::Canvas;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (366, "awards-shelf", "Medal Shelf", "Medal Shelf"),
            (BlockCategory::Awards, "Shelves"),
            "Six medals, and the story behind the one you pick up.",
            "The medals are drawn, each from two colours and an icon. The chosen one is shown large.",
            &["canvas", "badge"],
        ),
        shelf,
    ),
    (
        entry(
            (
                367,
                "awards-vote",
                "Public Vote",
                "Public Vote with Live Shares",
            ),
            (BlockCategory::Awards, "Votes"),
            "Four finalists and one vote, which can still move.",
            "The shares are counted from the votes, yours included. Tap your choice again to take it back.",
            &["badge", "button"],
        ),
        vote,
    ),
];

/// A medal of `side` with two ribbons: metal colour, ribbon colour and the icon on it.
fn medal(
    arena: &mut UiArena,
    t: &EayTheme,
    (metal, ribbon, icon): (Rgba, Rgba, IconKind),
    side: f32,
) -> NodeId {
    use std::f32::consts::TAU;
    let u = side / 100.0;
    let dark = metal.lerp(Rgba::hex(0x20160A), 0.45);
    let pale = metal.lerp(Rgba::hex(0xFFFFFF), 0.45);
    let (mid, r) = ((50.0 * u, 62.0 * u), 34.0 * u);
    ui!(arena, t =>
        Container(
            w: side,
            h: side,
            shrink_0,
            children: [
                Canvas(
                    side,
                    side,
                    paint: |p| {
                        for (x, tint) in [(24.0, 0.0), (76.0, 0.25)] {
                            let color = ribbon.lerp(Rgba::hex(0x000000), tint);
                            let low = if x < 50.0 { 44.0 } else { 56.0 };
                            p.line((x * u, -6.0 * u), (low * u, 40.0 * u), 17.0 * u, color);
                        }
                        p.arc(mid, r, 0.0, 0.0, TAU, dark);
                        p.arc(mid, r - 2.5 * u, 0.0, 0.0, TAU, metal);
                        // Light from the upper left.
                        p.arc(mid, r - 5.0 * u, r - 8.0 * u, 2.6, 2.4, pale);
                        p.arc(mid, r - 5.0 * u, r - 8.0 * u, 5.8, 1.7, dark);
                    },
                ),
                Row(
                    absolute,
                    inset: (Some(mid.1 - r), None, None, Some(mid.0 - r)),
                    w: r * 2.0,
                    h: r * 2.0,
                    items_center,
                    justify_center,
                    child: Icon(icon, size: 27.0 * u, color: dark.lerp(Rgba::hex(0x000000), 0.3)),
                ),
            ],
        )
    )
}

const GOLD: u32 = 0xE8B23F;
const SILVER: u32 = 0xB9C1CC;
const BRONZE: u32 = 0xC98350;

struct Prize {
    title: &'static str,
    by: &'static str,
    year: &'static str,
    metal: u32,
    ribbon: u32,
    icon: IconKind,
    story: &'static str,
}

const PRIZES: [Prize; 6] = [
    Prize {
        title: "Lamp of the Year",
        by: "Nordic Craft Fair",
        year: "2025",
        metal: GOLD,
        ribbon: 0xC2413B,
        icon: IconKind::Lamp,
        story: "The Bell Lamp won against 212 others. The jury left it switched on all evening.",
    },
    Prize {
        title: "Quiet Packaging",
        by: "Paper Museum Basel",
        year: "2025",
        metal: SILVER,
        ribbon: 0x3B7BC2,
        icon: IconKind::Package,
        story: "For a box with no plastic, no glue and one single fold.",
    },
    Prize {
        title: "Best Repair Shop",
        by: "Readers of Mend",
        year: "2024",
        metal: GOLD,
        ribbon: 0x3E8E5A,
        icon: IconKind::Wrench,
        story: "Tove repaired 640 lamps that year, eleven of them made by somebody else.",
    },
    Prize {
        title: "Good Neighbour",
        by: "Harbour Street",
        year: "2023",
        metal: BRONZE,
        ribbon: 0xD08A2E,
        icon: IconKind::Heart,
        story: "Given by the street itself, for keeping a light on during the long outage.",
    },
    Prize {
        title: "First Glaze",
        by: "Potters' Guild",
        year: "2022",
        metal: SILVER,
        ribbon: 0x7D56B8,
        icon: IconKind::Droplet,
        story: "Moss green, after nineteen tries that all came out brown.",
    },
    Prize {
        title: "New Workshop",
        by: "City of Aarhus",
        year: "2021",
        metal: BRONZE,
        ribbon: 0x2F8F94,
        icon: IconKind::Sprout,
        story: "The first one. It still hangs over the kiln and has gone a little black.",
    },
];

fn shelf(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let now = pick(arena, cx.i, 0, PRIZES.len(), 0);
    let look = |p: &Prize| (Rgba::hex(p.metal), Rgba::hex(p.ribbon), p.icon);

    let p = &PRIZES[now];
    let shown = ui!(arena, t =>
        Column(
            w_full,
            items_center,
            p: 22.0,
            gap: 10.0,
            rounded: t.radius.lg,
            bg_gradient: Gradient::linear_stops(
                180.0,
                &[c.surface.lerp(Rgba::hex(p.ribbon), 0.16), c.surface],
            ),
            border: (1.0, c.border),
            children: [
                medal(arena, t, look(p), 168.0),
                Badge(p.year, tone: BadgeTone::Neutral),
                Text(p.title, color: c.text, size: 21.0, weight: SemiBold),
                Text(p.by, color: c.text_muted, size: 12.0),
                Container(
                    w_full,
                    min_h: 62.0,
                    child: Text(p.story, color: c.text_secondary, size: 13.5),
                ),
            ],
        )
    );

    let side = if cx.narrow() { 74.0 } else { 98.0 };
    let mut boards = Vec::new();
    let all: Vec<usize> = (0..PRIZES.len()).collect();
    for line in all.chunks(3) {
        boards.push(ui!(arena, t =>
            Column(
                w_full,
                children: [
                    Row(
                        w_full,
                        children: [
                            for &k in line {
                                let on = k == now;
                                let up =
                                    arena.animate_spring(key(cx.i, 1 + k as u64), f32::from(on));
                                let color = if on { c.text } else { c.text_muted };
                                Column(
                                    grow: 1.0,
                                    basis_0,
                                    items_center,
                                    gap: 6.0,
                                    pt: 14.0,
                                    pb: 8.0,
                                    cursor: CursorStyle::Pointer,
                                    on_click: set(cx.i, 0, k),
                                    accessible: Accessible::new(AccessRole::Button, PRIZES[k].title)
                                        .selected(on),
                                    children: [
                                        Container(
                                            translate: (0.0, -6.0 * up),
                                            child: medal(arena, t, look(&PRIZES[k]), side),
                                        ),
                                        Text(
                                            PRIZES[k].year,
                                            color: color,
                                            size: 11.5,
                                            weight: Medium,
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    Container(
                        w_full,
                        h: 9.0,
                        rounded: 3.0,
                        bg_gradient: Gradient::linear_stops(180.0, &[c.border_strong, c.elevated]),
                    ),
                ],
            )
        ));
    }
    let title = heading(
        arena,
        t,
        "Things we were given",
        "Six medals in five years, dusted on Fridays",
        21.0,
    );
    let body = split(arena, cx, (vec![shown], 1.0), (boards, 1.35));
    page(arena, cx, vec![title, body])
}

const FINALISTS: [(&str, &str, u32, usize); 4] = [
    ("Paper Moon", "Ines Moreau", 412, 3),
    ("Tide Clock", "Kade Sol", 388, 5),
    ("The Slow Kettle", "Olive Row", 295, 4),
    ("Folding Stool", "Tomas Reyes", 173, 1),
];

fn vote(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // The finalist that has your vote, plus one.
    let mine = pick(arena, cx.i, 0, FINALISTS.len() + 1, 0);
    let votes: Vec<u32> = FINALISTS
        .iter()
        .enumerate()
        .map(|(k, f)| f.2 + u32::from(mine == k + 1))
        .collect();
    let all: u32 = votes.iter().sum();
    let most = votes.iter().max().copied().unwrap_or(0);

    let title = heading(
        arena,
        t,
        "Object of the Year",
        &format!("{all} votes so far, open until Sunday"),
        21.0,
    );
    let mut kids = vec![title];
    for (k, (name, by, _, seed)) in FINALISTS.iter().enumerate() {
        let on = mine == k + 1;
        let share = votes[k] as f32 / all as f32;
        let shown = arena.animate_spring(key(cx.i, 1 + k as u64), share);
        let part = |arena: &mut UiArena, grow: f32, color: Rgba| {
            ui!(arena, t =>
                Container(grow: grow, basis_0, h_full, bg: color)
            )
        };
        let color = if on { c.accent } else { c.border_strong };
        let art = ui!(arena, t =>
            Container(
                w: 52.0,
                shrink_0,
                child: scenery(arena, *seed, 52.0, t.radius.md),
            )
        );
        let percent = format!("{:.1}%", share * 100.0);
        let middle = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                min_w: 0.0,
                gap: 9.0,
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            two_lines(arena, t, name, by),
                            if votes[k] == most {
                                Badge("Leads", tone: BadgeTone::Warning)
                            }
                            Text(percent, color: c.text, size: 14.0, weight: SemiBold),
                        ],
                    ),
                    Row(
                        w_full,
                        h: 6.0,
                        rounded: 3.0,
                        clip,
                        children: [
                            part(arena, shown.clamp(0.0, 1.0), color),
                            part(arena, 1.0 - shown.clamp(0.0, 1.0), c.elevated),
                        ],
                    ),
                ],
            )
        );
        let act = ui!(arena, t =>
            Button(
                if on { "Your vote" } else { "Vote" },
                a11y_label: format!("Vote for {name}"),
                variant: if on { ButtonVariant::Primary } else { ButtonVariant::Outline },
                size: ButtonSize::Sm,
                on_click: set(cx.i, 0, if on { 0 } else { k + 1 }),
            )
        );
        let line = if cx.narrow() {
            ui!(arena, t =>
                Column(
                    w_full,
                    p: 16.0,
                    gap: 12.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Row(w_full, items_center, gap: 12.0, children: [art, middle]),
                        act,
                    ],
                )
            )
        } else {
            // The buttons are equally wide, so that the bars end together.

            ui!(arena, t =>
                Column(
                    w_full,
                    p: 16.0,
                    gap: 0.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Row(
                            w_full,
                            items_center,
                            gap: 14.0,
                            children: [
                                art,
                                middle,
                                Row(w: 84.0, shrink_0, justify_end, child: act),
                            ],
                        ),
                    ],
                )
            )
        };
        kids.push(line);
    }
    let note = match mine {
        0 => "One vote for each person. You can move it until Sunday.".to_string(),
        k => format!(
            "Your vote is with {}. Tap it again to take it back.",
            FINALISTS[k - 1].0
        ),
    };
    kids.push(ui!(arena, t => Text(&note, color: c.text_muted, size: 12.0)));
    page(arena, cx, kids)
}
