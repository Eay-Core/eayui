use super::app_chrome_state::*;
use super::state::PreviewState;
use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, BottomNavItem, BottomNavStyle, BottomNavigationBar, Button, ButtonSize,
    ButtonVariant, ExpansionTile, FabDialItem, FabSize, FabTone, FloatingActionButton, IconKind,
    NavRailDestination, NavigationRail, TagInput, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

pub(super) fn build_app_chrome_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let ac = &state.app_chrome;
    let node = match id {
        ComponentId::ExpansionTile => preview_expansion_tile(arena, theme, ac),
        ComponentId::BottomNavigationBar => preview_bottom_nav(arena, theme, ac),
        ComponentId::FloatingTabBar => crate::examples::glass_controls::tab_bar_stage(arena, theme),
        ComponentId::FloatingActionButton => preview_fab(arena, theme, ac),
        ComponentId::NavigationRail => preview_nav_rail(arena, theme, ac),
        ComponentId::TagInput => preview_tag_input(arena, theme, ac),
        _ => return None,
    };
    Some(node)
}

fn preview_expansion_tile(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;

    let specs = [
        (
            "GPU Rendering Pipeline",
            "Instanced WGSL SDF quads + MSAA text atlas",
            IconKind::Sparkles,
            "120 FPS",
            BadgeTone::Success,
            "All rounded rectangles, shadows, hairlines, and cosmic-text glyphs render in a single instanced wgpu render pass with zero DOM overhead.",
        ),
        (
            "Layout & Flexbox Engine",
            "Taffy 0.7 zero-allocation arena pass",
            IconKind::Grid,
            "Active",
            BadgeTone::Accent,
            "Supports flex row/col, wrap, percentage sizing, min/max constraints, and scroll viewports computed deterministically in Rust.",
        ),
        (
            "Cross-Platform Targets",
            "macOS, Windows, Linux & WebAssembly",
            IconKind::Settings,
            "WASM Ready",
            BadgeTone::Neutral,
            "Compile the exact same component tree to native desktop binaries or a WebGPU/WebGL2 browser canvas via wasm-bindgen.",
        ),
    ];

    ui!(arena, t =>
        Column(
            w: 460.0,
            max_w: 460.0,
            gap: 10.0,
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text(
                            format!(
                                "{} of 3 sections expanded",
                                ac.exp_open.iter().filter(|&&v| v).count()
                            ),
                            color: c.text_muted,
                            size: t.type_scale.caption,
                            weight: Medium,
                        ),
                        Row(
                            gap: 6.0,
                            children: [
                                Button(
                                    "Expand All",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ac(
                                        crate::AcMsg::ExpExpandAll,
                                    )),
                                ),
                                Button(
                                    "Collapse All",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ac(
                                        crate::AcMsg::ExpCollapseAll,
                                    )),
                                ),
                            ],
                        ),
                    ],
                ),
                for (idx, (title, sub, icon, badge_lbl, tone, body_copy)) in specs.into_iter().enumerate() {
                    ExpansionTile(
                        idx as u64 + 1,
                        title,
                        ac.exp_open[idx],
                        crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::ExpToggle(idx))),
                        Column(
                            gap: 6.0,
                            children: [
                                Text(body_copy, color: c.text_secondary, size: t.type_scale.small),
                                Badge(
                                    "Spring collapsible · 100% Pure Rust",
                                    tone: BadgeTone::Neutral,
                                ),
                            ],
                        ),
                        subtitle: sub,
                        leading_icon: icon,
                        badge: (badge_lbl, tone),
                    )
                }
            ],
        )
    )
}

