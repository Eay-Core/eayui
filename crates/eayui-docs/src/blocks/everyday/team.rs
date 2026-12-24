//! Team: who may do what, and a directory of faces.

use super::*;
use eayui_components::ui;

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
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 12.0,
                children: [
                    tile(arena, t, IconKind::Mail, c.success, 34.0),
                    two_lines(arena, t, mail.trim(), "Invited just now, can view"),
                    Button(
                        "Take back",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: toggle(cx.i, 9),
                    ),
                ],
            )
        ));
    } else {
        arena.set_auto_field_submit(key(cx.i, 8), true, good.then(|| toggle(cx.i, 9).id()));
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    TextInput(&mail, placeholder: "name@company.com", field_id: key(cx.i, 8)),
                    Button(
                        "Invite",
                        leading_icon: IconKind::UserPlus,
                        disabled: !good,
                        on_click: toggle(cx.i, 9),
                    ),
                ],
            )
        ));
    }
    kids.push(rule(arena, t));
    for (k, (name, mail, role)) in MEMBERS.iter().enumerate() {
        let who = ui!(arena, t => Avatar(*name, custom_size: 36.0));
        if gone[k] {
            let act = toggle(cx.i, 4 + k as u64);
            kids.push(ui!(arena, t =>
                Container(
                    w_full,
                    opacity: 0.6,
                    child: Row(
                        w_full,
                        items_center,
                        gap: 12.0,
                        children: [
                            who,
                            two_lines(arena, t, name, "Removed, and signed out everywhere"),
                            Button(
                                "Undo",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                on_click: act,
                            ),
                        ],
                    ),
                )
            ));
            continue;
        }
        // A narrow row has no room for the whole address.
        let mail = if cx.narrow() { ROLES_OF[k] } else { mail };
        let role = pick(arena, cx.i, k as u64, ROLES.len(), *role);
        kids.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    who,
                    two_lines(arena, t, name, mail),
                    if k == 0 {
                        Badge("Owner", tone: BadgeTone::Accent)
                    } else {
                        let next = set(cx.i, k as u64, (role + 1) % ROLES.len());
                        Button(
                            ROLES[role],
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            on_click: next,
                        ),
                        Button(
                            "",
                            a11y_label: format!("Remove {name}"),
                            leading_icon: IconKind::Trash,
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            on_click: toggle(cx.i, 4 + k as u64),
                        ),
                    }
                ],
            )
        ));
    }
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 14.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [..kids],
        )
    );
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
    let teams = ui!(arena, t =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 6.0,
            children: [
                for (k, s) in TEAMS.iter().enumerate() {
                    chip(arena, t, s, k == team, set(cx.i, 0, k))
                }
            ],
        )
    );
    let mut tiles = Vec::new();
    for line in shown.chunks(if cx.narrow() { 1 } else { 2 }) {
        let mut pair = Vec::new();
        for &k in line {
            let (name, job, ..) = PEOPLE[k];
            let who = ui!(arena, t => Avatar(name, custom_size: 40.0));
            let words = two_lines(arena, t, name, job);
            pair.push(ui!(arena, t =>
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 0.0,
                    children: [
                        choice(arena, t, (name, k == now), vec![who, words], set(cx.i, 1, k)),
                    ],
                )
            ));
        }
        if pair.len() == 1 && !cx.narrow() {
            pair.push(ui!(arena, t => Column(grow: 1.0, basis_0, min_w: 0.0, gap: 0.0)));
        }
        tiles.push(ui!(arena, t => Row(w_full, items_center, gap: 10.0, children: [..pair])));
    }
    let tiles = ui!(arena, t => Column(w_full, gap: 10.0, children: [..tiles]));

    let (name, job, group_of, hours, city, ask) = PEOPLE[now];
    let up = awake(hours);
    let clock = format!("{}:20 in {city}", (HOUR + hours).rem_euclid(24));
    let first = name.split(' ').next().unwrap_or(name);
    let wrote = flag(arena, cx.i, 8 + now as u64, false);
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 16.0,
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
                        Avatar(name, custom_size: 64.0),
                        if up {
                            Badge("Awake", tone: BadgeTone::Success)
                        } else {
                            Badge("Asleep", tone: BadgeTone::Neutral)
                        }
                    ],
                ),
                heading(arena, t, name, job, 19.0),
                Column(
                    w_full,
                    gap: 10.0,
                    children: [
                        for (icon, words) in [
                            (IconKind::Users, TEAMS[group_of].to_string()),
                            (IconKind::Clock, clock),
                            (IconKind::MessageCircle, ask.to_string()),
                        ] {
                            Row(
                                w_full,
                                items_center,
                                gap: 10.0,
                                children: [
                                    Icon(icon, size: 15.0, color: c.text_muted),
                                    Container(
                                        grow: 1.0,
                                        basis_0,
                                        min_w: 0.0,
                                        child: Text(words, color: c.text_secondary, size: 13.0),
                                    ),
                                ],
                            )
                        }
                    ],
                ),
                Button(
                    if wrote {
                        "Said hello".to_string()
                    } else if up {
                        format!("Say hello to {first}")
                    } else {
                        format!("Leave {first} a note")
                    },
                    leading_icon: if wrote { IconKind::Check } else { IconKind::MessageCircle },
                    variant: if wrote { ButtonVariant::Outline } else { ButtonVariant::Primary },
                    full_width: true,
                    on_click: toggle(cx.i, 8 + now as u64),
                ),
            ],
        )
    );
    let body = split(arena, cx, (vec![tiles], 1.7), (vec![card], 1.0));
    page(arena, cx, vec![title, teams, body])
}
