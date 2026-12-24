//! Team: who may do what, and a directory of faces.

use super::*;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (358, "team-members", "Members", "Members and Roles"),
            (BlockCategory::Team, "Access"),
            "Invite somebody, change a role, or take a person out.",
            "The owner cannot be removed, and an address without an @ is not sent. Removing can be undone.",
            &["avatar", "text-input", "badge", "button"],
        ),
        members,
    ),
    (
        entry(
            (
                359,
                "team-directory",
                "Directory",
                "Directory with Profiles",
            ),
            (BlockCategory::Team, "Directories"),
            "Faces by team, and the person you choose in full.",
            "Says who is awake right now, so nobody is called at four in the morning.",
            &["avatar", "badge", "button"],
        ),
        directory,
    ),
];

const ROLES: [&str; 3] = ["Can view", "Can edit", "Admin"];
const ROLES_OF: [&str; 4] = ["Founder", "Potter", "Buyer", "Care"];
const MEMBERS: [(&str, &str, usize); 4] = [
    ("Ida Holm", "ida@lantern.shop", 2),
    ("Marek Dvorak", "marek@lantern.shop", 1),
    ("Sofia Conti", "sofia@lantern.shop", 1),
    ("Ben Adeyemi", "ben@lantern.shop", 0),
];

fn members(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let gone: Vec<bool> = (0..MEMBERS.len())
        .map(|k| flag(arena, cx.i, 4 + k as u64, false))
        .collect();
    let invited = flag(arena, cx.i, 9, false);
    let mail = typed(arena, cx, 8, "");
    let here = gone.iter().filter(|g| !**g).count() + usize::from(invited);
    let good = super::account::is_address(mail.trim());

    let title = heading(
        arena,
        t,
        "People",
        &format!("{here} of 10 places used"),
        20.0,
    );
    let mut kids = vec![title];
    if invited {
        let note = vec![
            tile(arena, t, IconKind::Mail, c.success, 34.0),
            two_lines(arena, t, mail.trim(), "Invited just now, can view"),
            button(arena, t, "Take back", ButtonVariant::Ghost, toggle(cx.i, 9)),
        ];
        kids.push(row(arena, 12.0, note));
    } else {
        arena.set_auto_field_submit(key(cx.i, 8), true, good.then(|| toggle(cx.i, 9).id()));
        let input = TextInput::new(&mail)
            .placeholder("name@company.com")
            .field_id(key(cx.i, 8))
            .build(arena, t);
        let send = Button::new("Invite")
            .leading_icon(IconKind::UserPlus)
            .disabled(!good)
            .on_click(toggle(cx.i, 9))
            .build(arena, t);
        kids.push(row(arena, 8.0, vec![input, send]));
    }
    kids.push(rule(arena, t));
    for (k, (name, mail, role)) in MEMBERS.iter().enumerate() {
        let who = face(arena, t, name, 36.0);
        if gone[k] {
            let words = two_lines(arena, t, name, "Removed, and signed out everywhere");
            let act = toggle(cx.i, 4 + k as u64);
            let undo = button(arena, t, "Undo", ButtonVariant::Outline, act);
            let line = row(arena, 12.0, vec![who, words, undo]);
            kids.push(div().w_full().opacity(0.6).child(line).build(arena));
            continue;
        }
        // A narrow row has no room for the whole address.
        let mail = if cx.narrow() { ROLES_OF[k] } else { mail };
        let words = two_lines(arena, t, name, mail);
        let role = pick(arena, cx.i, k as u64, ROLES.len(), *role);
        let mut line = vec![who, words];
        if k == 0 {
            line.push(badge(arena, t, "Owner", BadgeTone::Accent));
        } else {
            let next = set(cx.i, k as u64, (role + 1) % ROLES.len());
            line.push(button(arena, t, ROLES[role], ButtonVariant::Outline, next));
            line.push(
                Button::new("")
                    .a11y_label(format!("Remove {name}"))
                    .leading_icon(IconKind::Trash)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .on_click(toggle(cx.i, 4 + k as u64))
                    .build(arena, t),
            );
        }
        kids.push(row(arena, 10.0, line));
    }
    let card = panel(arena, t, 14.0, kids);
    over_page(arena, cx, 540.0, card)
}