fn preview_bottom_nav(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;
    let styles = [
        ("Fixed", BottomNavStyle::Fixed),
        ("Shifting", BottomNavStyle::Shifting),
        ("FloatingPill", BottomNavStyle::FloatingPill),
    ];

    let pages = [
        (
            "Feed",
            "Explore 100 GPU-native Rust widgets and full-app blocks.",
        ),
        (
            "Inbox",
            "4 unread notifications awaiting quick swipe triage.",
        ),
        (
            "Files",
            "Browse workspace crates, shaders, and design token files.",
        ),
        (
            "Settings",
            "Customize accent palette, corner radius, and density.",
        ),
    ];
    let (page_title, page_desc) = pages[ac.bnav_active.min(pages.len() - 1)];

    ui!(arena, t =>
        Column(
            items_center,
            gap: 12.0,
            children: [
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        for (idx, (lbl, st)) in styles.into_iter().enumerate() {
                            Button(
                                lbl,
                                variant: if ac.bnav_style == st {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavStyle(
                                    idx,
                                ))),
                            )
                        }
                        Button(
                            if ac.bnav_show_labels { "Labels: On" } else { "Labels: Off" },
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Xs,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavLabels)),
                        ),
                    ],
                ),
                Column(
                    w: 380.0,
                    p: 12.0,
                    gap: 12.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [
                        Column(
                            w_full,
                            h: 120.0,
                            p: 16.0,
                            justify_center,
                            gap: 6.0,
                            bg: c.canvas,
                            rounded: t.radius.md,
                            border: (1.0, c.border),
                            children: [
                                Row(
                                    items_center,
                                    justify_between,
                                    children: [
                                        Text(
                                            page_title,
                                            color: c.text,
                                            size: t.type_scale.label,
                                            weight: SemiBold,
                                        ),
                                        Badge("Active Route", tone: BadgeTone::Accent),
                                    ],
                                ),
                                Text(page_desc, color: c.text_muted, size: t.type_scale.small),
                            ],
                        ),
                        BottomNavigationBar(
                            [
                                BottomNavItem::new(
                                    "Feed",
                                    IconKind::Grid,
                                    crate::Msg::Demo(crate::DemoMsg::Ac(
                                        crate::demo_msg::AcMsg::BnavSelect(0),
                                    )),
                                ),
                                BottomNavItem::new(
                                    "Inbox",
                                    IconKind::File,
                                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(
                                        1,
                                    ))),
                                )
                                .badge("4"),
                                BottomNavItem::new(
                                    "Files",
                                    IconKind::Folder,
                                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(
                                        2,
                                    ))),
                                ),
                                BottomNavItem::new(
                                    "Settings",
                                    IconKind::Settings,
                                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(
                                        3,
                                    ))),
                                ),
                            ],
                            ac.bnav_active,
                            style: ac.bnav_style,
                            show_labels: ac.bnav_show_labels,
                        ),
                    ],
                ),
            ],
        )
    )
}

fn preview_fab(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;
    let sizes = [
        ("Small", FabSize::Small),
        ("Regular", FabSize::Regular),
        ("Large", FabSize::Large),
        ("Extended", FabSize::Extended),
    ];

    let tones = [
        ("Accent", FabTone::Accent),
        ("Surface", FabTone::Surface),
        ("Danger", FabTone::Danger),
    ];

    ui!(arena, t =>
        Column(
            items_center,
            gap: 10.0,
            children: [
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        for (i, (l, s)) in sizes.into_iter().enumerate() {
                            Button(
                                l,
                                variant: if ac.fab_size == s {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabSize(i))),
                            )
                        }
                    ],
                ),
                Row(
                    wrap,
                    gap: 6.0,
                    children: [
                        for (i, (l, tn)) in tones.into_iter().enumerate() {
                            Button(
                                l,
                                variant: if ac.fab_tone == tn {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabTone(i))),
                            )
                        }
                    ],
                ),
                Row(
                    w: 420.0,
                    min_h: 210.0,
                    p: 16.0,
                    items_end,
                    justify_between,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [
                        Column(
                            gap: 4.0,
                            max_w: 210.0,
                            children: [
                                Badge("Speed Dial Interactive", tone: BadgeTone::Accent),
                                Text(
                                    ac.fab_last_action,
                                    color: c.text_secondary,
                                    size: t.type_scale.small,
                                ),
                            ],
                        ),
                        FloatingActionButton(
                            IconKind::Plus,
                            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                            size: ac.fab_size,
                            tone: ac.fab_tone,
                            label: "New Action",
                            speed_dial: (
                                ac.fab_dial_open,
                                [
                                    FabDialItem::new(
                                        "New Document",
                                        IconKind::File,
                                        crate::Msg::Demo(crate::DemoMsg::Ac(
                                            crate::demo_msg::AcMsg::FabDial(0),
                                        )),
                                    ),
                                    FabDialItem::new(
                                        "New Folder",
                                        IconKind::Folder,
                                        crate::Msg::Demo(crate::DemoMsg::Ac(
                                            crate::AcMsg::FabDial(1),
                                        )),
                                    ),
                                    FabDialItem::new(
                                        "Run Benchmark",
                                        IconKind::Sparkles,
                                        crate::Msg::Demo(crate::DemoMsg::Ac(
                                            crate::AcMsg::FabDial(2),
                                        )),
                                    ),
                                ],
                            ),
                        ),
                    ],
                ),
            ],
        )
    )
}

