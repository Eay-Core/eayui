//! Authentication: a six-digit code, an account picker, a new password and company sign-in.

use super::*;
use eayui_components::{
    Checkbox, ControlState, InputOtp, PasswordInput, SegmentOption, SegmentedControl,
    analyze_password,
};
use eayui_core::auto_field_action;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (324, "auth-code", "Six-Digit Code", "Six-Digit Code Check"),
            (BlockCategory::Authentication, "Codes"),
            "Choose where the code goes, type it and ask for a new one.",
            "One hidden field fills all six boxes, so pasting a code and deleting it work as in any text field. The button wakes up with the sixth digit.",
            &["input-otp", "segmented-control", "button"],
        ),
        code,
    ),
    (
        entry(
            (
                325,
                "auth-account-picker",
                "Account Picker",
                "Account Picker with Quick Return",
            ),
            (BlockCategory::Authentication, "Account choosers"),
            "Pick who is signing in, or take an account off this device.",
            "An account that is still signed in opens right away. The others ask for their password first.",
            &["avatar", "password-input", "badge"],
        ),
        accounts,
    ),
    (
        entry(
            (
                326,
                "auth-new-password",
                "New Password",
                "New Password with Live Rules",
            ),
            (BlockCategory::Authentication, "Recovery"),
            "Rules tick off while typing and the second field checks the first.",
            "The save button says what is still missing instead of failing after the click.",
            &["password-input", "checkbox", "button"],
        ),
        new_password,
    ),
    (
        entry(
            (
                327,
                "auth-company",
                "Company Sign-In",
                "Company Sign-In by Address",
            ),
            (BlockCategory::Authentication, "Company sign-in"),
            "The address decides: a known company goes to its own login page.",
            "People do not have to know what single sign-on is. An unknown address simply gets a password field.",
            &["text-input", "password-input", "button"],
        ),
        company,
    ),
];

fn code(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 3, false) {
        return finished(
            arena,
            cx,
            (IconKind::ShieldCheck, c.success),
            (
                "That is the right code",
                "This device will not be asked again for 30 days.",
            ),
            ("Try it again", toggle(cx.i, 3)),
        );
    }
    const WAYS: [(&str, &str); 3] = [
        ("Text", "We sent it to the number ending in 42."),
        ("Email", "We sent it to r•••@lantern.example."),
        ("App", "Open your authenticator app to see it."),
    ];
    let way = pick(arena, cx.i, 1, WAYS.len(), 0);
    let sent = pick(arena, cx.i, 2, 100, 0);
    let k = key(cx.i, 0);
    let (value, focused) = arena.auto_field(k, "", Some(|ch: char| ch.is_ascii_digit()));
    arena.truncate_auto_field(k, 6);
    let value: String = value.chars().take(6).collect();
    let left = 6 - value.len();

    let otp = InputOtp::new(value, 6)
        .separator_after(Some(3))
        .state(ControlState {
            focused,
            ..ControlState::default()
        })
        .on_click(Action::from_id(auto_field_action(k)))
        .build(arena, t);
    let options = WAYS
        .iter()
        .enumerate()
        .map(|(n, w)| SegmentOption::new(w.0, set(cx.i, 1, n)));
    let ways = SegmentedControl::new(options, way)
        .full_width(true)
        .build(arena, t);
    let confirm = Button::new(match left {
        0 => "Confirm".to_string(),
        1 => "One more digit".to_string(),
        n => format!("{n} more digits"),
    })
    .full_width(true)
    .disabled(left > 0)
    .on_click(toggle(cx.i, 3))
    .build(arena, t);
    let mut kids = vec![
        tile(arena, t, IconKind::KeyRound, c.accent, 42.0),
        heading(arena, t, "Enter the code", WAYS[way].1, 19.0),
        ways,
        row(arena, 0.0, vec![otp]),
        muted(arena, t, "Any six digits work in this demo."),
        confirm,
    ];
    if way < 2 {
        let note = match sent {
            0 => "Nothing arrived?".to_string(),
            1 => "A new code is on its way.".to_string(),
            n => format!("{n} new codes sent. Use the last one."),
        };
        let again = Action::from_id(auto_step_action(key(cx.i, 2), 1));
        let line = vec![
            muted(arena, t, &note),
            button(arena, t, "Send again", ButtonVariant::Ghost, again),
        ];
        kids.push(spread(arena, line));
    }
    let card = panel(arena, t, 16.0, kids);
    over_page(arena, cx, 400.0, card)
}

