//! Views for the DragDrop docs page.

use super::drag_drop_demo::*;
use crate::demo_msg::{DndMsg, dnd_msg, dnd_numeric};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, DragAxis, DragFeedback, DragPlaceholder, DragTarget,
    Draggable, DropPosition, DropState, DropZoneVariant, ProgressBar, Switch, drop_indicator,
    drop_position,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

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
    let badge = Badge::new(tag).tone(card_tone(tag)).build(arena, theme);
    div()
        .col()
        .w_full()
        .gap(6.0)
        .p(10.0)
        .rounded(theme.radius.md)
        .bg(c.surface)
        .border(1.0, c.border)
        .child(text_medium(arena, title, c.text, 12.5))
        .child(badge)
        .build(arena)
}

/// Kanban-style board: cards move between columns; "Done" rejects blocked cards.
pub(crate) fn board(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let dragged = arena
        .active_drag()
        .and_then(|s| dnd_numeric(s.source).checked_sub(ACT_DND_CARD))
        .and_then(|i| usize::try_from(i).ok())
        .filter(|i| *i < CARDS.len());
    let mut cols = Vec::new();
    for (ci, name) in COLUMNS.iter().enumerate() {
        let ids = d.board[ci].clone();
        let zone = DragTarget::new(dnd_msg(DndMsg::Col(ci)), move |arena, theme, state| {
            let c = &theme.colors;
            let mut items = vec![
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .child(text_semibold(arena, *name, c.text, 12.5))
                    .child(text_mono(
                        arena,
                        format!("{}", ids.len()),
                        c.text_muted,
                        11.0,
                    ))
                    .build(arena),
            ];
            for &id in &ids {
                items.push(
                    Draggable::new(dnd_msg(DndMsg::Card(id)), move |a, t| board_card(a, t, id))
                        .feedback_variant(DragFeedback::Tilt)
                        .placeholder(DragPlaceholder::Outline)
                        .build(arena, theme),
                );
            }
            // Preview of where the card lands, or why it can't.
            match (state, dragged) {
                (DropState::Hover, Some(id)) if !ids.contains(&id) => items.push(
                    div()
                        .w_full()
                        .p(10.0)
                        .rounded(theme.radius.md)
                        .border_dashed(1.0, c.accent, 5.0, 3.0)
                        .child(text(
                            arena,
                            format!("Drop \"{}\" here", CARDS[id].0),
                            c.accent,
                            12.0,
                        ))
                        .build(arena),
                ),
                (DropState::Reject, _) => {
                    items.push(text(arena, "Blocked cards can't be done", c.danger, 11.5));
                }
                _ => {}
            }
            div()
                .col()
                .w_full()
                .gap(8.0)
                .p(10.0)
                .children(items)
                .build(arena)
        })
        .accepts(move |src| {
            dnd_numeric(src)
                .checked_sub(ACT_DND_CARD)
                .and_then(|i| usize::try_from(i).ok())
                .is_some_and(|i| i < CARDS.len() && (ci != 2 || !card_blocked(i)))
        })
        .variant(DropZoneVariant::Fill)
        .grow()
        .build(arena, theme);
        cols.push(div().col().w(200.0).min_h(260.0).child(zone).build(arena));
    }
    div()
        .col()
        .gap(10.0)
        .child(
            div()
                .row()
                .gap(12.0)
                .items_start()
                .children(cols)
                .build(arena),
        )
        .child(text_mono(arena, d.status.as_str(), c.text_muted, 11.0))
        .build(arena)
}

