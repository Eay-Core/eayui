//! Chat: team channels, and voice notes with pictures. The help bubble and the group poll
//! are in [`super::chat_groups`].

use super::*;
use eayui_components::{ChatBubble, ChatRole, ui};
use eayui_core::{BorderSides, auto_toggle_action};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                336,
                "chat-channels",
                "Team Channels",
                "Team Channels with Reactions",
            ),
            (BlockCategory::Chat, "Channels"),
            "Switch channels, react to a message and write one with Enter.",
            "What you type is really sent: each message keeps its own field, and the next one takes the focus.",
            &["text-input", "avatar", "badge"],
        ),
        team,
    ),
    (
        entry(
            (
                337,
                "chat-voice-notes",
                "Voice Notes",
                "Voice Notes and Pictures",
            ),
            (BlockCategory::Chat, "Voice and pictures"),
            "Play a voice note, jump inside it and change its speed.",
            "Tapping a bar of the wave moves the playhead. Play only redraws the screen while it runs.",
            &["chat-message", "avatar", "button"],
        ),
        voice,
    ),
    (
        entry(
            (
                338,
                "chat-help-bubble",
                "Help Bubble",
                "Help Bubble with Quick Answers",
            ),
            (BlockCategory::Chat, "Help widgets"),
            "A bubble in the corner that answers common questions first.",
            "Questions turn into a conversation. A person is one tap away on every answer.",
            &["chat-message", "chips", "floating-action-button"],
        ),
        chat_groups::help,
    ),
    (
        entry(
            (339, "chat-group-poll", "Group Poll", "Group Poll in a Chat"),
            (BlockCategory::Chat, "Groups and polls"),
            "Vote inside the conversation and see the bars move.",
            "The vote can be changed until the poll is closed. Closing it announces the winner in the chat.",
            &["chat-message", "avatar", "button"],
        ),
        chat_groups::poll,
    ),
];

/// Round icon button.
pub(super) fn round(
    arena: &mut UiArena,
    t: &EayTheme,
    (icon, label): (IconKind, &str),
    (fg, bg): (Rgba, Rgba),
    action: Action,
) -> NodeId {
    ui!(arena, t =>
        Row(
            w: 36.0,
            h: 36.0,
            shrink_0,
            items_center,
            justify_center,
            rounded: 18.0,
            bg: bg,
            cursor: CursorStyle::Pointer,
            press_effect: action,
            on_click: action,
            accessible: Accessible::new(AccessRole::Button, label),
            child: Icon(icon, size: 16.0, color: fg),
        )
    )
}

/// The most messages the demo lets you send in one chat.
const MOST: usize = 5;

/// Messages sent so far and the field for the next one. `slot` counts them, and the slots
/// after it hold their texts.
pub(super) fn composer(
    arena: &mut UiArena,
    cx: &Cx,
    slot: u64,
    placeholder: &str,
) -> (Vec<String>, NodeId) {
    let (t, c) = (cx.t, &cx.t.colors);
    let sent = pick(arena, cx.i, slot, MOST + 1, 0);
    let texts = (0..sent)
        .map(|k| typed(arena, cx, slot + 1 + k as u64, ""))
        .collect();
    if sent == MOST {
        return (
            texts,
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text("That is all this demo keeps.", color: c.text_muted, size: 12.0),
                        Button(
                            "Start over",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: set(cx.i, slot, 0),
                        ),
                    ],
                )
            ),
        );
    }
    let next = slot + 1 + sent as u64;
    let draft = typed(arena, cx, next, "");
    let ready = !draft.trim().is_empty();
    let send = Action::from_id(auto_step_action(key(cx.i, slot), 1));
    arena.set_auto_field_submit(key(cx.i, next), true, ready.then(|| send.id()));
    // The field after the one just sent takes over the focus.
    if sent > 0 && arena.is_auto_field_focused(key(cx.i, next - 1)) {
        arena.focus_auto_field(key(cx.i, next));
    }
    (
        texts,
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    TextInput(&draft, placeholder: placeholder, field_id: key(cx.i, next)),
                    if ready {
                        round(arena, t, (IconKind::Send, "Send"), (c.on_accent, c.accent), send)
                    } else {
                        tile(arena, t, IconKind::Send, c.text_muted, 36.0)
                    }
                ],
            )
        ),
    )
}

/// Bubble as wide as its words, on the right for one's own.
pub(super) fn bubble(arena: &mut UiArena, words: ChatBubble, t: &EayTheme, mine: bool) -> NodeId {
    ui!(arena, t =>
        Row(
            w_full,
            if mine { justify_end, pl: 56.0 } else { pr: 56.0 },
            child: words,
        )
    )
}

