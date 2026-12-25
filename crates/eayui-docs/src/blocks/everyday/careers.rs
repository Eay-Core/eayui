//! Careers: open jobs with filters, and one job with its form.

use super::*;
use eayui_components::Switch;

pub(super) const FAMILY: Family = &[
    (
        entry(
            (387, "careers-openings", "Open Jobs", "Open Jobs by Team"),
            (BlockCategory::Careers, "Job lists"),
            "Pick a team, hide the jobs on site, and open a job to read it.",
            "The count on each team follows the switch, so nobody opens an empty list. One job is open at a time and keeps its place in the list.",
            &["switch", "badge", "button"],
        ),
        openings,
    ),
    (
        entry(
            (388, "careers-apply", "Apply", "One Job and Its Form"),
            (BlockCategory::Careers, "Applying"),
            "What the job is on the left, a short form on the right.",
            "The button says what is still missing. The questions are few on purpose: a name, an address, one link and a reason.",
            &["text-input", "button", "badge"],
        ),
        apply,
    ),
];

const TEAMS: [&str; 4] = ["All teams", "Workshop", "Shop", "Software"];
/// `(team, title, place, remote, hours, summary)`.
const JOBS: [(usize, &str, &str, bool, &str, &str); 6] = [
    (
        1,
        "Glass blower",
        "Bergen",
        false,
        "Full time",
        "You run the small furnace and teach one apprentice a year.",
    ),
    (
        1,
        "Lamp repairer",
        "Bergen",
        false,
        "Three days",
        "Old lamps come in, working lamps go out. You decide what can be saved.",
    ),
    (
        2,
        "Shop keeper",
        "Lisbon",
        false,
        "Full time",
        "Open the door, know the regulars, and say so when a lamp does not fit a room.",
    ),
    (
        2,
        "Letters and refunds",
        "Anywhere",
        true,
        "Half time",
        "You answer the mail. No scripts, and refunds up to €200 are yours to give.",
    ),
    (
        3,
        "Rust engineer",
        "Anywhere",
        true,
        "Full time",
        "The stock system, the shop windows and the label printer all run on your code.",
    ),
    (
        3,
        "Product designer",
        "Anywhere",
        true,
        "Four days",
        "From the paper box to the order page, one person draws all of it.",
    ),
];

fn openings(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let team = pick(arena, cx.i, 0, TEAMS.len(), 0);
    let remote = flag(arena, cx.i, 1, false);
    // 0 is no job, so a click on the open one closes it.
    let open = pick(arena, cx.i, 2, JOBS.len() + 1, 1);
    let fits =
        |team: usize, job: usize| (team == 0 || JOBS[job].0 == team) && (!remote || JOBS[job].3);
    let count = |team: usize| (0..JOBS.len()).filter(|&k| fits(team, k)).count();

    let mut kids = vec![
        heading(
            arena,
            t,
            "Make lamps with us",
            "Thirty-one people, two workshops, and lunch at one long table.",
            26.0,
        ),
        ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_center,
                gap: 8.0,
                children: [
                    for (k, name) in TEAMS.iter().enumerate() {
                        chip(arena, t, &format!("{name} {}", count(k)), team == k, set(cx.i, 0, k))
                    }
                    Switch("Remote only", remote, on_click: toggle(cx.i, 1)),
                ],
            )
        ),
    ];
    let found: Vec<usize> = (0..JOBS.len()).filter(|&k| fits(team, k)).collect();
    if found.is_empty() {
        kids.push(heading(
            arena,
            t,
            "Nothing here right now",
            "This team works on site. Turn the switch off to see its jobs.",
            15.0,
        ));
    }
    for k in found {
        let (kind, title, place, _, hours, summary) = JOBS[k];
        let on = open == k + 1;
        let icon = [IconKind::Hammer, IconKind::Store, IconKind::Code][kind - 1];
        let row = vec![
            tile(arena, t, icon, c.accent, 36.0),
            two_lines(arena, t, title, &format!("{place} · {hours}")),
            ui!(arena, t =>
                Icon(
                    if on { IconKind::ChevronUp } else { IconKind::ChevronDown },
                    size: 15.0,
                    color: c.text_muted,
                )
            ),
        ];
        kids.push(choice(
            arena,
            t,
            (title, on),
            row,
            set(cx.i, 2, if on { 0 } else { k + 1 }),
        ));
        if on {
            kids.push(ui!(arena, t =>
                Column(
                    w_full,
                    items_start,
                    px: 14.0,
                    gap: 12.0,
                    children: [
                        Text(summary, color: c.text_secondary, size: 13.5),
                        Button("Read more and apply", size: ButtonSize::Sm),
                    ],
                )
            ));
        }
    }
    page(arena, cx, kids)
}

const DAYS: [(&str, &str); 3] = [
    (
        "Morning",
        "Orders and labels, with the two people who pack.",
    ),
    ("Midday", "The long table. Nobody talks about tickets."),
    ("Afternoon", "Your own project, with no meetings after two."),
];

fn apply(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    if flag(arena, cx.i, 5, false) {
        return finished(
            arena,
            cx,
            (IconKind::Send, c.success),
            (
                "We have your letter",
                "Two people read it, and you hear from us by Friday.",
            ),
            ("Write another", toggle(cx.i, 5)),
        );
    }
    let name = typed(arena, cx, 0, "");
    let mail = typed(arena, cx, 1, "");
    let link = typed(arena, cx, 2, "");
    let why = typed(arena, cx, 3, "");
    let missing = if name.trim().is_empty() {
        Some("Add your name")
    } else if !is_mail(&mail) {
        Some("Add your email")
    } else if why.trim().is_empty() {
        Some("Tell us why")
    } else {
        None
    };

    let mut left = vec![
        ui!(arena, t =>
            Row(
                wrap,
                gap: 6.0,
                children: [
                    Badge("Software", tone: BadgeTone::Accent),
                    Badge("Anywhere"),
                    Badge("€62,000 to €74,000"),
                ],
            )
        ),
        heading(
            arena,
            t,
            "Rust engineer",
            "The stock system, the shop windows and the label printer all run on your code.",
            24.0,
        ),
        ui!(arena, t =>
            Text("A day here", color: c.text_muted, size: 12.0, weight: Medium)
        ),
    ];
    for (part, words) in DAYS {
        left.push(ui!(arena, t =>
            Row(
                w_full,
                items_start,
                gap: 12.0,
                children: [
                    Container(
                        w: 78.0,
                        shrink_0,
                        child: Text(part, color: c.text, size: 13.0, weight: Medium),
                    ),
                    Column(
                        grow: 1.0,
                        basis_0,
                        min_w: 0.0,
                        child: Text(words, color: c.text_secondary, size: 13.0),
                    ),
                ],
            )
        ));
    }
    let fields = [
        field(cx, 0, "Name", &name).placeholder("Robin Vale"),
        field(cx, 1, "Email", &mail).placeholder("robin@mill.lane"),
        field(cx, 2, "Something you made", &link).placeholder("A link, if there is one"),
        field(cx, 3, "Why lamps?", &why).placeholder("One sentence is fine"),
    ]
    .map(|f| f.build(arena, t));
    let mut send = Button::new(missing.unwrap_or("Send"))
        .full_width(true)
        .disabled(missing.is_some());
    if missing.is_none() {
        send = send.on_click(toggle(cx.i, 5));
    }
    let send = send.build(arena, t);
    let form = card(arena, cx, fields.into_iter().chain([send]).collect());
    let body = split(arena, cx, (left, 1.2), (vec![form], 1.0));
    page(arena, cx, vec![body])
}