fn preview_nav_rail(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;

    let views = [
        (
            "Overview",
            "System health, active GPU frame time, and release metrics.",
        ),
        (
            "Projects",
            "6 active crates compiling cleanly to native & WebAssembly.",
        ),
        (
            "Releases",
            "v0.46.0 ships 100 pure-Rust components and 13 showcase blocks.",
        ),
        (
            "Settings",
            "Theme tokens, font scale, and keyboard focus-ring preferences.",
        ),
    ];
    let (v_title, v_desc) = views[ac.rail_selected.min(views.len() - 1)];

    ui!(arena, t =>
        Row(
            w: 480.0,
            max_w: 480.0,
            gap: 10.0,
            children: [
                NavigationRail(
                    [
                        NavRailDestination::new(
                            "Overview",
                            IconKind::Grid,
                            crate::Msg::Demo(crate::DemoMsg::Ac(
                                crate::demo_msg::AcMsg::RailSelect(0),
                            )),
                        ),
                        NavRailDestination::new(
                            "Projects",
                            IconKind::Folder,
                            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailSelect(1))),
                        )
                        .badge("6"),
                        NavRailDestination::new(
                            "Releases",
                            IconKind::Sparkles,
                            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailSelect(2))),
                        ),
                        NavRailDestination::new(
                            "Settings",
                            IconKind::Settings,
                            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailSelect(3))),
                        ),
                    ],
                    ac.rail_selected,
                    extended: ac.rail_extended,
                    leading: Row(
                        w: 32.0,
                        h: 32.0,
                        items_center,
                        justify_center,
                        rounded: t.radius.md,
                        bg: c.accent,
                        accessible: eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            if ac.rail_extended {
                                "Collapse navigation rail"
                            } else {
                                "Expand navigation rail"
                            },
                        )
                        .expanded(ac.rail_extended),
                        on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailExtended)),
                        child: eayui_components::Icon::new(IconKind::Menu)
                            .size(14.0)
                            .color(c.on_accent),
                    ),
                    height: 250.0,
                ),
                Column(
                    grow: 1.0,
                    h: 250.0,
                    p: 16.0,
                    gap: 8.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            children: [
                                Text(
                                    v_title,
                                    color: c.text,
                                    size: t.type_scale.label,
                                    weight: SemiBold,
                                ),
                                Button(
                                    if ac.rail_extended { "Collapse" } else { "Expand" },
                                    leading_icon: IconKind::Menu,
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ac(
                                        crate::AcMsg::RailExtended,
                                    )),
                                ),
                            ],
                        ),
                        Text(v_desc, color: c.text_muted, size: t.type_scale.small),
                        Text(
                            "Tip: Use Up / Down arrow keys to step destinations.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                ),
            ],
        )
    )
}

fn preview_tag_input(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let sugs = TAG_INPUT_SUGGESTIONS.iter().enumerate().map(|(i, &lbl)| {
        (
            lbl,
            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagSug(i))),
        )
    });

    ui!(arena, t =>
        Column(
            w: 440.0,
            gap: 10.0,
            children: [
                TagInput(
                    &ac.tag_items,
                    &ac.tag_draft,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagFocus)),
                    |i| crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::TagRemove(i))),
                    field_id: crate::fields_bridge::fid(crate::FocusedField::TagInput),
                    focused: ac.tag_focused,
                    max_tags: 8,
                    suggestions: sugs,
                    width: 440.0,
                ),
                Row(
                    justify_end,
                    w_full,
                    child: Button(
                        "Reset Tags",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Xs,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagReset)),
                    ),
                ),
            ],
        )
    )
}