/// Message with a face, a name and a time.
pub(super) fn said(
    arena: &mut UiArena,
    t: &EayTheme,
    (who, time): (&str, &str),
    words: &str,
    extra: Option<NodeId>,
) -> NodeId {
    let c = &t.colors;
    ui!(arena, t =>
        Row(
            w_full,
            items_start,
            gap: 10.0,
            children: [
                Avatar(who, custom_size: 32.0),
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 5.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Text(who, color: c.text, size: 13.0, weight: Medium),
                                Text(time, color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                            ],
                        ),
                        Text(words, color: c.text_secondary, size: 13.5),
                        ..extra,
                    ],
                ),
            ],
        )
    )
}

type Line = (
    &'static str,
    &'static str,
    &'static str,
    &'static [(&'static str, usize)],
);
/// `(channel, topic, unread, messages)`.
const CHANNELS: [(&str, &str, usize, &[Line]); 3] = [
    (
        "harbour",
        "Plans for the new pier",
        0,
        &[
            (
                "Ilse Brandt",
                "9:12",
                "The tide table is in. We can pour on the 14th.",
                &[("Nice", 4), ("On it", 1)],
            ),
            (
                "Tomas Reyes",
                "9:20",
                "Then the boats have to move by the 12th. I will call them.",
                &[("Thanks", 2)],
            ),
        ],
    ),
    (
        "print-shop",
        "Posters, tickets and signs",
        3,
        &[
            (
                "Sari Wulandari",
                "8:40",
                "Blue came out too dark on the first run.",
                &[("Seen", 3)],
            ),
            (
                "Otto Lind",
                "8:55",
                "There is budget for one more try.",
                &[("Nice", 5)],
            ),
        ],
    ),
    (
        "lunch",
        "The important one",
        1,
        &[(
            "Noor Haddad",
            "11:30",
            "Soup place or noodle place?",
            &[("Soup", 2), ("Noodles", 6)],
        )],
    ),
];

fn team(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = pick(arena, cx.i, 0, CHANNELS.len(), 0);
    let mut rail = Vec::new();
    for (k, (name, _, unread, _)) in CHANNELS.iter().enumerate() {
        if cx.narrow() {
            rail.push(chip(
                arena,
                t,
                &format!("# {name}"),
                k == at,
                set(cx.i, 0, k),
            ));
            continue;
        }
        let color = if k == at { c.text } else { c.text_secondary };
        rail.push(ui!(arena, t =>
            Container(
                w_full,
                px: 10.0,
                py: 8.0,
                rounded: t.radius.md,
                bg: if k == at { c.accent_subtle } else { c.surface.with_alpha(0.0) },
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                accessible: Accessible::new(AccessRole::Button, *name).selected(k == at),
                child: Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Text("#", color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                                Text(*name, color: color, size: 13.0, weight: Medium),
                            ],
                        ),
                        if *unread > 0 && k != at {
                            Badge(&unread.to_string(), tone: BadgeTone::Accent)
                        }
                    ],
                ),
            )
        ));
    }
    let (name, topic, _, lines) = CHANNELS[at];
    let mut thread = vec![
        heading(arena, t, &format!("# {name}"), topic, 16.0),
        rule(arena, t),
    ];
    let mut slot = 3 + at as u64 * 4;
    for (who, time, words, marks) in lines {
        let mut chips = Vec::new();
        for (label, n) in *marks {
            let on = flag(arena, cx.i, slot, false);
            let label = format!("{label} {}", n + usize::from(on));
            chips.push(chip(arena, t, &label, on, toggle(cx.i, slot)));
            slot += 1;
        }
        let chips = ui!(arena, t => Row(wrap, w_full, items_center, gap: 6.0, children: [..chips]));
        thread.push(said(arena, t, (who, time), words, Some(chips)));
    }
    let (mine, input) = composer(arena, cx, 14 + at as u64 * 6, &format!("Write to #{name}"));
    for words in &mine {
        thread.push(said(arena, t, ("You", "now"), words, None));
    }
    thread.push(input);
    let thread = ui!(arena, t =>
        Column(grow: 1.0, basis_0, min_w: 0.0, p: 16.0, gap: 16.0, children: [..thread])
    );
    if cx.narrow() {
        return ui!(arena, t =>
            Column(
                w_full,
                rounded: t.radius.lg,
                border: (1.0, c.border),
                bg: c.canvas,
                clip,
                children: [
                    Container(
                        w_full,
                        p: 12.0,
                        child: Row(wrap, w_full, items_center, gap: 6.0, children: [..rail]),
                    ),
                    Row(w_full, child: thread),
                ],
            )
        );
    }
    ui!(arena, t =>
        Column(
            w_full,
            rounded: t.radius.lg,
            border: (1.0, c.border),
            bg: c.canvas,
            clip,
            children: [
                Row(
                    w_full,
                    min_h: 420.0,
                    children: [
                        Column(
                            w: 200.0,
                            shrink_0,
                            p: 12.0,
                            gap: 2.0,
                            border_sides: BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border),
                            children: [
                                Container(
                                    px: 10.0,
                                    pb: 4.0,
                                    child: Text("Channels", color: c.text_muted, size: 12.0),
                                ),
                                ..rail,
                            ],
                        ),
                        thread,
                    ],
                ),
            ],
        )
    )
}

