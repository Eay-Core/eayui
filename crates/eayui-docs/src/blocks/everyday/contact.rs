//! Contact: a message form with a topic, and a list of offices.

use super::*;
use eayui_components::{SegmentOption, SegmentedControl, TextArea, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                302,
                "contact-message",
                "Message Form",
                "Contact Form with Topics",
            ),
            (BlockCategory::Contact, "Message forms"),
            "Topic switch, reply address and message, beside direct ways to reach the team.",
            "The topic changes the promised reply time and the question above the message box, so people write what the team needs the first time.",
            &["text-input", "text-area", "segmented-control"],
        ),
        message,
    ),
    (
        entry(
            (303, "contact-studios", "Studio Finder", "Studio Finder"),
            (BlockCategory::Contact, "Places and maps"),
            "City list with address, opening hours and a drawn map marker.",
            "Pick a city and the card shows its address, hours and phone line. The map is drawn from plain boxes, so no tiles or keys are needed.",
            &["badge", "button"],
        ),
        studios,
    ),
];

/// `(topic, question, reply time)`.
const TOPICS: [(&str, &str, &str); 3] = [
    (
        "New project",
        "What would you like to build?",
        "within one working day",
    ),
    ("Support", "What happened, and where?", "within two hours"),
    (
        "Press",
        "What are you writing about?",
        "by the end of the week",
    ),
];

fn message(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let topic = pick(arena, cx.i, 0, TOPICS.len(), 0);
    let sent = flag(arena, cx.i, 1, false);
    let (_, question, when) = TOPICS[topic];

    let form = if sent {
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    tile(arena, t, IconKind::Check, c.success, 48.0),
                    heading(
                        arena,
                        t,
                        "Your message is on its way",
                        &format!("We answer {when}. A copy went to your own address."),
                        18.0,
                    ),
                    Button(
                        "Write another",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 1),
                    ),
                ],
            )
        )
    } else {
        let topics = TOPICS
            .iter()
            .enumerate()
            .map(|(k, x)| SegmentOption::new(x.0, set(cx.i, 0, k)));
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    SegmentedControl(topics, topic, full_width: true),
                    TextInput("", label: "Your name", placeholder: "Robin Castel"),
                    TextInput("", label: "Reply to", placeholder: "robin@example.com"),
                    TextArea(
                        "",
                        label: question,
                        placeholder: "A few sentences are plenty.",
                        min_rows: 4,
                        max_length: 600,
                        show_counter: true,
                    ),
                    Button(
                        "Send message",
                        leading_icon: IconKind::Send,
                        full_width: true,
                        on_click: toggle(cx.i, 1),
                    ),
                ],
            )
        )
    };

    let mut left = vec![heading(
        arena,
        t,
        "Say hello",
        &format!("Tell us what is on your mind. We answer {when}."),
        26.0,
    )];
    for (icon, title, sub) in [
        (
            IconKind::Mail,
            "hello@lantern.example",
            "For anything at all",
        ),
        (IconKind::Phone, "+00 555 0142", "Weekdays, 9:00 to 17:00"),
        (IconKind::MapPin, "12 Orchard Lane", "Ring the brass bell"),
    ] {
        left.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, icon, c.accent, 36.0),
                    two_lines(arena, t, title, sub),
                ],
            )
        ));
    }
    let kids = vec![split(arena, cx, (left, 0.8), (vec![form], 1.0))];
    page(arena, cx, kids)
}

/// `(city, street, hours, phone, open now)`.
const STUDIOS: [(&str, &str, &str, &str, bool); 4] = [
    (
        "Bergen",
        "Strandgaten 18",
        "8:00 to 16:00",
        "+00 555 0110",
        true,
    ),
    (
        "Bandung",
        "Jalan Braga 45",
        "9:00 to 18:00",
        "+00 555 0121",
        true,
    ),
    (
        "Porto",
        "Rua das Flores 7",
        "10:00 to 19:00",
        "+00 555 0133",
        false,
    ),
    (
        "Quito",
        "Calle La Ronda 31",
        "9:00 to 17:00",
        "+00 555 0144",
        false,
    ),
];

