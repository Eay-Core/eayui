//! Settings: appearance with a live preview, a notification grid and security.

use super::*;
use eayui_components::{
    ProgressBar, RadioGroup, RadioItem, SegmentOption, SegmentedControl, Switch, ui,
};
use eayui_core::RadiusScale;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (
                328,
                "settings-appearance",
                "Appearance",
                "Appearance with Live Preview",
            ),
            (BlockCategory::Settings, "Appearance"),
            "Light or dark, an accent and corner size, shown on real controls.",
            "The preview is not a picture. A theme is built from the choices and the same widgets are drawn with it.",
            &["segmented-control", "switch", "button", "badge"],
        ),
        appearance,
    ),
    (
        entry(
            (
                329,
                "settings-notification-grid",
                "Notification Grid",
                "Notification Grid by Channel",
            ),
            (BlockCategory::Settings, "Notifications"),
            "What to hear about, and whether it arrives by push, email or text.",
            "The line at the bottom counts the choices, so the effect is clear before closing the page.",
            &["chips", "switch"],
        ),
        channels,
    ),
    (
        entry(
            (
                330,
                "settings-security",
                "Security",
                "Security with Signed-In Devices",
            ),
            (BlockCategory::Settings, "Sign-in and security"),
            "A second step, the devices that are signed in and how safe it all is.",
            "The safety bar moves with each choice and names the next thing worth doing.",
            &["switch", "radio-group", "progress-bar"],
        ),
        security,
    ),
    (
        entry(
            (
                331,
                "settings-team-roles",
                "Team Roles",
                "Team Roles and Rights",
            ),
            (BlockCategory::Settings, "Team and roles"),
            "Choose a person, change their role and see what it lets them do.",
            "The list of rights changes with the role, so nobody has to look up what an editor is.",
            &["avatar", "segmented-control", "badge"],
        ),
        super::settings_roles::roles,
    ),
];

const ACCENTS: [(&str, u32); 6] = [
    ("Ocean", 0x2F7DD1),
    ("Moss", 0x3F8F5B),
    ("Clay", 0xC8643C),
    ("Plum", 0x8B4FB3),
    ("Rose", 0xD1476B),
    ("Slate", 0x5B6B82),
];

fn appearance(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mode = pick(arena, cx.i, 0, 3, 2);
    let accent = pick(arena, cx.i, 1, ACCENTS.len(), 1);
    let corner = pick(arena, cx.i, 2, 3, 1);
    let calm = flag(arena, cx.i, 3, false);
    let dark = match mode {
        0 => false,
        1 => true,
        _ => t.is_dark(),
    };
    let base = if dark {
        EayTheme::dark()
    } else {
        EayTheme::light()
    };
    let look = base
        .to_builder()
        .accent(Rgba::hex(ACCENTS[accent].1))
        .radius(RadiusScale::from_base([3.0, 8.0, 14.0][corner]))
        .build()
        .unwrap_or(base);

    let seg = |arena: &mut UiArena, names: [&str; 3], slot: u64, on: usize| {
        let options = names
            .iter()
            .enumerate()
            .map(|(k, n)| SegmentOption::new(n, set(cx.i, slot, k)));
        ui!(arena, t => SegmentedControl(options, on, full_width: true))
    };
    let left = vec![
        heading(arena, t, "Appearance", "Only you see these.", 20.0),
        ui!(arena, t => Text("Mode", color: c.text, size: 13.0, weight: Medium)),
        seg(arena, ["Light", "Dark", "System"], 0, mode),
        ui!(arena, t =>
            Text(
                format!("Accent: {}", ACCENTS[accent].0),
                color: c.text,
                size: 13.0,
                weight: Medium,
            )
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 6.0,
                children: [
                    for (k, (name, hex)) in ACCENTS.iter().enumerate() {
                        let on = k == accent;
                        let color = Rgba::hex(*hex);
                        Row(
                            p: 3.0,
                            rounded: t.radius.full,
                            border: (2.0, if on { color } else { color.with_alpha(0.0) }),
                            cursor: CursorStyle::Pointer,
                            on_click: set(cx.i, 1, k),
                            accessible: Accessible::new(AccessRole::Button, *name).selected(on),
                            child: Container(w: 24.0, h: 24.0, rounded: 12.0, bg: color),
                        )
                    }
                ],
            )
        ),
        ui!(arena, t => Text("Corners", color: c.text, size: 13.0, weight: Medium)),
        seg(arena, ["Sharp", "Soft", "Round"], 2, corner),
        ui!(arena, t =>
            Switch(
                "Less motion",
                calm,
                description: "Turns off slides and bounces",
                full_width: true,
                on_click: toggle(cx.i, 3),
            )
        ),
    ];
    let inner = if cx.narrow() {
        cx.w - 104.0
    } else {
        (cx.w - 82.0) * 0.52 - 72.0
    };
    let preview = sample(arena, &look, calm, inner.max(120.0));
    let kids = vec![split(arena, cx, (left, 1.0), (vec![preview], 1.1))];
    page(arena, cx, kids)
}

