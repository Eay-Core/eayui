//! Settings: appearance with a live preview, a notification grid, security and team roles.

use super::*;
use eayui_components::{
    ProgressBar, RadioGroup, RadioItem, SegmentOption, SegmentedControl, Switch,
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
        roles,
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
        SegmentedControl::new(options, on)
            .full_width(true)
            .build(arena, t)
    };
    let dots = ACCENTS
        .iter()
        .enumerate()
        .map(|(k, (name, hex))| {
            let on = k == accent;
            let color = Rgba::hex(*hex);
            let dot = div().w(24.0).h(24.0).rounded(12.0).bg(color).build(arena);
            div()
                .row()
                .p(3.0)
                .rounded(t.radius.full)
                .border(2.0, if on { color } else { color.with_alpha(0.0) })
                .cursor(CursorStyle::Pointer)
                .on_click(set(cx.i, 1, k))
                .accessible(Accessible::new(AccessRole::Button, *name).selected(on))
                .child(dot)
                .build(arena)
        })
        .collect();
    let left = vec![
        heading(arena, t, "Appearance", "Only you see these.", 20.0),
        text_medium(arena, "Mode", c.text, 13.0),
        seg(arena, ["Light", "Dark", "System"], 0, mode),
        text_medium(
            arena,
            format!("Accent: {}", ACCENTS[accent].0),
            c.text,
            13.0,
        ),
        wrapped(arena, 6.0, dots),
        text_medium(arena, "Corners", c.text, 13.0),
        seg(arena, ["Sharp", "Soft", "Round"], 2, corner),
        Switch::new("Less motion", calm)
            .description("Turns off slides and bounces")
            .full_width(true)
            .on_click(toggle(cx.i, 3))
            .build(arena, t),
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
    let top = vec![
        tile(arena, look, IconKind::Leaf, c.accent, 34.0),
        two_lines(arena, look, "Greenhouse", "4 beds, 21 °C"),
        badge(arena, look, "Watered", BadgeTone::Accent),
    ];
    let water = vec![
        two_lines(arena, look, "Tomatoes", "Dry in about two days"),
        mono(arena, look, "62%"),
    ];
    let ends = vec![
        Button::new("Later")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .build(arena, look),
        Button::new("Water now")
            .size(ButtonSize::Sm)
            .build(arena, look),
    ];
    let motion = if calm {
        "Motion is off"
    } else {
        "Motion is on"
    };
    let foot = muted(arena, look, motion);
    let ends = group(arena, 8.0, ends);
    let kids = vec![
        row(arena, 12.0, top),
        div()
            .w_full()
            .h(84.0)
            .rounded(look.radius.md)
            .bg_gradient(Gradient::linear_stops(
                120.0,
                &[c.accent.with_alpha(0.85), c.accent.with_alpha(0.25)],
            ))
            .build(arena),
        row(arena, 12.0, water),
        ProgressBar::new(inner, 0.62).build(arena, look),
        Switch::new("Open the roof", true)
            .description("When it is warmer than 26 °C")
            .full_width(true)
            .build(arena, look),
        spread(arena, vec![foot, ends]),
    ];
    let card = panel(arena, look, 14.0, kids);
    div()
        .w_full()
        .p(18.0)
        .rounded(look.radius.lg)
        .bg(c.canvas)
        .border(1.0, c.border)
        .child(card)
        .build(arena)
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

    let mut head = vec![div().grow(1.0).build(arena)];
    for (_, name) in ways {
        let name = muted(arena, t, name);
        head.push(
            div()
                .row()
                .w(col)
                .shrink_0()
                .justify_center()
                .child(name)
                .build(arena),
        );
    }
    let mut rows = vec![row(arena, 6.0, head)];
    for (e, (title, sub, start)) in EVENTS.iter().enumerate() {
        let mut kids = vec![two_lines(arena, t, title, sub)];
        for (w, (icon, way)) in ways.iter().enumerate() {
            let slot = 4 + (e * 3 + w) as u64;
            let on = flag(arena, cx.i, slot, start[w]);
            counts[w] += usize::from(on);
            let glyph = Icon::new(*icon)
                .size(16.0)
                .color(if on { c.on_accent } else { c.text_muted })
                .build(arena, t);
            let cell = div()
                .row()
                .w(36.0)
                .h(36.0)
                .items_center()
                .justify_center()
                .rounded(t.radius.md)
                .bg(if on { c.accent } else { c.elevated })
                .cursor(CursorStyle::Pointer)
                .press_effect(toggle(cx.i, slot))
                .on_click(toggle(cx.i, slot))
                .accessible(
                    Accessible::new(AccessRole::Button, format!("{title} by {way}")).selected(on),
                )
                .child(glyph)
                .build(arena);
            kids.push(
                div()
                    .row()
                    .w(col)
                    .shrink_0()
                    .justify_center()
                    .child(cell)
                    .build(arena),
            );
        }
        rows.push(rule(arena, t));
        rows.push(row(arena, 6.0, kids));
    }
    let table = panel(arena, t, 10.0, rows);

    let hours = ["Never", "Evenings", "Nights", "Weekends"];
    let chips = hours
        .iter()
        .enumerate()
        .map(|(k, h)| chip(arena, t, h, k == quiet, set(cx.i, 0, k)))
        .collect();
    let when = [
        "at any hour",
        "but not after 18:00",
        "but not from 22:00 to 7:00",
        "but not on Saturday and Sunday",
    ][quiet];
    let [push, email, texts] = counts;
    let kids = vec![
        heading(
            arena,
            t,
            "Notifications",
            "Choose what reaches you, and how.",
            20.0,
        ),
        table,
        text_medium(arena, "Quiet time", c.text, 13.0),
        wrapped(arena, 8.0, chips),
        text(
            arena,
            format!("{push} kinds by push, {email} by email and {texts} by text, {when}."),
            c.text_secondary,
            13.0,
        ),
    ];
    let body = div()
        .col()
        .w_full()
        .max_w(680.0)
        .gap(16.0)
        .children(kids)
        .build(arena);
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
        let mut kids = vec![
            tile(
                arena,
                t,
                icon,
                if k == 3 { c.warning } else { c.accent },
                36.0,
            ),
            two_lines(arena, t, name, place),
        ];
        kids.push(if k == 0 {
            badge(arena, t, "This one", BadgeTone::Success)
        } else {
            button(
                arena,
                t,
                "Sign out",
                ButtonVariant::Ghost,
                toggle(cx.i, slot),
            )
        });
        devices.push(row(arena, 12.0, kids));
    }
    if devices.len() > 1 {
        devices.push(rule(arena, t));
        devices.push(button(
            arena,
            t,
            "Sign out of all the others",
            ButtonVariant::Outline,
            toggle(cx.i, 2),
        ));
    } else {
        devices.push(muted(arena, t, "Only this device is signed in."));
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
    let title = text_semibold(arena, format!("{points} of 100"), c.text, 18.0);
    let word = badge(arena, t, word, tone);
    let half = if cx.narrow() {
        cx.w - 68.0
    } else {
        (cx.w - 82.0) * 0.5 - 34.0
    };
    let score = vec![
        spread(arena, vec![title, word]),
        ProgressBar::new(half.max(120.0), points as f32 / 100.0)
            .animated(key(cx.i, 20))
            .build(arena, t),
        muted(arena, t, next),
    ];
    let mut step = vec![
        Switch::new("Ask for a second step", second)
            .description("After the password, on new devices")
            .full_width(true)
            .on_click(toggle(cx.i, 0))
            .build(arena, t),
    ];
    if second {
        let ways = [
            ("Authenticator app", "A code that changes every 30 seconds"),
            ("Security key", "Plug it in or hold it to the phone"),
            ("Text message", "Fine as a spare, not as the only way"),
        ];
        let items = ways
            .iter()
            .enumerate()
            .map(|(k, (name, sub))| RadioItem::new(*name, set(cx.i, 1, k)).description(*sub));
        step.push(rule(arena, t));
        step.push(RadioGroup::new(items, Some(how)).build(arena, t));
    }
    let left = vec![panel(arena, t, 12.0, score), panel(arena, t, 14.0, step)];
    let right = vec![panel(arena, t, 12.0, devices)];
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

const TEAM: [(&str, &str, usize); 4] = [
    ("Noor Haddad", "Founder", 0),
    ("Elias Brandt", "Illustration", 1),
    ("Sari Wulandari", "Writing", 1),
    ("Otto Lind", "Accounting", 2),
];
const ROLES: [&str; 3] = ["Owner", "Editor", "Reader"];
/// `(right, the last role that has it)`.
const RIGHTS: [(&str, usize); 6] = [
    ("Read everything", 2),
    ("Write comments", 2),
    ("Change pages", 1),
    ("Publish", 1),
    ("Invite people", 0),
    ("See and pay bills", 0),
];

fn roles(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let who = pick(arena, cx.i, 0, TEAM.len(), 1);
    let have: Vec<usize> = TEAM
        .iter()
        .enumerate()
        .map(|(k, m)| pick(arena, cx.i, 4 + k as u64, ROLES.len(), m.2))
        .collect();
    let mut left = Vec::new();
    for (k, (name, job, _)) in TEAM.iter().enumerate() {
        let tone = [BadgeTone::Accent, BadgeTone::Info, BadgeTone::Neutral][have[k]];
        let kids = vec![
            face(arena, t, name, 34.0),
            two_lines(arena, t, name, job),
            badge(arena, t, ROLES[have[k]], tone),
        ];
        left.push(choice(arena, t, (name, k == who), kids, set(cx.i, 0, k)));
    }
    let role = have[who];
    let last_owner = role == 0 && have.iter().filter(|r| **r == 0).count() == 1;
    let name = TEAM[who].0;
    let first = name.split(' ').next().unwrap_or(name);
    let options = ROLES
        .iter()
        .enumerate()
        .map(|(k, r)| SegmentOption::new(r, set(cx.i, 4 + who as u64, k)));
    let mut right = vec![
        heading(
            arena,
            t,
            &format!(
                "{first} is {} {}",
                ["an", "an", "a"][role],
                ROLES[role].to_lowercase()
            ),
            if last_owner {
                "The only owner. Choose another one before changing this."
            } else {
                "Changes count from the next page they open."
            },
            17.0,
        ),
        SegmentedControl::new(options, role)
            .full_width(true)
            .disabled(last_owner)
            .build(arena, t),
        rule(arena, t),
    ];
    for (label, least) in RIGHTS {
        let ok = role <= least;
        let (icon, color) = if ok {
            (IconKind::Check, c.success)
        } else {
            (IconKind::Minus, c.text_muted)
        };
        let kids = vec![
            Icon::new(icon).size(16.0).color(color).build(arena, t),
            text(arena, label, if ok { c.text } else { c.text_muted }, 13.0),
        ];
        right.push(row(arena, 10.0, kids));
    }
    let card = panel(arena, t, 12.0, right);
    let left = vec![div().col().w_full().gap(8.0).children(left).build(arena)];
    let kids = vec![
        heading(arena, t, "Team", "Four people share this workspace.", 20.0),
        split(arena, cx, (left, 1.0), (vec![card], 1.0)),
    ];
    page(arena, cx, kids)
}
