//! Discussion: a comment thread and review remarks on a document.

use super::*;
use eayui_components::{SegmentOption, SegmentedControl, SegmentedSize, TextArea, ui};

pub(super) const FAMILY: Family = &[
    (
        entry(
            (306, "discussion-thread", "Comment Thread", "Comment Thread"),
            (BlockCategory::Discussion, "Threads"),
            "Comments with likes, folded replies and a sort switch.",
            "Sorting reorders the comments with a layout animation, because each one has a stable key. Replies stay folded until asked for.",
            &["avatar", "text-area", "segmented-control"],
        ),
        thread,
    ),
    (
        entry(
            (
                307,
                "discussion-remarks",
                "Margin Remarks",
                "Margin Remarks",
            ),
            (BlockCategory::Discussion, "Margin notes"),
            "A draft with remarks in the margin that can be settled one by one.",
            "Choosing a remark highlights its paragraph. Settled remarks fade and the counter shows what is still open.",
            &["avatar", "badge", "button"],
        ),
        remarks,
    ),
];

/// `(author, when, text, likes, replies)`.
type Comment = (
    &'static str,
    &'static str,
    &'static str,
    usize,
    &'static [(&'static str, &'static str)],
);

const COMMENTS: [Comment; 3] = [
    (
        "Hana Okafor",
        "2 h ago",
        "The new trail signs are lovely, but the one at the second bridge points the wrong way.",
        14,
        &[
            (
                "Park office",
                "Thank you. Someone will turn it around tomorrow morning.",
            ),
            ("Leo Brandt", "That explains my extra four kilometres."),
        ],
    ),
    (
        "Samir Haddad",
        "5 h ago",
        "Could we keep the lower path open during the works? It is the only one a pram can manage.",
        31,
        &[(
            "Park office",
            "Yes, it stays open. We will put that on the map.",
        )],
    ),
    (
        "Greta Moen",
        "Yesterday",
        "Saw two kingfishers near the mill pond around seven.",
        22,
        &[],
    ),
];

fn thread(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let sort = pick(arena, cx.i, 0, 2, 0);
    let mut order: Vec<usize> = (0..COMMENTS.len()).collect();
    if sort == 1 {
        order.sort_by_key(|&k| std::cmp::Reverse(COMMENTS[k].3));
    }
    let tabs = ["Newest", "Most liked"]
        .iter()
        .enumerate()
        .map(|(k, l)| SegmentOption::new(l, set(cx.i, 0, k)));
    let head = ui!(arena, t =>
        Row(
            w_full,
            items_center,
            justify_between,
            gap: 12.0,
            children: [
                Text("3 comments", color: c.text, size: 18.0, weight: SemiBold),
                SegmentedControl(tabs, sort, size: SegmentedSize::Sm),
            ],
        )
    );
    let write = ui!(arena, t => TextArea("", placeholder: "Add to the conversation", min_rows: 2));
    let mut kids = vec![head, write];
    for k in order {
        kids.push(comment(arena, cx, k));
    }
    page(arena, cx, kids)
}

fn comment(arena: &mut UiArena, cx: &Cx, k: usize) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let (author, when, copy, likes, replies) = COMMENTS[k];
    let liked = flag(arena, cx.i, 2 + k as u64, k == 1);
    let open = flag(arena, cx.i, 8 + k as u64, k == 0);
    ui!(arena, t =>
        Row(
            w_full,
            items_start,
            gap: 12.0,
            layout_key: key(cx.i, 20 + k as u64),
            children: [
                Avatar(author, custom_size: 34.0),
                Column(
                    grow: 1.0,
                    basis_0,
                    min_w: 0.0,
                    gap: 8.0,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Text(author, color: c.text, size: 13.0, weight: SemiBold),
                                Text(when, color: c.text_muted, size: 12.0),
                            ],
                        ),
                        Text(copy, color: c.text_secondary, size: 13.5),
                        Row(
                            items_center,
                            gap: 4.0,
                            children: [
                                Button(
                                    format!("{}", likes + usize::from(liked)),
                                    a11y_label: format!("Like the comment by {author}"),
                                    variant: if liked {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    size: ButtonSize::Xs,
                                    leading_icon: IconKind::Heart,
                                    on_click: toggle(cx.i, 2 + k as u64),
                                ),
                                if !replies.is_empty() {
                                    let label = if open {
                                        "Hide replies".to_string()
                                    } else {
                                        let s = if replies.len() == 1 {
                                            "reply"
                                        } else {
                                            "replies"
                                        };
                                        format!("{} {s}", replies.len())
                                    };
                                    Button(
                                        label,
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Xs,
                                        leading_icon: IconKind::MessageCircle,
                                        on_click: toggle(cx.i, 8 + k as u64),
                                    )
                                }
                            ],
                        ),
                        if open {
                            for (who, what) in replies {
                                Row(
                                    w_full,
                                    pl: 12.0,
                                    border_sides: eayui_core::BorderSides::only(
                                        0.0,
                                        0.0,
                                        0.0,
                                        2.0,
                                        c.border_strong,
                                    ),
                                    child: Row(
                                        w_full,
                                        items_center,
                                        gap: 10.0,
                                        children: [
                                            Avatar(*who, custom_size: 24.0),
                                            two_lines(arena, t, who, what),
                                        ],
                                    ),
                                )
                            }
                        }
                    ],
                ),
            ],
        )
    )
}