/// A small app drawn with the chosen theme.
fn sample(arena: &mut UiArena, look: &EayTheme, calm: bool, inner: f32) -> NodeId {
    let c = &look.colors;
    let motion = if calm {
        "Motion is off"
    } else {
        "Motion is on"
    };
    ui!(arena, look =>
        Container(
            w_full,
            p: 18.0,
            rounded: look.radius.lg,
            bg: c.canvas,
            border: (1.0, c.border),
            child: Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: look.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            tile(arena, look, IconKind::Leaf, c.accent, 34.0),
                            two_lines(arena, look, "Greenhouse", "4 beds, 21 °C"),
                            Badge("Watered", tone: BadgeTone::Accent),
                        ],
                    ),
                    Container(
                        w_full,
                        h: 84.0,
                        rounded: look.radius.md,
                        bg_gradient: Gradient::linear_stops(
                            120.0,
                            &[c.accent.with_alpha(0.85), c.accent.with_alpha(0.25)],
                        ),
                    ),
                    Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            two_lines(arena, look, "Tomatoes", "Dry in about two days"),
                            Text("62%", color: c.text_muted, size: 11.0, family: Mono, no_wrap),
                        ],
                    ),
                    ProgressBar(inner, 0.62),
                    Switch(
                        "Open the roof",
                        true,
                        description: "When it is warmer than 26 °C",
                        full_width: true,
                    ),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(motion, color: c.text_muted, size: 12.0),
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Button(
                                        "Later",
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                    ),
                                    Button("Water now", size: ButtonSize::Sm),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        )
    )
}

const EVENTS: [(&str, &str, [bool; 3]); 5] = [
    ("Mentions", "Someone writes your name", [true, true, false]),
    (
        "Replies",
        "Answers in a thread of yours",
        [true, false, false],
    ),
    (
        "Due dates",
        "The day before and the day itself",
        [true, true, true],
    ),
    (
        "New people",
        "Someone joins your team",
        [false, true, false],
    ),
    (
        "Sign-ins",
        "A device we have not seen before",
        [true, true, true],
    ),
];

fn channels(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let ways = [
        (IconKind::Bell, "Push"),
        (IconKind::Mail, "Email"),
        (IconKind::MessageSquare, "Text"),
    ];
    let col = if cx.narrow() { 44.0 } else { 72.0 };
    let quiet = pick(arena, cx.i, 0, 4, 2);
    let mut counts = [0; 3];
    let mut rows = vec![ui!(arena, t =>
        Row(
            w_full,
            items_center,
            gap: 6.0,
            children: [
                Container(grow: 1.0),
                for (_, name) in ways {
                    Row(
                        w: col,
                        shrink_0,
                        justify_center,
                        child: Text(name, color: c.text_muted, size: 12.0),
                    )
                }
            ],
        )
    )];
    for (e, (title, sub, start)) in EVENTS.iter().enumerate() {
        let mut kids = vec![two_lines(arena, t, title, sub)];
        for (w, (icon, way)) in ways.iter().enumerate() {
            let slot = 4 + (e * 3 + w) as u64;
            let on = flag(arena, cx.i, slot, start[w]);
            counts[w] += usize::from(on);
            kids.push(ui!(arena, t =>
                Row(
                    w: col,
                    shrink_0,
                    justify_center,
                    child: Row(
                        w: 36.0,
                        h: 36.0,
                        items_center,
                        justify_center,
                        rounded: t.radius.md,
                        bg: if on { c.accent } else { c.elevated },
                        cursor: CursorStyle::Pointer,
                        press_effect: toggle(cx.i, slot),
                        on_click: toggle(cx.i, slot),
                        accessible: Accessible::new(AccessRole::Button, format!("{title} by {way}"))
                            .selected(on),
                        child: Icon(
                            *icon,
                            size: 16.0,
                            color: if on { c.on_accent } else { c.text_muted },
                        ),
                    ),
                )
            ));
        }
        rows.push(rule(arena, t));
        rows.push(ui!(arena, t => Row(w_full, items_center, gap: 6.0, children: [..kids])));
    }

    let hours = ["Never", "Evenings", "Nights", "Weekends"];
    let when = [
        "at any hour",
        "but not after 18:00",
        "but not from 22:00 to 7:00",
        "but not on Saturday and Sunday",
    ][quiet];
    let [push, email, texts] = counts;
    let body = ui!(arena, t =>
        Column(
            w_full,
            max_w: 680.0,
            gap: 16.0,
            children: [
                heading(arena, t, "Notifications", "Choose what reaches you, and how.", 20.0),
                Column(
                    w_full,
                    p: 16.0,
                    gap: 10.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [..rows],
                ),
                Text("Quiet time", color: c.text, size: 13.0, weight: Medium),
                Row(
                    wrap,
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        for (k, h) in hours.iter().enumerate() {
                            chip(arena, t, h, k == quiet, set(cx.i, 0, k))
                        }
                    ],
                ),
                Text(
                    format!("{push} kinds by push, {email} by email and {texts} by text, {when}."),
                    color: c.text_secondary,
                    size: 13.0,
                ),
            ],
        )
    );
    page(arena, cx, vec![body])
}