const TEAMS: [&str; 4] = ["Everyone", "Workshop", "Shop", "Care"];
/// Name, what they do, team, hours from Greenwich, city, and what to ask them.
type Person = (
    &'static str,
    &'static str,
    usize,
    i32,
    &'static str,
    &'static str,
);
const PEOPLE: [Person; 8] = [
    (
        "Marek Dvorak",
        "Potter",
        1,
        1,
        "Prague",
        "Glazes, cracks and why the kiln is late",
    ),
    (
        "Ida Holm",
        "Founder",
        2,
        1,
        "Aarhus",
        "Anything nobody else knows",
    ),
    (
        "Sofia Conti",
        "Buyer",
        2,
        1,
        "Turin",
        "Clay, cork and good cable",
    ),
    (
        "Kenji Mori",
        "Metalwork",
        1,
        9,
        "Osaka",
        "Stems, joints and the tall lamp",
    ),
    (
        "Ben Adeyemi",
        "Customer care",
        3,
        0,
        "Leeds",
        "Broken shades and lost parcels",
    ),
    (
        "Lucia Vega",
        "Photos",
        2,
        -5,
        "Bogotá",
        "Pictures, light and the website",
    ),
    (
        "Tove Berg",
        "Repairs",
        3,
        1,
        "Malmö",
        "Bringing a lamp back to life",
    ),
    (
        "Sam Whitlock",
        "Packing",
        1,
        0,
        "Leeds",
        "Boxes without plastic",
    ),
];
/// The hour in Greenwich in this demo.
const HOUR: i32 = 13;

fn directory(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let team = pick(arena, cx.i, 0, TEAMS.len(), 0);
    let shown: Vec<usize> = (0..PEOPLE.len())
        .filter(|k| team == 0 || PEOPLE[*k].2 == team)
        .collect();
    let mut now = pick(arena, cx.i, 1, PEOPLE.len(), 0);
    if !shown.contains(&now) {
        now = shown[0];
    }
    let awake = |hours: i32| (8..19).contains(&(HOUR + hours).rem_euclid(24));

    let title = heading(
        arena,
        t,
        "The people here",
        "Eight of us, in six cities",
        21.0,
    );
    let teams = TEAMS
        .iter()
        .enumerate()
        .map(|(k, s)| chip(arena, t, s, k == team, set(cx.i, 0, k)))
        .collect();
    let teams = wrapped(arena, 6.0, teams);
    let mut tiles = Vec::new();
    for line in shown.chunks(if cx.narrow() { 1 } else { 2 }) {
        let mut pair = Vec::new();
        for &k in line {
            let (name, job, ..) = PEOPLE[k];
            let who = face(arena, t, name, 40.0);
            let words = two_lines(arena, t, name, job);
            let card = choice(
                arena,
                t,
                (name, k == now),
                vec![who, words],
                set(cx.i, 1, k),
            );
            pair.push(column(arena, 1.0, 0.0, vec![card]));
        }
        if pair.len() == 1 && !cx.narrow() {
            pair.push(column(arena, 1.0, 0.0, Vec::new()));
        }
        tiles.push(row(arena, 10.0, pair));
    }
    let tiles = div().col().w_full().gap(10.0).children(tiles).build(arena);

    let (name, job, group_of, hours, city, ask) = PEOPLE[now];
    let up = awake(hours);
    let clock = format!("{}:20 in {city}", (HOUR + hours).rem_euclid(24));
    let mut facts = Vec::new();
    for (icon, words) in [
        (IconKind::Users, TEAMS[group_of].to_string()),
        (IconKind::Clock, clock),
        (IconKind::MessageCircle, ask.to_string()),
    ] {
        let icon = Icon::new(icon)
            .size(15.0)
            .color(c.text_muted)
            .build(arena, t);
        let words = text(arena, words, c.text_secondary, 13.0);
        let words = div()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .child(words)
            .build(arena);
        facts.push(row(arena, 10.0, vec![icon, words]));
    }
    let facts = div().col().w_full().gap(10.0).children(facts).build(arena);
    let state = if up {
        badge(arena, t, "Awake", BadgeTone::Success)
    } else {
        badge(arena, t, "Asleep", BadgeTone::Neutral)
    };
    let who = face(arena, t, name, 64.0);
    let first = name.split(' ').next().unwrap_or(name);
    let top = spread(arena, vec![who, state]);
    let title2 = heading(arena, t, name, job, 19.0);
    let wrote = flag(arena, cx.i, 8 + now as u64, false);
    let write = Button::new(if wrote {
        "Said hello".to_string()
    } else if up {
        format!("Say hello to {first}")
    } else {
        format!("Leave {first} a note")
    })
    .leading_icon(if wrote {
        IconKind::Check
    } else {
        IconKind::MessageCircle
    })
    .variant(if wrote {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Primary
    })
    .full_width(true)
    .on_click(toggle(cx.i, 8 + now as u64))
    .build(arena, t);
    let card = panel(arena, t, 16.0, vec![top, title2, facts, write]);
    let body = split(arena, cx, (vec![tiles], 1.7), (vec![card], 1.0));
    page(arena, cx, vec![title, teams, body])
}