/// Vertical sortable list with an insertion indicator.
pub(crate) fn sortable(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let live = arena
        .active_drag()
        .filter(|s| (ACT_DND_ROW..ACT_DND_ROW_SLOT).contains(&dnd_numeric(s.source)));
    let mut rows = Vec::new();
    for (pos, &id) in d.list.iter().enumerate() {
        let slot = ACT_DND_ROW_SLOT + id as u64;
        let mark = live
            .filter(|s| {
                s.target.map(dnd_numeric) == Some(slot)
                    && dnd_numeric(s.source) != ACT_DND_ROW + id as u64
            })
            .and_then(|s| drop_position(&s, DragAxis::Vertical));
        if mark == Some(DropPosition::Before) {
            rows.push(drop_indicator(arena, theme, DragAxis::Vertical));
        }
        let item = Draggable::new(dnd_msg(DndMsg::Row(id)), move |a, t| {
            let c = &t.colors;
            div()
                .row()
                .w(300.0)
                .items_center()
                .gap(10.0)
                .px(12.0)
                .py(9.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .child(text_mono(a, "::", c.text_muted, 12.0))
                .child(text_mono(a, format!("{}", pos + 1), c.text_muted, 11.0))
                .child(text_medium(a, ROWS[id], c.text, 12.5))
                .build(a)
        })
        .axis(DragAxis::Vertical)
        .feedback_variant(DragFeedback::Lift)
        .placeholder(DragPlaceholder::Ghost)
        .build(arena, theme);
        rows.push(
            DragTarget::new(dnd_msg(DndMsg::RowSlot(id)), move |_, _, _| item)
                .variant(DropZoneVariant::Bare)
                .build(arena, theme),
        );
        if mark == Some(DropPosition::After) {
            rows.push(drop_indicator(arena, theme, DragAxis::Vertical));
        }
    }
    div()
        .col()
        .gap(6.0)
        .children(rows)
        .child(text_mono(
            arena,
            "Drag the rows; the accent bar shows where it lands",
            c.text_muted,
            11.0,
        ))
        .build(arena)
}

fn widget(arena: &mut UiArena, theme: &EayTheme, kind: usize) -> NodeId {
    match kind {
        0 => Button::new("Get started").build(arena, theme),
        1 => Badge::new("New").tone(BadgeTone::Info).build(arena, theme),
        2 => Switch::new("Notifications", true).build(arena, theme),
        _ => div()
            .w(140.0)
            .child(ProgressBar::new(140.0, 0.6).build(arena, theme))
            .build(arena),
    }
}

/// Palette chips that turn into real widgets while dragged onto a canvas.
pub(crate) fn palette_canvas(arena: &mut UiArena, theme: &EayTheme, d: &DragDropDemo) -> NodeId {
    let c = &theme.colors;
    let mut chips = Vec::new();
    for (kind, name) in PALETTE.iter().enumerate() {
        chips.push(
            Draggable::new(dnd_msg(DndMsg::Pal(kind)), move |a, t| {
                let c = &t.colors;
                div()
                    .px(10.0)
                    .py(6.0)
                    .rounded(t.radius.full)
                    .bg(c.hover)
                    .border(1.0, c.border)
                    .child(text_medium(a, *name, c.text, 12.0))
                    .build(a)
            })
            .feedback(move |a, t| widget(a, t, kind))
            .placeholder(DragPlaceholder::Keep)
            .build(arena, theme),
        );
    }
    let placed = d.placed.clone();
    let canvas = DragTarget::new(dnd_msg(DndMsg::Canvas), move |arena, theme, state| {
        let c = &theme.colors;
        let mut layers = Vec::new();
        for &(id, kind, x, y) in &placed {
            let w = Draggable::new(dnd_msg(DndMsg::Placed(id)), move |a, t| widget(a, t, kind))
                .feedback_variant(DragFeedback::Lift)
                .placeholder(DragPlaceholder::Ghost)
                .build(arena, theme);
            layers.push(
                div()
                    .absolute()
                    .inset(Some(y), None, None, Some(x))
                    .child(w)
                    .build(arena),
            );
        }
        if placed.is_empty() || state == DropState::Hover {
            let hint = if state == DropState::Hover {
                "Release to place it here"
            } else {
                "Drop widgets here"
            };
            layers.push(
                div()
                    .absolute()
                    .inset(None, Some(10.0), Some(8.0), None)
                    .child(text_mono(arena, hint, c.text_muted, 11.0))
                    .build(arena),
            );
        }
        div()
            .w(CANVAS.0)
            .h(CANVAS.1)
            .clip()
            .children(layers)
            .build(arena)
    })
    .accepts(|src| (ACT_DND_PAL..ACT_DND_PLACED + 16).contains(&dnd_numeric(src)))
    .build(arena, theme);
    let trash = DragTarget::new(dnd_msg(DndMsg::Trash), |arena, theme, state| {
        let c = &theme.colors;
        let col = if state == DropState::Hover {
            c.danger
        } else {
            c.text_muted
        };
        div()
            .w(CANVAS.0)
            .py(10.0)
            .row()
            .justify_center()
            .child(text_medium(
                arena,
                "Drag a placed widget here to delete it",
                col,
                12.0,
            ))
            .build(arena)
    })
    .accepts(|src| (ACT_DND_PLACED..ACT_DND_PLACED + 16).contains(&dnd_numeric(src)))
    .style(eayui_components::DragDropStyle {
        accent: Some(theme.colors.danger),
        radius: None,
    })
    .build(arena, theme);
    div()
        .col()
        .gap(10.0)
        .child(div().row().gap(8.0).children(chips).build(arena))
        .child(canvas)
        .child(trash)
        .child(text_mono(arena, d.status.as_str(), c.text_muted, 11.0))
        .build(arena)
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
    let mut chips = Vec::new();
    for (i, (fb, ph, label)) in looks.into_iter().enumerate() {
        chips.push(
            Draggable::new(dnd_msg(DndMsg::Fb(i)), move |a, t| {
                Button::new(label)
                    .variant(ButtonVariant::Secondary)
                    .build(a, t)
            })
            .feedback_variant(fb)
            .placeholder(ph)
            .build(arena, theme),
        );
    }
    let zones = [
        (DropZoneVariant::Outline, "Outline"),
        (DropZoneVariant::Fill, "Fill"),
        (DropZoneVariant::Glow, "Glow"),
        (DropZoneVariant::Bare, "Bare"),
    ];
    let mut targets = Vec::new();
    for (i, (variant, name)) in zones.into_iter().enumerate() {
        let hits = d.zone_hits[i];
        targets.push(
            DragTarget::new(dnd_msg(DndMsg::Zone(i)), move |arena, theme, state| {
                let c = &theme.colors;
                let label = match state {
                    DropState::Hover => "Release!".to_string(),
                    DropState::Armed => "Ready".to_string(),
                    _ => format!("{name} · {hits}"),
                };
                let mut b = div()
                    .w(118.0)
                    .h(72.0)
                    .col()
                    .items_center()
                    .justify_center()
                    .gap(4.0);
                if variant == DropZoneVariant::Bare && state == DropState::Hover {
                    b = b.bg(c.accent).rounded(theme.radius.md);
                }
                let fg = if variant == DropZoneVariant::Bare && state == DropState::Hover {
                    c.on_accent
                } else {
                    c.text
                };
                b.child(text_semibold(arena, label, fg, 12.5))
                    .child(text_mono(arena, name, c.text_muted, 10.5))
                    .build(arena)
            })
            .variant(variant)
            .accepts(|src| (ACT_DND_FB..ACT_DND_FB + 4).contains(&dnd_numeric(src)))
            .build(arena, theme),
        );
    }
    div()
        .col()
        .gap(14.0)
        .child(div().row().gap(8.0).children(chips).build(arena))
        .child(div().row().gap(12.0).children(targets).build(arena))
        .child(text_mono(
            arena,
            "Counters show drops per zone",
            c.text_muted,
            11.0,
        ))
        .build(arena)
}