const BARS: usize = 34;
const NOTE_SECS: f32 = 21.0;

/// The voice note: play button, wave to tap and speed.
fn note(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let playing = flag(arena, cx.i, 0, false);
    let speed = pick(arena, cx.i, 1, 3, 0);
    // A tap on the wave leaves the bar it hit here, plus one.
    let tapped = pick(arena, cx.i, 2, BARS + 1, 0);
    let (at_key, seen_key) = (key(cx.i, 8), key(cx.i, 9));
    let now = arena.elapsed_secs;
    let seen = arena.auto_f32(seen_key, now);
    let mut at = arena.auto_f32(at_key, 0.0);
    if tapped > 0 {
        at = (tapped - 1) as f32 / BARS as f32 * NOTE_SECS;
        arena.auto_state_action(set(cx.i, 2, 0).id());
    }
    if playing {
        at += (now - seen).clamp(0.0, 0.25) * [1.0, 1.5, 2.0][speed];
        if at >= NOTE_SECS {
            at = 0.0;
            arena.auto_state_action(auto_toggle_action(key(cx.i, 0)));
        } else {
            arena.wants_continuous_frame = true;
        }
    }
    arena.set_auto_f32(seen_key, now);
    arena.set_auto_f32(at_key, at);

    let played = at / NOTE_SECS * BARS as f32;
    let (icon, label) = if playing {
        (IconKind::Pause, "Pause")
    } else {
        (IconKind::Play, "Play")
    };
    let speeds = ["1×", "1.5×", "2×"];
    ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 6.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        round(arena, t, (icon, label), (c.on_accent, c.accent), toggle(cx.i, 0)),
                        Row(
                            grow: 1.0,
                            basis_0,
                            min_w: 0.0,
                            children: [
                                for k in 0..BARS {
                                    let x = k as f32;
                                    let h = 6.0
                                        + 20.0 * ((x * 0.9).sin() * (x * 0.37 + 1.0).cos()).abs();
                                    let color = c
                                        .accent
                                        .lerp(c.border_strong, (x - played + 0.5).clamp(0.0, 1.0));
                                    Row(
                                        grow: 1.0,
                                        basis_0,
                                        h: 32.0,
                                        items_center,
                                        justify_center,
                                        cursor: CursorStyle::Pointer,
                                        on_click: set(cx.i, 2, k + 1),
                                        tab_stop: (false,),
                                        child: Container(w: 3.0, h: h, rounded: 1.5, bg: color),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(
                            format!("0:{at:02.0} of 0:{NOTE_SECS:.0}"),
                            color: c.text_muted,
                            size: 11.0,
                            family: Mono,
                            no_wrap,
                        ),
                        Button(
                            speeds[speed],
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: set(cx.i, 1, (speed + 1) % 3),
                        ),
                    ],
                ),
            ],
        )
    )
}

fn voice(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let loved = flag(arena, cx.i, 3, false);
    let (icon, color) = if loved {
        (IconKind::HeartHandshake, c.danger)
    } else {
        (IconKind::Heart, c.text_muted)
    };
    let (mine, input) = composer(arena, cx, 16, "Write back");
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                Row(
                    w_full,
                    items_center,
                    gap: 12.0,
                    children: [
                        Avatar("Greta Falk", custom_size: 38.0),
                        two_lines(arena, t, "Greta Falk", "On the ferry, back at six"),
                        Icon(IconKind::Phone, size: 17.0, color: c.text_muted),
                    ],
                ),
                rule(arena, t),
                bubble(
                    arena,
                    ChatBubble::new("How is the sea today?", ChatRole::User).timestamp("16:02"),
                    t,
                    true,
                ),
                note(arena, cx),
                Row(
                    w_full,
                    items_center,
                    gap: 6.0,
                    children: [
                        for k in 0..2 {
                            Container(
                                grow: 1.0,
                                basis_0,
                                min_w: 0.0,
                                child: scenery(arena, 3 + k * 3, 120.0, t.radius.md),
                            )
                        }
                    ],
                ),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 12.0,
                    children: [
                        Text(
                            if loved { "You love these" } else { "Two pictures from the deck" },
                            color: c.text_muted,
                            size: 12.0,
                        ),
                        round(
                            arena,
                            t,
                            (icon, "Love these pictures"),
                            (
                                color,
                                if loved {
                                    c.danger.with_alpha(0.14)
                                } else {
                                    c.elevated
                                },
                            ),
                            toggle(cx.i, 3),
                        ),
                    ],
                ),
                for words in &mine {
                    bubble(arena, ChatBubble::new(words.as_str(), ChatRole::User), t, true)
                }
                input,
            ],
        )
    );
    over_page(arena, cx, 420.0, card)
}
