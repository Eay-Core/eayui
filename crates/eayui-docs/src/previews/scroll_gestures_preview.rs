use super::PreviewState;
use super::scroll_gestures_state::*;
use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, DismissAction, DismissDirection,
    Dismissible, Icon, IconKind, RefreshIndicator, RefreshState, ReorderableItem,
    ReorderableListView, SliverAppBar, SliverAppBarMode,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold};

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
    let handles_btn = Button::new(if sg.reorder_show_handles {
        "Handles: On"
    } else {
        "Handles: Off"
    })
    .variant(if sg.reorder_show_handles {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Outline
    })
    .size(ButtonSize::Xs)
    .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
        crate::SgMsg::ReorderHandles,
    )))
    .build(arena, t);
    let reset_btn = Button::new("Reset Order")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
            crate::SgMsg::ReorderReset,
        )))
        .build(arena, t);
    let controls = div()
        .row()
        .w(440.0)
        .items_center()
        .justify_between()
        .children([
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([handles_btn, reset_btn])
                .build(arena),
            text(
                arena,
                "Drag vertically or use arrows",
                c.text_muted,
                t.type_scale.caption,
            ),
        ])
        .build(arena);

    let items: Vec<ReorderableItem> = sg
        .reorder_order
        .iter()
        .enumerate()
        .map(|(pos, &task_id)| {
            let (title, tag, tone) = SPRINT_TASKS[task_id];
            let rank = Badge::new(format!("#{}", pos + 1))
                .tone(BadgeTone::Neutral)
                .build(arena, t);
            let lbl = text_medium(arena, title, c.text, t.type_scale.small);
            let left = div()
                .row()
                .items_center()
                .gap(8.0)
                .children([rank, lbl])
                .build(arena);
            let tag_pill = Badge::new(tag).tone(tone).build(arena, t);
            let body = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([left, tag_pill])
                .build(arena);
            ReorderableItem::new(task_id as u64 + 1, body).with_step_actions(
                crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::ReorderUp(task_id))),
                crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::ReorderDown(task_id))),
            )
        })
        .collect();

    let list = ReorderableListView::new(items)
        .on_drag(crate::Msg::Demo(crate::DemoMsg::Sg(
            crate::SgMsg::ReorderDrag,
        )))
        .dragging_index(sg.reorder_drag_visual)
        .show_handles(sg.reorder_show_handles)
        .width(440.0)
        .scroll_id(SCROLL_SG_REORDER_HERO)
        .build(arena, t);

    div()
        .col()
        .items_center()
        .gap(t.space.sm)
        .children([controls, list])
        .build(arena)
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
    let mut mode_btns: Vec<NodeId> = modes
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, mode))| {
            Button::new(lbl)
                .variant(if sg.sliver_mode == mode {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::SliverMode(i),
                )))
                .build(arena, t)
        })
        .collect();
    mode_btns.push(
        Button::new(if sg.sliver_banner {
            "Banner: On"
        } else {
            "Banner: Off"
        })
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
            crate::SgMsg::SliverBanner,
        )))
        .build(arena, t),
    );
    let mode_row = div().row().wrap().gap(6.0).children(mode_btns).build(arena);

    let snaps = ["Live Scroll", "Expanded 0%", "Half 50%", "Collapsed 100%"];
    let snap_btns: Vec<NodeId> = snaps
        .into_iter()
        .enumerate()
        .map(|(i, lbl)| {
            Button::new(lbl)
                .variant(if sg.sliver_snap_idx == i {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::SliverSnap(i),
                )))
                .build(arena, t)
        })
        .collect();
    let snap_row = div().row().wrap().gap(4.0).children(snap_btns).build(arena);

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
            div()
                .col()
                .w_full()
                .p(10.0)
                .gap(3.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([
                    text_semibold(arena, ver, c.text, t.type_scale.small),
                    text(arena, desc, c.text_muted, t.type_scale.caption),
                ])
                .build(arena)
        })
        .collect();

    let leading = Icon::new(IconKind::Sparkles)
        .size(14.0)
        .color(c.accent)
        .build(arena, t);
    let badge = Badge::new("v0.45").tone(BadgeTone::Accent).build(arena, t);

    let sliver = SliverAppBar::new("Release Notes", SCROLL_SG_SLIVER_HERO, cards)
        .subtitle("Scroll inside the viewport to watch the sticky header collapse smoothly.")
        .mode(sg.sliver_mode)
        .expanded_height(132.0)
        .collapsed_height(46.0)
        .viewport_height(286.0)
        .width(440.0)
        .leading(leading)
        .action(badge)
        .accent_banner(sg.sliver_banner)
        .scroll_override(scroll_override)
        .build(arena, t);

    div()
        .col()
        .items_center()
        .gap(t.space.sm)
        .children([mode_row, snap_row, sliver])
        .build(arena)
}