const DEVICES: [(IconKind, &str, &str); 4] = [
    (IconKind::Laptop, "Work laptop", "Bandung, right now"),
    (IconKind::Smartphone, "Phone", "Bandung, ten minutes ago"),
    (
        IconKind::MonitorSmartphone,
        "Kitchen tablet",
        "Bandung, on Sunday",
    ),
    (
        IconKind::Monitor,
        "Library computer",
        "Porto, three weeks ago",
    ),
];

fn security(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let second = flag(arena, cx.i, 0, false);
    let how = pick(arena, cx.i, 1, 3, 0);
    let all_out = flag(arena, cx.i, 2, false);
    let mut devices = Vec::new();
    let mut stranger = false;
    for (k, (icon, name, place)) in DEVICES.into_iter().enumerate() {
        let slot = 4 + k as u64;
        if k > 0 && (all_out || flag(arena, cx.i, slot, false)) {
            continue;
        }
        stranger |= k == 3;
        devices.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, icon, if k == 3 { c.warning } else { c.accent }, 36.0),
                    two_lines(arena, t, name, place),
                    if k == 0 {
                        Badge("This one", tone: BadgeTone::Success)
                    } else {
                        Button(
                            "Sign out",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: toggle(cx.i, slot),
                        )
                    }
                ],
            )
        ));
    }
    if devices.len() > 1 {
        devices.push(rule(arena, t));
        devices.push(ui!(arena, t =>
            Button(
                "Sign out of all the others",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                on_click: toggle(cx.i, 2),
            )
        ));
    } else {
        devices.push(ui!(arena, t =>
            Text("Only this device is signed in.", color: c.text_muted, size: 12.0)
        ));
    }

    let points = 40 + 35 * i32::from(second) + 25 * i32::from(!stranger);
    let (word, tone, next) = match points {
        100 => ("Strong", BadgeTone::Success, "Nothing left to do."),
        _ if !second => ("Fair", BadgeTone::Warning, "Next: turn on a second step."),
        _ => (
            "Good",
            BadgeTone::Accent,
            "Next: sign out of the library computer.",
        ),
    };
    let half = if cx.narrow() {
        cx.w - 68.0
    } else {
        (cx.w - 82.0) * 0.5 - 34.0
    };
    let left = vec![
        ui!(arena, t =>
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
                        justify_between,
                        gap: 12.0,
                        children: [
                            Text(
                                format!("{points} of 100"),
                                color: c.text,
                                size: 18.0,
                                weight: SemiBold,
                            ),
                            Badge(word, tone: tone),
                        ],
                    ),
                    ProgressBar(half.max(120.0), points as f32 / 100.0, animated: key(cx.i, 20)),
                    Text(next, color: c.text_muted, size: 12.0),
                ],
            )
        ),
        ui!(arena, t =>
            Column(
                w_full,
                p: 16.0,
                gap: 14.0,
                rounded: t.radius.lg,
                bg: c.surface,
                border: (1.0, c.border),
                children: [
                    Switch(
                        "Ask for a second step",
                        second,
                        description: "After the password, on new devices",
                        full_width: true,
                        on_click: toggle(cx.i, 0),
                    ),
                    if second {
                        let ways = [
                            ("Authenticator app", "A code that changes every 30 seconds"),
                            ("Security key", "Plug it in or hold it to the phone"),
                            ("Text message", "Fine as a spare, not as the only way"),
                        ];
                        let items = ways.iter().enumerate().map(|(k, (name, sub))| {
                            RadioItem::new(*name, set(cx.i, 1, k)).description(*sub)
                        });
                        rule(arena, t),
                        RadioGroup(items, Some(how)),
                    }
                ],
            )
        ),
    ];
    let right = vec![ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..devices],
        )
    )];
    let kids = vec![
        heading(
            arena,
            t,
            "Sign-in and security",
            "Who can get in, and from where.",
            20.0,
        ),
        split(arena, cx, (left, 1.0), (right, 1.0)),
    ];
    page(arena, cx, kids)
}
