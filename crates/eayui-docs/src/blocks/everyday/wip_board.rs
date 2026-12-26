//! A board whose columns take only so many cards.

use super::super::navbar::put;
use super::*;
use eayui_components::{DragTarget, Draggable, DropState, DropZoneVariant, ui};

pub(super) const FAMILY: Family = &[(
    entry(
        (
            422,
            "kanban-column-limits",
            "Column Limits",
            "Board That Says When It Is Full",
        ),
        (BlockCategory::Kanban, "Boards"),
        "Two things at a time, and the column holds you to it.",
        "Drag a card, or use its arrows. A column at its limit turns red and gives the card back, so something has to be finished before something new is started. Cards keep the order they came in.",
        &["draggable", "drag-target", "avatar", "button"],
    ),
    board,
)];

/// Name, and the most cards at once if there is a limit.
const COLUMNS: [(&str, Option<usize>); 4] = [
    ("To do", None),
    ("Making", Some(2)),
    ("Checking", Some(1)),
    ("Done", None),
];
/// What, who, which of the chart colours, and the column it starts in.
const CARDS: [(&str, &str, usize, usize); 7] = [
    ("Glaze for the moss shade", "Nora Lind", 1, 0),
    ("Photos of the night lamp", "Ben Adeyemi", 3, 0),
    ("New packing for Japan", "Aiko Sato", 2, 0),
    ("Cable in two lengths", "Tomas Reyes", 0, 1),
    ("Text for the spring letter", "Aiko Sato", 4, 1),
    ("Test the dimmer at 110 V", "Ben Adeyemi", 0, 2),
    ("Price list for shops", "Nora Lind", 2, 3),
];

/// Whether `column` takes one more card when it holds `count`.
fn has_room(column: usize, count: usize) -> bool {
    COLUMNS[column].1.is_none_or(|most| count < most)
}

fn board(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    // Slots: 0..=6 the columns of the cards, 7..=13 when they got there, 14 the moves so far,
    // 15 what an arrow asked for, 16..=22 the cards as drag sources, 24..=27 the columns.
    let source = |k: usize| key(cx.i, 16 + k as u64);
    let target = |k: usize| key(cx.i, 24 + k as u64);
    let mut places: [usize; 7] =
        std::array::from_fn(|k| pick(arena, cx.i, k as u64, COLUMNS.len(), CARDS[k].3));
    let count = |places: &[usize; 7], col: usize| places.iter().filter(|p| **p == col).count();
    let dropped = (0..CARDS.len()).find_map(|k| {
        let drop = arena.released_drag(source(k)).filter(|d| d.is_dragging())?;
        let col = (0..COLUMNS.len()).find(|col| drop.target == Some(target(*col)))?;
        Some((k, col))
    });
    let pressed = asked(arena, cx.i, 15, CARDS.len() * COLUMNS.len())
        .map(|v| (v / COLUMNS.len(), v % COLUMNS.len()));
    if let Some((k, col)) = dropped.or(pressed)
        && places[k] != col
        && has_room(col, count(&places, col))
    {
        places[k] = col;
        put(arena, cx.i, k as u64, col);
        let moves = pick(arena, cx.i, 14, 10_000, 0) + 1;
        put(arena, cx.i, 14, moves);
        put(arena, cx.i, 7 + k as u64, moves);
    }
    let stamps: [usize; 7] = std::array::from_fn(|k| pick(arena, cx.i, 7 + k as u64, 10_001, 0));

    let narrow = cx.narrow();
    let mut columns = Vec::new();
    for (col, (name, most)) in COLUMNS.iter().enumerate() {
        let mut inside: Vec<usize> = (0..CARDS.len()).filter(|k| places[*k] == col).collect();
        inside.sort_by_key(|k| (stamps[*k], *k));
        let n = inside.len();
        let mut cards = Vec::new();
        for &k in &inside {
            let act = |to: Option<usize>| {
                let to = to.filter(|to| *to < COLUMNS.len())?;
                let free = has_room(to, count(&places, to));
                Some((
                    COLUMNS[to].0,
                    free,
                    super::super::navbar::ask(cx.i, 15, k * COLUMNS.len() + to),
                ))
            };
            let ways = [act(col.checked_sub(1)), act(Some(col + 1))];
            cards.push(
                Draggable::new(Action::from_id(source(k)), move |arena, t| {
                    face(arena, t, k, ways)
                })
                .build(arena, t),
            );
        }
        // A card may always go back to where it came from.
        let takes = |id: u64| has_room(col, n) || inside.iter().any(|k| source(*k) == id);
        let full = !has_room(col, n);
        let head = match most {
            Some(most) => format!("{n} of {most}"),
            None => n.to_string(),
        };
        let zone = DragTarget::new(Action::from_id(target(col)), |arena, t, state| {
            let refused = state == DropState::Reject;
            ui!(arena, t =>
                Column(
                    w_full,
                    min_h: if narrow { 64.0 } else { 356.0 },
                    p: 10.0,
                    gap: 8.0,
                    children: [
                        Row(
                            w_full,
                            h: 22.0,
                            items_center,
                            justify_between,
                            gap: 8.0,
                            px: 4.0,
                            children: [
                                Text(*name, color: c.text, size: 13.0, weight: SemiBold, no_wrap),
                                Text(
                                    if refused { "Finish one first".to_string() } else { head },
                                    color: if refused {
                                        c.danger
                                    } else if full {
                                        c.warning
                                    } else {
                                        c.text_muted
                                    },
                                    size: 12.0,
                                    weight: Medium,
                                    no_wrap,
                                ),
                            ],
                        ),
                        ..cards,
                        if n == 0 {
                            Text("Nothing here", color: c.text_muted, size: 12.0)
                        }
                    ],
                )
            )
        })
        .accepts(takes)
        .variant(DropZoneVariant::Fill)
        .build(arena, t);
        columns.push(ui!(arena, t =>
            Column(w_full, shrink: 1.0, min_w: 0.0, child: zone)
        ));
    }
    let title = heading(
        arena,
        t,
        "The workshop this week",
        "Two things are made at once, and one is checked. Drag a card or use its arrows.",
        20.0,
    );
    let all = if narrow {
        ui!(arena, t => Column(w_full, gap: 10.0, children: [..columns]))
    } else {
        ui!(arena, t => Row(w_full, gap: 10.0, children: [..columns]))
    };
    page(arena, cx, vec![title, all])
}

/// Where an arrow leads, whether there is room, and what it does.
type Way = Option<(&'static str, bool, Action)>;

fn face(arena: &mut UiArena, t: &EayTheme, k: usize, ways: [Way; 2]) -> NodeId {
    let c = &t.colors;
    let (what, who, color, _) = CARDS[k];
    let icons = [IconKind::ChevronLeft, IconKind::ChevronRight];
    let mut arrows = Vec::new();
    for (icon, way) in icons.into_iter().zip(ways) {
        let Some((to, free, action)) = way else {
            continue;
        };
        arrows.push(ui!(arena, t =>
            Button(
                "",
                a11y_label: format!("{what}: to {to}"),
                leading_icon: icon,
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: !free,
                on_click: action,
            )
        ));
    }
    ui!(arena, t =>
        Column(
            w_full,
            p: 11.0,
            gap: 10.0,
            rounded: t.radius.md,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Container(w: 26.0, h: 4.0, rounded: 2.0, bg: c.chart[color]),
                Text(what, color: c.text, size: 13.0, weight: Medium),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Avatar(who, custom_size: 24.0),
                        Row(gap: 2.0, children: [..arrows]),
                    ],
                ),
            ],
        )
    )
}