fn preview_dismissible(arena: &mut UiArena, t: &EayTheme, sg: &ScrollGesturesDemoState) -> NodeId {
    let c = &t.colors;
    let dirs = [
        ("Both Sides", DismissDirection::Horizontal),
        ("Right Only", DismissDirection::StartToEnd),
        ("Left Only", DismissDirection::EndToStart),
    ];
    let mut top_btns: Vec<NodeId> = dirs
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, dir))| {
            Button::new(lbl)
                .variant(if sg.dismiss_dir == dir {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::DismissDir(i),
                )))
                .build(arena, t)
        })
        .collect();
    top_btns.push(
        Button::new("Restore All")
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                crate::SgMsg::DismissRestore,
            )))
            .build(arena, t),
    );
    let controls = div().row().wrap().gap(6.0).children(top_btns).build(arena);

    let mut rows = Vec::new();
    for (idx, &(title, meta, snippet)) in INBOX_ITEMS.iter().enumerate() {
        if let Some(dir) = sg.dismiss_removed[idx] {
            let (lbl, tone) = match dir {
                DismissDirection::StartToEnd => {
                    (format!("Archived \"{title}\""), BadgeTone::Success)
                }
                _ => (format!("Deleted \"{title}\""), BadgeTone::Danger),
            };
            rows.push(
                div()
                    .row()
                    .w(430.0)
                    .h(42.0)
                    .items_center()
                    .justify_between()
                    .px(12.0)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([
                        text(arena, lbl, c.text_muted, t.type_scale.caption),
                        Badge::new("Dismissed").tone(tone).build(arena, t),
                    ])
                    .build(arena),
            );
            continue;
        }

        let left = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .children([
                text_semibold(arena, title, c.text, t.type_scale.small),
                text(
                    arena,
                    format!("{meta} · {snippet}"),
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let arch_btn = Button::new("")
            .a11y_label("Archive item")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconXs)
            .leading_icon(IconKind::Check)
            .disabled(sg.dismiss_dir == DismissDirection::EndToStart)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                crate::SgMsg::DismissArchive(idx),
            )))
            .build(arena, t);
        let del_btn = Button::new("")
            .a11y_label("Delete item")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconXs)
            .leading_icon(IconKind::Close)
            .disabled(sg.dismiss_dir == DismissDirection::StartToEnd)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                crate::SgMsg::DismissDelete(idx),
            )))
            .build(arena, t);
        let card = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                left,
                div()
                    .row()
                    .shrink_0()
                    .gap(2.0)
                    .children([arch_btn, del_btn])
                    .build(arena),
            ])
            .build(arena);

        rows.push(
            Dismissible::new(idx as u64 + 1, card)
                .direction(sg.dismiss_dir)
                .offset(sg.dismiss_offsets[idx])
                .on_drag(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::DismissDrag(idx),
                )))
                .start_background(DismissAction::new(
                    "Archive",
                    IconKind::Check,
                    BadgeTone::Success,
                ))
                .end_background(DismissAction::new(
                    "Delete",
                    IconKind::Close,
                    BadgeTone::Danger,
                ))
                .width(430.0)
                .height(58.0)
                .build(arena, t),
        );
    }

    let status = text(
        arena,
        &sg.dismiss_last_event,
        c.text_muted,
        t.type_scale.caption,
    );

    div()
        .col()
        .items_center()
        .gap(t.space.sm)
        .children([
            controls,
            div().col().gap(8.0).children(rows).build(arena),
            status,
        ])
        .build(arena)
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

    let controls = div()
        .row()
        .wrap()
        .gap(6.0)
        .children([
            Button::new("Start Refresh")
                .variant(if is_ref {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::RefreshTrigger,
                )))
                .build(arena, t),
            Button::new("Mark Done")
                .variant(if is_done {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::RefreshFinish,
                )))
                .build(arena, t),
            Button::new("Settle Idle")
                .variant(if is_idle {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                    crate::SgMsg::RefreshIdle,
                )))
                .build(arena, t),
            Badge::new(format!("Sync #{}", sg.refresh_count))
                .tone(BadgeTone::Accent)
                .build(arena, t),
        ])
        .build(arena);

    let feed_rows: Vec<NodeId> = [
        ("Deploy eayui-docs WASM", "Completed · 120 FPS"),
        ("Sync Telemetry Snapshot", "42 active GPU nodes"),
        ("Refresh Theme Registry", "7 palettes verified"),
        ("Check Crate Audits", "0 warnings · 100 components"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (title, sub))| {
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_medium(arena, title, c.text, t.type_scale.small),
                        text(arena, sub, c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena),
                Badge::new(format!("rev {}", sg.refresh_count as usize + i))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena)
    })
    .collect();

    let feed = div()
        .col()
        .w_full()
        .gap(8.0)
        .children(feed_rows)
        .build(arena);

    let indicator = RefreshIndicator::new(1, sg.refresh_state, feed)
        .on_pull_drag(crate::Msg::Demo(crate::DemoMsg::Sg(
            crate::SgMsg::RefreshPullDrag,
        )))
        .on_refresh(crate::Msg::Demo(crate::DemoMsg::Sg(
            crate::SgMsg::RefreshTrigger,
        )))
        .label(match sg.refresh_state {
            RefreshState::Done => format!("Synced batch #{} just now", sg.refresh_count),
            _ => "Syncing latest activity...".to_string(),
        })
        .width(430.0)
        .height(265.0)
        .scroll_id(SCROLL_SG_REFRESH_HERO)
        .build(arena, t);

    div()
        .col()
        .items_center()
        .gap(t.space.sm)
        .children([controls, indicator])
        .build(arena)
}