/// `(name, address, note, still signed in)`.
const PEOPLE: [(&str, &str, &str, bool); 3] = [
    ("Mira Solberg", "mira@lantern.example", "Signed in", true),
    (
        "Studio Lantern",
        "studio@lantern.example",
        "Last here on Friday",
        false,
    ),
    (
        "Tomas Reyes",
        "tomas@harbour.example",
        "Last here in October",
        false,
    ),
];

fn accounts(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let chosen = pick(arena, cx.i, 0, PEOPLE.len() + 1, 0);
    if let Some((name, mail, _, live)) = chosen.checked_sub(1).map(|k| PEOPLE[k]) {
        let first = name.split(' ').next().unwrap_or(name);
        let back = set(cx.i, 0, 0);
        if live || flag(arena, cx.i, 2, false) {
            let again = if live { back } else { toggle(cx.i, 2) };
            return finished(
                arena,
                cx,
                (IconKind::Check, c.success),
                (
                    &format!("Welcome back, {first}"),
                    "Opening the place where you left off.",
                ),
                ("Go back", again),
            );
        }
        let who = vec![
            face(arena, t, name, 44.0),
            two_lines(arena, t, name, mail),
            button(arena, t, "Switch", ButtonVariant::Ghost, back),
        ];
        let kids = vec![
            row(arena, 12.0, who),
            PasswordInput::new("")
                .label("Password")
                .placeholder("Anything works here")
                .build(arena, t),
            Button::new("Continue")
                .full_width(true)
                .on_click(toggle(cx.i, 2))
                .build(arena, t),
        ];
        let card = panel(arena, t, 16.0, kids);
        return over_page(arena, cx, 400.0, card);
    }

    let editing = flag(arena, cx.i, 1, false);
    let mut kids = vec![heading(
        arena,
        t,
        "Who is signing in?",
        "Accounts used on this device.",
        19.0,
    )];
    let mut shown = 0;
    for (k, (name, mail, note, live)) in PEOPLE.into_iter().enumerate() {
        let gone = 4 + k as u64;
        if flag(arena, cx.i, gone, false) {
            continue;
        }
        shown += 1;
        let tone = if live {
            BadgeTone::Success
        } else {
            BadgeTone::Neutral
        };
        let end = if editing {
            button(
                arena,
                t,
                "Remove",
                ButtonVariant::Danger,
                toggle(cx.i, gone),
            )
        } else if live || !cx.narrow() {
            badge(arena, t, note, tone)
        } else {
            Icon::new(IconKind::ChevronRight)
                .size(16.0)
                .color(c.text_muted)
                .build(arena, t)
        };
        let line = vec![
            face(arena, t, name, 36.0),
            two_lines(arena, t, name, mail),
            end,
        ];
        kids.push(if editing {
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .p(11.0)
                .children(line)
                .build(arena)
        } else {
            choice(arena, t, (name, false), line, set(cx.i, 0, k + 1))
        });
    }
    if shown == 0 {
        kids.push(muted(arena, t, "No accounts left on this device."));
    }
    let edit = if editing { "Done" } else { "Remove an account" };
    let end = vec![
        button(arena, t, edit, ButtonVariant::Ghost, toggle(cx.i, 1)),
        Button::new("Another account")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .leading_icon(IconKind::Plus)
            .build(arena, t),
    ];
    kids.push(rule(arena, t));
    kids.push(spread(arena, end));
    let card = panel(arena, t, 12.0, kids);
    over_page(arena, cx, 440.0, card)
}

