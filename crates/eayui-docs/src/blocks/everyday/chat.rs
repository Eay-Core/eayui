//! Chat: team channels, and voice notes with pictures. The help bubble and the group poll
//! are in [`super::chat_groups`].

use super::*;
use eayui_components::{ChatBubble, ChatRole};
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
    let glyph = Icon::new(icon).size(16.0).color(fg).build(arena, t);
    div()
        .row()
        .w(36.0)
        .h(36.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(18.0)
        .bg(bg)
        .cursor(CursorStyle::Pointer)
        .press_effect(action)
        .on_click(action)
        .accessible(Accessible::new(AccessRole::Button, label))
        .child(glyph)
        .build(arena)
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
        let again = button(
            arena,
            t,
            "Start over",
            ButtonVariant::Outline,
            set(cx.i, slot, 0),
        );
        let note = muted(arena, t, "That is all this demo keeps.");
        return (texts, spread(arena, vec![note, again]));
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
    let input = TextInput::new(&draft)
        .placeholder(placeholder)
        .field_id(key(cx.i, next))
        .build(arena, t);
    let button = if ready {
        round(
            arena,
            t,
            (IconKind::Send, "Send"),
            (c.on_accent, c.accent),
            send,
        )
    } else {
        tile(arena, t, IconKind::Send, c.text_muted, 36.0)
    };
    (texts, row(arena, 8.0, vec![input, button]))
}

/// Bubble as wide as its words, on the right for one's own.
pub(super) fn bubble(arena: &mut UiArena, words: ChatBubble, t: &EayTheme, mine: bool) -> NodeId {
    let words = words.build(arena, t);
    let line = div().row().w_full();
    let line = if mine {
        line.justify_end().pl(56.0)
    } else {
        line.pr(56.0)
    };
    line.child(words).build(arena)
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
    let name = text_medium(arena, who, c.text, 13.0);
    let time = mono(arena, t, time);
    let mut kids = vec![
        group(arena, 8.0, vec![name, time]),
        text(arena, words, c.text_secondary, 13.5),
    ];
    kids.extend(extra);
    let face = face(arena, t, who, 32.0);
    let body = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .gap(5.0)
        .children(kids)
        .build(arena);
    div()
        .row()
        .w_full()
        .items_start()
        .gap(10.0)
        .children([face, body])
        .build(arena)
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
        let hash = mono(arena, t, "#");
        let label = text_medium(arena, *name, color, 13.0);
        let mut kids = vec![group(arena, 8.0, vec![hash, label])];
        if *unread > 0 && k != at {
            kids.push(badge(arena, t, &unread.to_string(), BadgeTone::Accent));
        }
        let line = spread(arena, kids);
        rail.push(
            div()
                .w_full()
                .px(10.0)
                .py(8.0)
                .rounded(t.radius.md)
                .bg(if k == at {
                    c.accent_subtle
                } else {
                    c.surface.with_alpha(0.0)
                })
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 0, k))
                .accessible(Accessible::new(AccessRole::Button, *name).selected(k == at))
                .child(line)
                .build(arena),
        );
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
        let chips = wrapped(arena, 6.0, chips);
        thread.push(said(arena, t, (who, time), words, Some(chips)));
    }
    let (mine, input) = composer(arena, cx, 14 + at as u64 * 6, &format!("Write to #{name}"));
    for words in &mine {
        thread.push(said(arena, t, ("You", "now"), words, None));
    }
    thread.push(input);
    let thread = div()
        .col()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .p(16.0)
        .gap(16.0)
        .children(thread)
        .build(arena);
    if cx.narrow() {
        let rail = wrapped(arena, 6.0, rail);
        let rail = div().w_full().p(12.0).child(rail).build(arena);
        let thread = div().row().w_full().child(thread).build(arena);
        return stage(arena, t, vec![rail, thread]);
    }
    let title = muted(arena, t, "Channels");
    let title = div().px(10.0).pb(4.0).child(title).build(arena);
    let rail = div()
        .col()
        .w(200.0)
        .shrink_0()
        .p(12.0)
        .gap(2.0)
        .border_sides(BorderSides::only(0.0, 1.0, 0.0, 0.0, c.border))
        .children([title])
        .children(rail)
        .build(arena);
    let body = div()
        .row()
        .w_full()
        .min_h(420.0)
        .children([rail, thread])
        .build(arena);
    stage(arena, t, vec![body])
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
    let bars: Vec<NodeId> = (0..BARS)
        .map(|k| {
            let x = k as f32;
            let h = 6.0 + 20.0 * ((x * 0.9).sin() * (x * 0.37 + 1.0).cos()).abs();
            let color = c
                .accent
                .lerp(c.border_strong, (x - played + 0.5).clamp(0.0, 1.0));
            let bar = div().w(3.0).h(h).rounded(1.5).bg(color).build(arena);
            div()
                .row()
                .grow(1.0)
                .basis_0()
                .h(32.0)
                .items_center()
                .justify_center()
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 2, k + 1))
                .tab_stop(false)
                .child(bar)
                .build(arena)
        })
        .collect();
    let wave = div()
        .row()
        .grow(1.0)
        .basis_0()
        .min_w(0.0)
        .children(bars)
        .build(arena);
    let (icon, label) = if playing {
        (IconKind::Pause, "Pause")
    } else {
        (IconKind::Play, "Play")
    };
    let play = round(
        arena,
        t,
        (icon, label),
        (c.on_accent, c.accent),
        toggle(cx.i, 0),
    );
    let line = row(arena, 12.0, vec![play, wave]);
    let time = mono(arena, t, format!("0:{at:02.0} of 0:{NOTE_SECS:.0}"));
    let speeds = ["1×", "1.5×", "2×"];
    let faster = button(
        arena,
        t,
        speeds[speed],
        ButtonVariant::Ghost,
        set(cx.i, 1, (speed + 1) % 3),
    );
    let foot = spread(arena, vec![time, faster]);
    panel(arena, t, 6.0, vec![line, foot])
}

fn voice(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let loved = flag(arena, cx.i, 3, false);
    let top = vec![
        face(arena, t, "Greta Falk", 38.0),
        two_lines(arena, t, "Greta Falk", "On the ferry, back at six"),
        Icon::new(IconKind::Phone)
            .size(17.0)
            .color(c.text_muted)
            .build(arena, t),
    ];
    let top = row(arena, 12.0, top);
    let note = note(arena, cx);
    let views: Vec<NodeId> = (0..2)
        .map(|k| {
            let view = scenery(arena, 3 + k * 3, 120.0, t.radius.md);
            div()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .child(view)
                .build(arena)
        })
        .collect();
    let views = row(arena, 6.0, views);
    let (icon, color) = if loved {
        (IconKind::HeartHandshake, c.danger)
    } else {
        (IconKind::Heart, c.text_muted)
    };
    let heart = round(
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
    );
    let caption = muted(
        arena,
        t,
        if loved {
            "You love these"
        } else {
            "Two pictures from the deck"
        },
    );
    let under = spread(arena, vec![caption, heart]);
    let (mine, input) = composer(arena, cx, 16, "Write back");
    let mut kids = vec![
        top,
        rule(arena, t),
        bubble(
            arena,
            ChatBubble::new("How is the sea today?", ChatRole::User).timestamp("16:02"),
            t,
            true,
        ),
        note,
        views,
        under,
    ];
    for words in &mine {
        kids.push(bubble(
            arena,
            ChatBubble::new(words.as_str(), ChatRole::User),
            t,
            true,
        ));
    }
    kids.push(input);
    let card = panel(arena, t, 12.0, kids);
    over_page(arena, cx, 420.0, card)
}
