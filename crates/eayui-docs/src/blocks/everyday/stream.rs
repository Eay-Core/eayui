//! A live stream: the picture, who is watching, and a chat that never stops.

use super::super::navbar::put;
use super::chat::composer;
use super::*;
use eayui_components::ui;

pub(super) const FAMILY: Family = &[(
    entry(
        (411, "video-live", "Live Stream", "Live Stream with a Chat"),
        (BlockCategory::Video, "Live"),
        "The picture on one side, everybody talking on the other.",
        "Write with Enter and your line takes its place among the others, then moves up as they go on. Every heart counts at once.",
        &["avatar", "badge", "text-input", "button"],
    ),
    live,
)];

const LINES: [(&str, &str); 14] = [
    ("Tomas", "That glow!"),
    ("Aiko", "How hot is it in there?"),
    ("Ben", "Eleven hundred degrees, he said"),
    ("Mira", "Watching from the night train"),
    ("Jonas", "My cat is watching too"),
    ("Aiko", "Is that the green sand?"),
    ("Lea", "Green comes from iron, I think"),
    ("Tomas", "Here comes the big one"),
    ("Mira", "Do not drop it do not drop it"),
    ("Ben", "He dropped one last week"),
    ("Jonas", "We do not talk about last week"),
    ("Lea", "Beautiful"),
    ("Aiko", "Can I buy this one?"),
    ("Ben", "The shop opens on Friday"),
];
/// Seconds between two lines.
const PACE: f32 = 2.4;

fn live(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    arena.wants_continuous_frame = true;
    let now = arena.elapsed_secs;
    let seconds = now - arena.auto_f32(key(cx.i, 0), now);
    let said = 5 + (seconds / PACE) as usize;
    let hearts = pick(arena, cx.i, 1, 1_000, 0);
    let (mine, field) = composer(arena, cx, 2, "Say something");
    // Each of my lines remembers how many had been said before it.
    let after: Vec<usize> = (0..5)
        .map(|k| {
            let slot = 10 + k as u64;
            let mut at = pick(arena, cx.i, slot, 100_000, 0);
            if (k < mine.len()) != (at > 0) {
                at = if k < mine.len() { said } else { 0 };
                put(arena, cx.i, slot, at);
            }
            at
        })
        .collect();

    let keep = if cx.narrow() { 5 } else { 7 };
    let mut talk: Vec<(&str, &str)> = Vec::new();
    for n in said.saturating_sub(keep)..=said {
        if n < said {
            talk.push(LINES[n % LINES.len()]);
        }
        let own = mine.iter().zip(&after).filter(|(_, at)| **at == n + 1);
        talk.extend(own.map(|(text, _)| ("You", text.as_str())));
    }
    let first = talk.len().saturating_sub(keep);
    let mut chat = Vec::new();
    for (name, text) in &talk[first..] {
        let me = *name == "You";
        chat.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    Avatar(*name, custom_size: 28.0),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        gap: 1.0,
                        children: [
                            Text(
                                *name,
                                color: if me { c.accent } else { c.text_muted },
                                size: 11.5,
                                weight: Medium,
                            ),
                            Text(*text, color: c.text, size: 13.0),
                        ],
                    ),
                ],
            )
        ));
    }

    let white = Rgba::hex(0xFFFFFF);
    let shade = Rgba::hex(0x000000).with_alpha(0.55);
    let high = if cx.narrow() { 210.0 } else { 340.0 };
    // People come and go.
    let step = (seconds / 3.0) as usize;
    let watching = 1_284 + step * 37 % 61;
    let pulse = 0.65 + 0.35 * (now * 3.0).sin();
    let pulse = if arena.reduced_motion { 1.0 } else { pulse };
    let tag = |arena: &mut UiArena, bg: Rgba, kids: Vec<NodeId>| {
        ui!(arena, t =>
            Row(
                items_center,
                gap: 6.0,
                px: 9.0,
                py: 5.0,
                rounded: t.radius.sm,
                bg: bg,
                children: [..kids],
            )
        )
    };
    let on_air = vec![
        ui!(arena, t =>
            Container(w: 7.0, h: 7.0, rounded: 3.5, bg: white.with_alpha(pulse))
        ),
        ui!(arena, t => Text("LIVE", color: white, size: 11.0, weight: Bold, no_wrap)),
    ];
    let on_air = tag(arena, Rgba::hex(0xD92D3A), on_air);
    let eyes = vec![
        ui!(arena, t => Icon(IconKind::Eye, size: 13.0, color: white)),
        ui!(arena, t =>
            Text(
                format!("{},{:03} watching", watching / 1_000, watching % 1_000),
                color: white,
                size: 11.5,
                weight: Medium,
                no_wrap,
            )
        ),
    ];
    let eyes = tag(arena, shade, eyes);
    let picture = ui!(arena, t =>
        Container(
            w_full,
            h: high,
            rounded: t.radius.lg,
            clip,
            children: [
                scenery(arena, 7, high, t.radius.lg),
                Row(
                    absolute,
                    inset: (Some(12.0), None, None, Some(12.0)),
                    gap: 8.0,
                    children: [on_air, eyes],
                ),
            ],
        )
    );
    let long = 47 * 60 + 12 + seconds as u32;
    let sub = format!("Lamp House, on air for {}:{:02}", long / 60, long % 60);
    let love = Action::from_id(auto_step_action(key(cx.i, 1), 1));
    let under = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                heading(arena, t, "Blowing the big green one", &sub, 17.0),
                Button(
                    format!("{}", 312 + hearts),
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    leading_icon: IconKind::Heart,
                    a11y_label: "Send a heart",
                    on_click: love,
                ),
            ],
        )
    );
    let chat = ui!(arena, t =>
        Column(
            w_full,
            h: if cx.narrow() { 250.0 } else { 330.0 },
            justify_end,
            clip,
            gap: 12.0,
            children: [..chat],
        )
    );
    let side = card(arena, cx, vec![chat, field]);
    let body = split(arena, cx, (vec![picture, under], 1.6), (vec![side], 1.0));
    page(arena, cx, vec![body])
}