/// `(paragraph, reviewer, remark)`.
const DRAFT: [(&str, &str, &str); 3] = [
    (
        "The night market opens at dusk on the first Saturday of the month, along the canal between the two footbridges.",
        "Noor Aziz",
        "Can we name the bridges? Visitors will not know which two.",
    ),
    (
        "Stalls are free for neighbours. Everyone else pays a small fee that goes to the lamp fund.",
        "Emil Sand",
        "How small? A number would save us forty emails.",
    ),
    (
        "If it rains we move under the railway arches, and the soup gets more popular.",
        "Noor Aziz",
        "Keep this line exactly as it is.",
    ),
];

fn remarks(arena: &mut UiArena, cx: &Cx) -> NodeId {
    let (t, c) = (cx.t, &cx.t.colors);
    let at = pick(arena, cx.i, 0, DRAFT.len(), 0);
    let done: Vec<bool> = (0..DRAFT.len())
        .map(|k| flag(arena, cx.i, 4 + k as u64, k == 2))
        .collect();
    let open = done.iter().filter(|d| !**d).count();

    let mut left = vec![ui!(arena, t =>
        Text("Night market, first draft", color: c.text, size: 20.0, weight: SemiBold)
    )];
    let mut right = Vec::new();
    for (k, (copy, who, remark)) in DRAFT.iter().enumerate() {
        let on = at == k && !done[k];
        left.push(ui!(arena, t =>
            Column(
                w_full,
                p: 12.0,
                rounded: t.radius.md,
                bg: if on { c.warning.with_alpha(0.16) } else { c.canvas },
                hover_bg: c.hover,
                cursor: CursorStyle::Pointer,
                on_click: set(cx.i, 0, k),
                child: Text(*copy, color: c.text, size: 14.0),
            )
        ));
        right.push(ui!(arena, t =>
            Column(
                w_full,
                p: 12.0,
                gap: 8.0,
                rounded: t.radius.md,
                bg: c.surface,
                border: (1.0, if on { c.warning } else { c.border }),
                opacity: if done[k] { 0.55 } else { 1.0 },
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 10.0,
                        children: [
                            Avatar(*who, custom_size: 26.0),
                            two_lines(arena, t, who, &format!("Paragraph {}", k + 1)),
                            Button(
                                if done[k] { "Settled" } else { "Settle" },
                                variant: if done[k] {
                                    ButtonVariant::Ghost
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Xs,
                                leading_icon: IconKind::Check,
                                on_click: toggle(cx.i, 4 + k as u64),
                            ),
                        ],
                    ),
                    Text(*remark, color: c.text_secondary, size: 13.0),
                ],
            )
        ));
    }
    right.insert(
        0,
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                gap: 12.0,
                children: [
                    Text("Remarks", color: c.text, size: 14.0, weight: Medium),
                    if open == 0 {
                        Badge("All settled", tone: BadgeTone::Success)
                    } else {
                        Badge(&format!("{open} open"), tone: BadgeTone::Warning)
                    }
                ],
            )
        ),
    );
    let kids = vec![split(arena, cx, (left, 1.2), (right, 1.0))];
    page(arena, cx, kids)
}
