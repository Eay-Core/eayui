//! Settings: who holds which role in the team, and what the role allows.

use super::*;
use eayui_components::{SegmentOption, SegmentedControl, ui};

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

pub(super) fn roles(arena: &mut UiArena, cx: &Cx) -> NodeId {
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
            ui!(arena, t => Avatar(*name, custom_size: 34.0)),
            two_lines(arena, t, name, job),
            ui!(arena, t => Badge(ROLES[have[k]], tone: tone)),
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
    let card = ui!(arena, t =>
        Column(
            w_full,
            p: 16.0,
            gap: 12.0,
            rounded: t.radius.lg,
            bg: c.surface,
            border: (1.0, c.border),
            children: [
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
                SegmentedControl(options, role, full_width: true, disabled: last_owner),
                rule(arena, t),
                for (label, least) in RIGHTS {
                    let ok = role <= least;
                    let (icon, color) = if ok {
                        (IconKind::Check, c.success)
                    } else {
                        (IconKind::Minus, c.text_muted)
                    };
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Icon(icon, size: 16.0, color: color),
                            Text(label, color: if ok { c.text } else { c.text_muted }, size: 13.0),
                        ],
                    )
                }
            ],
        )
    );
    let left = vec![ui!(arena, t => Column(w_full, gap: 8.0, children: [..left]))];
    let kids = vec![
        heading(arena, t, "Team", "Four people share this workspace.", 20.0),
        split(arena, cx, (left, 1.0), (vec![card], 1.0)),
    ];
    page(arena, cx, kids)
}
