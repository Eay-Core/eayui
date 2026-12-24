use super::PreviewState;
use super::scroll_gestures_state::*;
use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, DismissAction, DismissDirection,
    Dismissible, Icon, IconKind, RefreshIndicator, RefreshState, ReorderableItem,
    ReorderableListView, SliverAppBar, SliverAppBarMode, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

const SPRINT_TASKS: [(&str, &str, BadgeTone); 5] = [
    ("GPU Spring Physics Engine", "Core", BadgeTone::Accent),
    ("SliverAppBar Collapse Curve", "Scroll", BadgeTone::Success),
    ("Swipe-to-Dismiss Threshold", "Gesture", BadgeTone::Warning),
    ("WASM Bundle Cache Busting", "Build", BadgeTone::Neutral),
    ("Keyboard Focus Ring Pass", "A11y", BadgeTone::Accent),
];

const INBOX_ITEMS: [(&str, &str, &str); 4] = [
    (
        "Design Review: Layout & Views",
        "Nadia · 2m ago",
        "Approved all 6 Flutter layout primitives.",
    ),
    (
        "CI Pipeline #482 Passed",
        "BuildBot · 14m ago",
        "wasm32-unknown-unknown release compiled cleanly.",
    ),
    (
        "Theme Token Contrast Audit",
        "Raka · 1h ago",
        "All 7 monochrome palettes meet WCAG AA.",
    ),
    (
        "Weekly Sprint Summary",
        "System · 3h ago",
        "100 components indexed across 5 categories.",
    ),
];

/// Builds live interactive hero previews for the 4 Flutter scroll & gesture primitives.
pub(super) fn build_scroll_gestures_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let sg = &state.scroll_gestures;
    match id {
        ComponentId::ReorderableListView => Some(preview_reorderable(arena, theme, sg)),
        ComponentId::SliverAppBar => Some(preview_sliver_app_bar(arena, theme, sg)),
        ComponentId::Dismissible => Some(preview_dismissible(arena, theme, sg)),
        ComponentId::RefreshIndicator => Some(preview_refresh_indicator(arena, theme, sg)),
        _ => None,
    }
}

fn preview_reorderable(arena: &mut UiArena, t: &EayTheme, sg: &ScrollGesturesDemoState) -> NodeId {
    let c = &t.colors;

    let items: Vec<ReorderableItem> = sg
        .reorder_order
        .iter()
        .enumerate()
        .map(|(pos, &task_id)| {
            let (title, tag, tone) = SPRINT_TASKS[task_id];
            let body = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Badge(format!("#{}", pos + 1), tone: BadgeTone::Neutral),
                                Text(
                                    title,
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: Medium,
                                ),
                            ],
                        ),
                        Badge(tag, tone: tone),
                    ],
                )
            );
            ReorderableItem::new(task_id as u64 + 1, body).with_step_actions(
                crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::ReorderUp(task_id))),
                crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::ReorderDown(task_id))),
            )
        })
        .collect();

    ui!(arena, t =>
        Column(
            items_center,
            gap: t.space.sm,
            children: [
                Row(
                    w: 440.0,
                    items_center,
                    justify_between,
                    children: [
                        Row(
                            items_center,
                            gap: 6.0,
                            children: [
                                Button(
                                    if sg.reorder_show_handles {
                                        "Handles: On"
                                    } else {
                                        "Handles: Off"
                                    },
                                    variant: if sg.reorder_show_handles {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                        crate::SgMsg::ReorderHandles,
                                    )),
                                ),
                                Button(
                                    "Reset Order",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                        crate::SgMsg::ReorderReset,
                                    )),
                                ),
                            ],
                        ),
                        Text(
                            "Drag vertically or use arrows",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                ),
                ReorderableListView(
                    items,
                    on_drag: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::ReorderDrag)),
                    dragging_index: sg.reorder_drag_visual,
                    show_handles: sg.reorder_show_handles,
                    width: 440.0,
                    scroll_id: SCROLL_SG_REORDER_HERO,
                ),
            ],
        )
    )
}

