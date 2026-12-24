//! Views for the DragDrop docs page.

use super::drag_drop_demo::*;
use crate::demo_msg::{DndMsg, dnd_msg, dnd_numeric};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, DragAxis, DragFeedback, DragPlaceholder, DragTarget,
    Draggable, DropPosition, DropState, DropZoneVariant, ProgressBar, Switch, drop_indicator,
    drop_position, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

fn card_tone(tag: &str) -> BadgeTone {
    match tag {
        "Core" => BadgeTone::Info,
        "Blocked" => BadgeTone::Danger,
        "Docs" => BadgeTone::Success,
        _ => BadgeTone::Warning,
    }
}

fn board_card(arena: &mut UiArena, theme: &EayTheme, id: usize) -> NodeId {
    let c = &theme.colors;
    let (title, tag) = CARDS[id];
    ui!(arena, theme =>
        Column(
            w_full,
            gap: 6.0,
            p: 10.0,
            rounded: theme.radius.md,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Text(title, color: c.text, size: 12.5, weight: Medium),
                Badge(tag, tone: card_tone(tag)),
            ],
        )
    )
}

/// Kanban-style board: cards move between columns; "Done" rejects blocked cards.
pub(crate) fn board(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let dragged = arena
        .active_drag()
        .and_then(|s| dnd_numeric(s.source).checked_sub(ACT_DND_CARD))
        .and_then(|i| usize::try_from(i).ok())
        .filter(|i| *i < CARDS.len());
    ui!(arena, theme =>
        Column(
            gap: 10.0,
            children: [
                Row(
                    gap: 12.0,
                    items_start,
                    children: [
                        for (ci, name) in COLUMNS.iter().enumerate() {
                            let ids = d.board[ci].clone();
                            let zone = ui!(arena, theme =>
                                DragTarget(
                                    dnd_msg(DndMsg::Col(ci)),
                                    move |arena, theme, state| {
                                        let c = &theme.colors;
                                        let mut items = vec![ui!(arena, theme =>
                                            Row(
                                                w_full,
                                                justify_between,
                                                children: [
                                                    Text(
                                                        *name,
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Text(
                                                        format!("{}", ids.len()),
                                                        color: c.text_muted,
                                                        size: 11.0,
                                                        family: Mono,
                                                    ),
                                                ],
                                            )
                                        )];
                                        for &id in &ids {
                                            items.push(ui!(arena, theme =>
                                                Draggable(
                                                    dnd_msg(DndMsg::Card(id)),
                                                    move |a, t| board_card(a, t, id),
                                                    feedback_variant: DragFeedback::Tilt,
                                                    placeholder: DragPlaceholder::Outline,
                                                )
                                            ));
                                        }
                                        // Preview of where the card lands, or why it can't.
                                        match (state, dragged) {
                                            (DropState::Hover, Some(id)) if !ids.contains(&id) => {
                                                items.push(ui!(arena, theme =>
                                                    Container(
                                                        w_full,
                                                        p: 10.0,
                                                        rounded: theme.radius.md,
                                                        border_dashed: (1.0, c.accent, 5.0, 3.0),
                                                        child: Text(
                                                            format!("Drop \"{}\" here", CARDS[id].0),
                                                            color: c.accent,
                                                            size: 12.0,
                                                        ),
                                                    )
                                                ));
                                            }
                                            (DropState::Reject, _) => {
                                                items.push(ui!(arena, theme =>
                                                    Text(
                                                        "Blocked cards can't be done",
                                                        color: c.danger,
                                                        size: 11.5,
                                                    )
                                                ));
                                            }
                                            _ => {}
                                        }
                                        ui!(arena, theme =>
                                            Column(w_full, gap: 8.0, p: 10.0, children: [..items])
                                        )
                                    },
                                    accepts: move |src| {
                                        dnd_numeric(src)
                                            .checked_sub(ACT_DND_CARD)
                                            .and_then(|i| usize::try_from(i).ok())
                                            .is_some_and(|i| {
                                                i < CARDS.len() && (ci != 2 || !card_blocked(i))
                                            })
                                    },
                                    variant: DropZoneVariant::Fill,
                                    grow,
                                )
                            );
                            Column(w: 200.0, min_h: 260.0, child: zone)
                        }
                    ],
                ),
                Text(d.status.as_str(), color: c.text_muted, size: 11.0, family: Mono),
            ],
        )
    )
}

/// Vertical sortable list with an insertion indicator.
pub(crate) fn sortable(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let live = arena
        .active_drag()
        .filter(|s| (ACT_DND_ROW..ACT_DND_ROW_SLOT).contains(&dnd_numeric(s.source)));
    ui!(arena, theme =>
        Column(
            gap: 6.0,
            children: [
                for (pos, &id) in d.list.iter().enumerate() {
                    let slot = ACT_DND_ROW_SLOT + id as u64;
                    let mark = live
                        .filter(|s| {
                            s.target.map(dnd_numeric) == Some(slot)
                                && dnd_numeric(s.source) != ACT_DND_ROW + id as u64
                        })
                        .and_then(|s| drop_position(&s, DragAxis::Vertical));
                    if mark == Some(DropPosition::Before) {
                        drop_indicator(arena, theme, DragAxis::Vertical)
                    }
                    let item = ui!(arena, theme =>
                        Draggable(
                            dnd_msg(DndMsg::Row(id)),
                            move |arena, t| {
                                let c = &t.colors;
                                ui!(arena, theme =>
                                    Row(
                                        w: 300.0,
                                        items_center,
                                        gap: 10.0,
                                        px: 12.0,
                                        py: 9.0,
                                        rounded: t.radius.md,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        children: [
                                            Text(
                                                "::",
                                                color: c.text_muted,
                                                size: 12.0,
                                                family: Mono,
                                            ),
                                            Text(
                                                format!("{}", pos + 1),
                                                color: c.text_muted,
                                                size: 11.0,
                                                family: Mono,
                                            ),
                                            Text(
                                                ROWS[id],
                                                color: c.text,
                                                size: 12.5,
                                                weight: Medium,
                                            ),
                                        ],
                                    )
                                )
                            },
                            axis: DragAxis::Vertical,
                            feedback_variant: DragFeedback::Lift,
                            placeholder: DragPlaceholder::Ghost,
                        )
                    );
                    DragTarget(
                        dnd_msg(DndMsg::RowSlot(id)),
                        move |_, _, _| item,
                        variant: DropZoneVariant::Bare,
                    ),
                    if mark == Some(DropPosition::After) {
                        drop_indicator(arena, theme, DragAxis::Vertical)
                    }
                }
                Text(
                    "Drag the rows; the accent bar shows where it lands",
                    color: c.text_muted,
                    size: 11.0,
                    family: Mono,
                ),
            ],
        )
    )
}

fn widget(arena: &mut UiArena, theme: &EayTheme, kind: usize) -> NodeId {
    match kind {
        0 => ui!(arena, theme => Button("Get started")),
        1 => ui!(arena, theme => Badge("New", tone: BadgeTone::Info)),
        2 => ui!(arena, theme => Switch("Notifications", true)),
        _ => ui!(arena, theme => Container(w: 140.0, child: ProgressBar(140.0, 0.6))),
    }
}

/// Palette chips that turn into real widgets while dragged onto a canvas.
pub(crate) fn palette_canvas(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let placed = d.placed.clone();
    ui!(arena, theme =>
        Column(
            gap: 10.0,
            children: [
                Row(
                    gap: 8.0,
                    children: [
                        for (kind, name) in PALETTE.iter().enumerate() {
                            Draggable(
                                dnd_msg(DndMsg::Pal(kind)),
                                move |arena, t| {
                                    let c = &t.colors;
                                    ui!(arena, theme =>
                                        Container(
                                            px: 10.0,
                                            py: 6.0,
                                            rounded: t.radius.full,
                                            bg: c.hover,
                                            border: (1.0, c.border),
                                            child: Text(
                                                *name,
                                                color: c.text,
                                                size: 12.0,
                                                weight: Medium,
                                            ),
                                        )
                                    )
                                },
                                feedback: move |a, t| widget(a, t, kind),
                                placeholder: DragPlaceholder::Keep,
                            )
                        }
                    ],
                ),
                DragTarget(
                    dnd_msg(DndMsg::Canvas),
                    move |arena, theme, state| {
                        let c = &theme.colors;
                        let mut layers = Vec::new();
                        for &(id, kind, x, y) in &placed {
                            let w = ui!(arena, theme =>
                                Draggable(
                                    dnd_msg(DndMsg::Placed(id)),
                                    move |a, t| widget(a, t, kind),
                                    feedback_variant: DragFeedback::Lift,
                                    placeholder: DragPlaceholder::Ghost,
                                )
                            );
                            layers.push(ui!(arena, theme =>
                                Container(
                                    absolute,
                                    inset: (Some(y), None, None, Some(x)),
                                    child: w,
                                )
                            ));
                        }
                        if placed.is_empty() || state == DropState::Hover {
                            let hint = if state == DropState::Hover {
                                "Release to place it here"
                            } else {
                                "Drop widgets here"
                            };
                            layers.push(ui!(arena, theme =>
                                Container(
                                    absolute,
                                    inset: (None, Some(10.0), Some(8.0), None),
                                    child: Text(
                                        hint,
                                        color: c.text_muted,
                                        size: 11.0,
                                        family: Mono,
                                    ),
                                )
                            ));
                        }
                        ui!(arena, theme =>
                            Container(w: CANVAS.0, h: CANVAS.1, clip, children: [..layers])
                        )
                    },
                    accepts: |src| (ACT_DND_PAL..ACT_DND_PLACED + 16).contains(&dnd_numeric(src)),
                ),
                DragTarget(
                    dnd_msg(DndMsg::Trash),
                    |arena, theme, state| {
                        let c = &theme.colors;
                        let col = if state == DropState::Hover {
                            c.danger
                        } else {
                            c.text_muted
                        };
                        ui!(arena, theme =>
                            Row(
                                w: CANVAS.0,
                                py: 10.0,
                                justify_center,
                                child: Text(
                                    "Drag a placed widget here to delete it",
                                    color: col,
                                    size: 12.0,
                                    weight: Medium,
                                ),
                            )
                        )
                    },
                    accepts: |src| (ACT_DND_PLACED..ACT_DND_PLACED + 16).contains(&dnd_numeric(src)),
                    style: eayui_components::DragDropStyle {
                        accent: Some(theme.colors.danger),
                        radius: None,
                    },
                ),
                Text(d.status.as_str(), color: c.text_muted, size: 11.0, family: Mono),
            ],
        )
    )
}

/// The four feedback looks dragged onto the four zone variants.
pub(crate) fn variants(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let looks = [
        (DragFeedback::Lift, DragPlaceholder::Ghost, "Lift · Ghost"),
        (
            DragFeedback::Tilt,
            DragPlaceholder::Outline,
            "Tilt · Outline",
        ),
        (
            DragFeedback::Ghost,
            DragPlaceholder::Hidden,
            "Ghost · Hidden",
        ),
        (DragFeedback::Plain, DragPlaceholder::Keep, "Plain · Keep"),
    ];
    let zones = [
        (DropZoneVariant::Outline, "Outline"),
        (DropZoneVariant::Fill, "Fill"),
        (DropZoneVariant::Glow, "Glow"),
        (DropZoneVariant::Bare, "Bare"),
    ];
    ui!(arena, theme =>
        Column(
            gap: 14.0,
            children: [
                Row(
                    gap: 8.0,
                    children: [
                        for (i, (fb, ph, label)) in looks.into_iter().enumerate() {
                            Draggable(
                                dnd_msg(DndMsg::Fb(i)),
                                move |arena, t| {
                                    Button::new(label)
                                        .variant(ButtonVariant::Secondary)
                                        .build(arena, t)
                                },
                                feedback_variant: fb,
                                placeholder: ph,
                            )
                        }
                    ],
                ),
                Row(
                    gap: 12.0,
                    children: [
                        for (i, (variant, name)) in zones.into_iter().enumerate() {
                            let hits = d.zone_hits[i];
                            DragTarget(
                                dnd_msg(DndMsg::Zone(i)),
                                move |arena, theme, state| {
                                    let c = &theme.colors;
                                    let label = match state {
                                        DropState::Hover => "Release!".to_string(),
                                        DropState::Armed => "Ready".to_string(),
                                        _ => format!("{name} · {hits}"),
                                    };
                                    let fg = if variant == DropZoneVariant::Bare
                                        && state == DropState::Hover
                                    {
                                        c.on_accent
                                    } else {
                                        c.text
                                    };
                                    ui!(arena, theme =>
                                        Column(
                                            w: 118.0,
                                            h: 72.0,
                                            items_center,
                                            justify_center,
                                            gap: 4.0,
                                            if variant == DropZoneVariant::Bare
                                                && state == DropState::Hover
                                            {
                                                bg: c.accent,
                                                rounded: theme.radius.md,
                                            },
                                            children: [
                                                Text(
                                                    label,
                                                    color: fg,
                                                    size: 12.5,
                                                    weight: SemiBold,
                                                ),
                                                Text(
                                                    name,
                                                    color: c.text_muted,
                                                    size: 10.5,
                                                    family: Mono,
                                                ),
                                            ],
                                        )
                                    )
                                },
                                variant: variant,
                                accepts: |src| (ACT_DND_FB..ACT_DND_FB + 4).contains(&dnd_numeric(src)),
                            )
                        }
                    ],
                ),
                Text("Counters show drops per zone", color: c.text_muted, size: 11.0, family: Mono),
            ],
        )
    )
}