fn studios(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = pick(arena, cx.i, 0, STUDIOS.len(), 1);
    let mut left = vec![heading(
        arena,
        t,
        "Visit a studio",
        "Four workshops, one coffee machine each.",
        22.0,
    )];
    for (k, (city, street, _, _, open)) in STUDIOS.iter().enumerate() {
        let on = at == k;
        left.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                p: 10.0,
                rounded: t.radius.md,
                bg: if on { c.elevated } else { c.surface },
                border: (1.0, if on { c.border_strong } else { c.border }),
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                children: [
                    tile(
                        arena,
                        t,
                        IconKind::MapPin,
                        if on { c.accent } else { c.text_muted },
                        32.0,
                    ),
                    two_lines(arena, t, city, street),
                    if *open {
                        Badge("Open", tone: BadgeTone::Success)
                    } else {
                        Badge("Closed", tone: BadgeTone::Neutral)
                    }
                ],
            )
        ));
    }
    let (city, street, hours, phone, _) = STUDIOS[at];
    let booked = flag(arena, cx.i, 4 + at as u64, false);
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
                street_map(arena, cx, at),
                Text(format!("{city} studio"), color: c.text, size: 18.0, weight: SemiBold),
                for (icon, value) in [
                    (IconKind::MapPin, street),
                    (IconKind::Clock, hours),
                    (IconKind::Phone, phone),
                ] {
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        children: [
                            Icon(icon, size: 14.0, color: c.text_muted),
                            Text(value, color: c.text_secondary, size: 13.0),
                        ],
                    )
                }
                Button(
                    if booked { "Visit booked" } else { "Book a visit" },
                    variant: if booked { ButtonVariant::Secondary } else { ButtonVariant::Primary },
                    size: ButtonSize::Sm,
                    on_click: toggle(cx.i, 4 + at as u64),
                ),
            ],
        )
    );
    let kids = vec![split(arena, cx, (left, 1.0), (vec![card], 1.1))];
    page(arena, cx, kids)
}

/// Streets, a river and a marker, moved around per studio.
fn street_map(arena: &mut UiArena, cx: &Cx, at: usize) -> NodeId {
    let c = &cx.t.colors;
    let h = 170.0;
    let spot = |v: usize| 0.18 + 0.2 * ((at + v) % 4) as f32;
    ui!(arena, cx.t =>
        Container(
            w_full,
            h: h,
            rounded: cx.t.radius.md,
            clip,
            bg: c.elevated,
            children: [
                for k in 0..4 {
                    let y = h * (0.16 + 0.24 * k as f32);
                    Container(
                        absolute,
                        h: if k == at { 9.0 } else { 5.0 },
                        inset: (Some(y), Some(0.0), None, Some(0.0)),
                        bg: c.border,
                    ),
                    Container(
                        absolute,
                        w: if k == 3 - at { 9.0 } else { 5.0 },
                        inset: (Some(0.0), None, Some(0.0), Some(60.0 + 96.0 * k as f32)),
                        bg: c.border,
                    ),
                }
                Container(
                    absolute,
                    inset: (Some(h * spot(2)), Some(-30.0), None, Some(-30.0)),
                    h: 22.0,
                    rotate: -9.0,
                    bg: c.info.with_alpha(0.28),
                ),
                Row(
                    absolute,
                    inset: (Some(h * spot(1)), None, None, Some(400.0 * spot(0) * 0.7)),
                    items_center,
                    justify_center,
                    w: 34.0,
                    h: 34.0,
                    rounded: 17.0,
                    bg: c.accent,
                    shadow_md,
                    child: Icon(IconKind::MapPin, size: 18.0, color: c.on_accent),
                ),
            ],
        )
    )
}