fn new_password(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let everywhere = flag(arena, cx.i, 3, true);
    if flag(arena, cx.i, 4, false) {
        let sub = if everywhere {
            "Your other devices have been signed out."
        } else {
            "Your other devices stay signed in."
        };
        return finished(
            arena,
            cx,
            (IconKind::Lock, c.success),
            ("Your password is new", sub),
            ("Change it again", toggle(cx.i, 4)),
        );
    }
    let first = typed(arena, cx, 0, "");
    let second = typed(arena, cx, 1, "");
    let shown = flag(arena, cx.i, 2, false);
    let rules = analyze_password(&first);
    let differs = !second.is_empty() && first != second;
    let label = if rules.score < 3 {
        "Not strong enough yet"
    } else if second.is_empty() {
        "Type it once more"
    } else if differs {
        "The two are different"
    } else {
        "Save password"
    };
    let ready = rules.score >= 3 && first == second;
    let mut again = field(cx, 1, "Once more", &second)
        .password(!shown)
        .invalid(differs);
    if differs {
        again = again.hint("This is not the same password.");
    }
    let kids = vec![
        heading(
            arena,
            t,
            "Choose a new password",
            "A short sentence is easy to remember and hard to guess.",
            19.0,
        ),
        PasswordInput::new(&first)
            .label("New password")
            .field_id(key(cx.i, 0))
            .revealed(shown)
            .on_toggle_reveal(toggle(cx.i, 2))
            .show_rules(true)
            .build(arena, t),
        again.build(arena, t),
        Checkbox::from_bool(everywhere)
            .label("Sign out everywhere else")
            .on_click(toggle(cx.i, 3))
            .build(arena, t),
        Button::new(label)
            .full_width(true)
            .disabled(!ready)
            .on_click(toggle(cx.i, 4))
            .build(arena, t),
    ];
    let card = panel(arena, t, 16.0, kids);
    over_page(arena, cx, 420.0, card)
}

/// `(domain, company, icon)`.
const COMPANIES: [(&str, &str, IconKind); 3] = [
    ("kestrel.example", "Kestrel Air", IconKind::Plane),
    (
        "tidewater.example",
        "Tidewater Labs",
        IconKind::FlaskConical,
    ),
    ("oakrow.example", "Oak Row Books", IconKind::BookOpen),
];

fn company(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let mail = typed(arena, cx, 0, "ines@kestrel.example");
    let domain = mail.split_once('@').map_or("", |(_, d)| d).trim();
    let known = COMPANIES
        .iter()
        .find(|(d, ..)| d.eq_ignore_ascii_case(domain));
    if flag(arena, cx.i, 1, false) {
        let place = known.map_or("your account", |k| k.1);
        return finished(
            arena,
            cx,
            (known.map_or(IconKind::LogIn, |k| k.2), c.accent),
            (
                &format!("Opening {place}"),
                "This demo stops here. Your app would go to the login page now.",
            ),
            ("Go back", toggle(cx.i, 1)),
        );
    }
    let mut kids = vec![
        heading(
            arena,
            t,
            "Sign in with your work address",
            "We find the right way in for you.",
            19.0,
        ),
        field(cx, 0, "Work address", &mail)
            .placeholder("you@company.example")
            .build(arena, t),
    ];
    if let Some((_, name, icon)) = known {
        let line = vec![
            tile(arena, t, *icon, c.accent, 38.0),
            two_lines(arena, t, name, "Uses its own login page"),
            Icon::new(IconKind::BadgeCheck)
                .size(18.0)
                .color(c.success)
                .build(arena, t),
        ];
        let line = row(arena, 12.0, line);
        kids.push(
            div()
                .w_full()
                .p(12.0)
                .rounded(t.radius.md)
                .bg(c.accent_subtle)
                .child(line)
                .build(arena),
        );
    } else if domain.contains('.') {
        kids.push(
            PasswordInput::new("")
                .label("Password")
                .hint("We do not know this company, so use your password.")
                .build(arena, t),
        );
    }
    let label = match known {
        Some((_, name, _)) => format!("Continue to {name}"),
        None => "Sign in".to_string(),
    };
    kids.push(
        Button::new(label)
            .full_width(true)
            .disabled(!domain.contains('.'))
            .trailing_icon(IconKind::ArrowRight)
            .on_click(toggle(cx.i, 1))
            .build(arena, t),
    );
    kids.push(muted(
        arena,
        t,
        "Try tidewater.example, oakrow.example or any other address.",
    ));
    let card = panel(arena, t, 16.0, kids);
    over_page(arena, cx, 420.0, card)
}