fn preview_sliver_app_bar(
    arena: &mut UiArena,
    t: &EayTheme,
    sg: &ScrollGesturesDemoState,
) -> NodeId {
    let c = &t.colors;
    let modes = [
        ("Pinned", SliverAppBarMode::Pinned),
        ("Floating", SliverAppBarMode::Floating),
        ("Stretch", SliverAppBarMode::Stretch),
    ];

    let snaps = ["Live Scroll", "Expanded 0%", "Half 50%", "Collapsed 100%"];

    let scroll_override = match sg.sliver_snap_idx {
        1 => Some(0.0),
        2 => Some(44.0),
        3 => Some(96.0),
        _ => None,
    };

    let releases = [
        (
            "v0.45 · Scroll & Gestures",
            "Added ReorderableListView, SliverAppBar, Dismissible & RefreshIndicator.",
        ),
        (
            "v0.44 · Layout & Views",
            "Added ListView, GridView, Wrap, Stack, PageView & MasonryGrid.",
        ),
        (
            "v0.43 · Examples Audit",
            "Completed dedicated Examples & Variants across the entire catalog.",
        ),
        (
            "v0.42 · Field & Tabs",
            "Compositional FieldSet, FieldError, and line-variant Tabs.",
        ),
        (
            "v0.41 · Questionnaire",
            "Multi-step single/multi-choice & freeform wizard primitive.",
        ),
        (
            "v0.40 · Item & InputGroup",
            "Flexible media list rows and inline/block input addons.",
        ),
        (
            "v0.39 · Theme Studio",
            "7 monochrome base palettes with live GPU contrast checking.",
        ),
        (
            "v0.38 · Instanced SDF",
            "120 FPS WebGPU & native Metal/Vulkan rendering pipeline.",
        ),
    ];
    let cards: Vec<NodeId> = releases
        .into_iter()
        .map(|(ver, desc)| {
            ui!(arena, t =>
                Column(
                    w_full,
                    p: 10.0,
                    gap: 3.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(ver, color: c.text, size: t.type_scale.small, weight: SemiBold),
                        Text(desc, color: c.text_muted, size: t.type_scale.caption),
                    ],
                )
            )
        })
        .collect();

    ui!(arena, t =>
        Column(
            items_center,
            gap: t.space.sm,
            children: [
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        for (i, (lbl, mode)) in modes.into_iter().enumerate() {
                            Button(
                                lbl,
                                variant: if sg.sliver_mode == mode {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::SliverMode(
                                    i,
                                ))),
                            )
                        }
                        Button(
                            if sg.sliver_banner { "Banner: On" } else { "Banner: Off" },
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::SliverBanner)),
                        ),
                    ],
                ),
                Row(
                    wrap,
                    gap: 4.0,
                    children: [
                        for (i, lbl) in snaps.into_iter().enumerate() {
                            Button(
                                lbl,
                                variant: if sg.sliver_snap_idx == i {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::SliverSnap(
                                    i,
                                ))),
                            )
                        }
                    ],
                ),
                SliverAppBar(
                    "Release Notes",
                    SCROLL_SG_SLIVER_HERO,
                    cards,
                    subtitle: "Scroll inside the viewport to watch the sticky header collapse smoothly.",
                    mode: sg.sliver_mode,
                    expanded_height: 132.0,
                    collapsed_height: 46.0,
                    viewport_height: 286.0,
                    width: 440.0,
                    leading: Icon(IconKind::Sparkles, size: 14.0, color: c.accent),
                    action: Badge("v0.45", tone: BadgeTone::Accent),
                    accent_banner: sg.sliver_banner,
                    scroll_override: scroll_override,
                ),
            ],
        )
    )
}

fn preview_dismissible(arena: &mut UiArena, t: &EayTheme, sg: &ScrollGesturesDemoState) -> NodeId {
    let c = &t.colors;
    let dirs = [
        ("Both Sides", DismissDirection::Horizontal),
        ("Right Only", DismissDirection::StartToEnd),
        ("Left Only", DismissDirection::EndToStart),
    ];

    let mut rows = Vec::new();
    for (idx, &(title, meta, snippet)) in INBOX_ITEMS.iter().enumerate() {
        if let Some(dir) = sg.dismiss_removed[idx] {
            let (lbl, tone) = match dir {
                DismissDirection::StartToEnd => {
                    (format!("Archived \"{title}\""), BadgeTone::Success)
                }
                _ => (format!("Deleted \"{title}\""), BadgeTone::Danger),
            };
            rows.push(ui!(arena, t =>
                Row(
                    w: 430.0,
                    h: 42.0,
                    items_center,
                    justify_between,
                    px: 12.0,
                    bg: c.canvas,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(lbl, color: c.text_muted, size: t.type_scale.caption),
                        Badge("Dismissed", tone: tone),
                    ],
                )
            ));
            continue;
        }

        rows.push(ui!(arena, t =>
            Dismissible(
                idx as u64 + 1,
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    gap: 8.0,
                    children: [
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            gap: 2.0,
                            children: [
                                Text(
                                    title,
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Text(
                                    format!("{meta} · {snippet}"),
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                ),
                            ],
                        ),
                        Row(
                            shrink_0,
                            gap: 2.0,
                            children: [
                                Button(
                                    "",
                                    a11y_label: "Archive item",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconXs,
                                    leading_icon: IconKind::Check,
                                    disabled: sg.dismiss_dir == DismissDirection::EndToStart,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                        crate::SgMsg::DismissArchive(idx),
                                    )),
                                ),
                                Button(
                                    "",
                                    a11y_label: "Delete item",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconXs,
                                    leading_icon: IconKind::Close,
                                    disabled: sg.dismiss_dir == DismissDirection::StartToEnd,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                        crate::SgMsg::DismissDelete(idx),
                                    )),
                                ),
                            ],
                        ),
                    ],
                ),
                direction: sg.dismiss_dir,
                offset: sg.dismiss_offsets[idx],
                on_drag: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::DismissDrag(idx))),
                start_background: DismissAction::new("Archive", IconKind::Check, BadgeTone::Success),
                end_background: DismissAction::new("Delete", IconKind::Close, BadgeTone::Danger),
                width: 430.0,
                height: 58.0,
            )
        ));
    }

    ui!(arena, t =>
        Column(
            items_center,
            gap: t.space.sm,
            children: [
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        for (i, (lbl, dir)) in dirs.into_iter().enumerate() {
                            Button(
                                lbl,
                                variant: if sg.dismiss_dir == dir {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::DismissDir(
                                    i,
                                ))),
                            )
                        }
                        Button(
                            "Restore All",
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::DismissRestore)),
                        ),
                    ],
                ),
                Column(gap: 8.0, children: [..rows]),
                Text(&sg.dismiss_last_event, color: c.text_muted, size: t.type_scale.caption),
            ],
        )
    )
}

fn preview_refresh_indicator(
    arena: &mut UiArena,
    t: &EayTheme,
    sg: &ScrollGesturesDemoState,
) -> NodeId {
    let c = &t.colors;
    let is_idle = matches!(sg.refresh_state, RefreshState::Idle);
    let is_ref = matches!(sg.refresh_state, RefreshState::Refreshing);
    let is_done = matches!(sg.refresh_state, RefreshState::Done);

    ui!(arena, t =>
        Column(
            items_center,
            gap: t.space.sm,
            children: [
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        Button(
                            "Start Refresh",
                            variant: if is_ref {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::RefreshTrigger)),
                        ),
                        Button(
                            "Mark Done",
                            variant: if is_done {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::RefreshFinish)),
                        ),
                        Button(
                            "Settle Idle",
                            variant: if is_idle {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::RefreshIdle)),
                        ),
                        Badge(format!("Sync #{}", sg.refresh_count), tone: BadgeTone::Accent),
                    ],
                ),
                RefreshIndicator(
                    1,
                    sg.refresh_state,
                    Column(
                        w_full,
                        gap: 8.0,
                        children: [
                            for (i, (title, sub)) in [
                                ("Deploy eayui-docs WASM", "Completed · 120 FPS"),
                                ("Sync Telemetry Snapshot", "42 active GPU nodes"),
                                ("Refresh Theme Registry", "7 palettes verified"),
                                ("Check Crate Audits", "0 warnings · 100 components"),
                            ]
                            .into_iter()
                            .enumerate() {
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: 10.0,
                                    py: 8.0,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    rounded: t.radius.md,
                                    children: [
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    title,
                                                    color: c.text,
                                                    size: t.type_scale.small,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    sub,
                                                    color: c.text_muted,
                                                    size: t.type_scale.caption,
                                                ),
                                            ],
                                        ),
                                        Badge(
                                            format!("rev {}", sg.refresh_count as usize + i),
                                            tone: BadgeTone::Neutral,
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                    on_pull_drag: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::RefreshPullDrag)),
                    on_refresh: crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::RefreshTrigger)),
                    label: match sg.refresh_state {
                        RefreshState::Done => {
                            format!("Synced batch #{} just now", sg.refresh_count)
                        }
                        _ => "Syncing latest activity...".to_string(),
                    },
                    width: 430.0,
                    height: 265.0,
                    scroll_id: SCROLL_SG_REFRESH_HERO,
                ),
            ],
        )
    )
}
