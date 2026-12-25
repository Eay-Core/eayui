//! Interactive showcase examples for `/docs/components/navigation-menu` with
//! smooth 120 FPS GPU spring dropdown viewport transitions, rich multi-column
//! links, `navigation_menu_trigger_style`, and RTL mirroring.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    Badge, BadgeTone, CodeBlock, Icon, IconKind, NavMenuItem, NavigationMenu,
    NavigationMenuContent, NavigationMenuDirection, NavigationMenuItem, NavigationMenuLink,
    NavigationMenuList, navigation_menu_trigger_style, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

const ANIM_NAVM_HERO: u64 = 0x4E4D_0001;
const ANIM_NAVM_RTL: u64 = 0x4E4D_0002;

fn build_hero_dropdown_panel(
    arena: &mut UiArena,
    theme: &EayTheme,
    active: usize,
) -> (NodeId, f32) {
    let c = &theme.colors;
    match active {
        0 => {
            // Home: featured gradient-like card + 3 links

            let body = ui!(arena, theme =>
                NavigationMenuContent(
                    [
                        Row(
                            w_full,
                            gap: 12.0,
                            children: [
                                Column(
                                    w: 185.0,
                                    shrink_0,
                                    justify_end,
                                    gap: 6.0,
                                    p: 14.0,
                                    bg: c.elevated,
                                    border: (1.0, c.border),
                                    rounded: theme.radius.md,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Navm(
                                        crate::demo_msg::NavmMsg::Link(0),
                                    )),
                                    children: [
                                        Icon(IconKind::Sparkles, size: 18.0, color: c.accent),
                                        Text(
                                            "eayui/ui",
                                            color: c.text,
                                            size: theme.type_scale.body,
                                            weight: SemiBold,
                                        ),
                                        Text(
                                            "Beautifully designed pure Rust GPU components with 120 FPS spring physics.",
                                            color: c.text_muted,
                                            size: theme.type_scale.caption,
                                        ),
                                    ],
                                ),
                                Column(
                                    grow: 1.0,
                                    min_w: 0.0,
                                    gap: 4.0,
                                    children: [
                                        NavigationMenuLink(
                                            "Introduction",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(1),
                                            )),
                                            description: "Re-usable pure Rust components built on wgpu & taffy.",
                                        ),
                                        NavigationMenuLink(
                                            "Installation",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(2),
                                            )),
                                            description: "Add eayui-components to Cargo.toml and theme your app.",
                                        ),
                                        NavigationMenuLink(
                                            "Typography",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(3),
                                            )),
                                            description: "Type scales, rhythm, and streaming Typeset prose.",
                                        ),
                                    ],
                                ),
                            ],
                        ),
                    ],
                )
            );
            (body, 480.0)
        }
        1 => {
            // Components: 2-column grid of 6 component descriptions

            let body = ui!(arena, theme =>
                NavigationMenuContent(
                    [
                        Row(
                            w_full,
                            gap: 10.0,
                            children: [
                                Column(
                                    grow: 1.0,
                                    min_w: 0.0,
                                    gap: 4.0,
                                    children: [
                                        NavigationMenuLink(
                                            "Alert Dialog",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(4),
                                            )),
                                            description: "A modal dialog that interrupts the user with important content.",
                                        ),
                                        NavigationMenuLink(
                                            "Hover Card",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(5),
                                            )),
                                            description: "Preview content available behind a trigger on hover.",
                                        ),
                                        NavigationMenuLink(
                                            "Progress",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(6),
                                            )),
                                            description: "Displays an indicator showing completion progress of a task.",
                                        ),
                                    ],
                                ),
                                Column(
                                    grow: 1.0,
                                    min_w: 0.0,
                                    gap: 4.0,
                                    children: [
                                        NavigationMenuLink(
                                            "Scroll-area",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(7),
                                            )),
                                            description: "Visually or semantically separates scrollable content.",
                                        ),
                                        NavigationMenuLink(
                                            "Tabs",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(8),
                                            )),
                                            description: "Layered sections of content displayed one panel at a time.",
                                        ),
                                        NavigationMenuLink(
                                            "Tooltip",
                                            crate::Msg::Demo(crate::DemoMsg::Navm(
                                                crate::NavmMsg::Link(9),
                                            )),
                                            description: "A popup displaying concise information on hover or focus.",
                                        ),
                                    ],
                                ),
                            ],
                        ),
                    ],
                )
            );
            (body, 510.0)
        }
        3 => {
            // List
            let body = ui!(arena, theme =>
                NavigationMenuContent(
                    [
                        NavigationMenuLink(
                            "Components",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                            description: "Browse all 85 components in the library.",
                        ),
                        NavigationMenuLink(
                            "Documentation",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(11))),
                            description: "Learn how to compose GPU-native interfaces.",
                        ),
                        NavigationMenuLink(
                            "Blocks",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                            description: "Production-ready multi-panel dashboards and flows.",
                        ),
                    ],
                )
            );
            (body, 300.0)
        }
        4 => {
            // Simple
            let body = ui!(arena, theme =>
                NavigationMenuContent(
                    [
                        NavigationMenuLink(
                            "Components",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                        ),
                        NavigationMenuLink(
                            "Documentation",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(11))),
                        ),
                        NavigationMenuLink(
                            "Themes",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                        ),
                    ],
                )
            );
            (body, 220.0)
        }
        _ => {
            // With Icon (5)
            let body = ui!(arena, theme =>
                NavigationMenuContent(
                    [
                        NavigationMenuLink(
                            "Backlog",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                            icon: IconKind::Info,
                        ),
                        NavigationMenuLink(
                            "To Do",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(11))),
                            icon: IconKind::Clock,
                        ),
                        NavigationMenuLink(
                            "Done",
                            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Link(10))),
                            icon: IconKind::Check,
                        ),
                    ],
                )
            );
            (body, 220.0)
        }
    }
}

/// Hero preview for `/docs/components/navigation-menu` (smooth GPU spring dropdowns).
pub(crate) fn build_nav_menu_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let q = &state.qpn;
    let items = [
        NavMenuItem::new(
            "Home",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::demo_msg::NavmMsg::Hero(0))),
        )
        .dropdown(true),
        NavMenuItem::new(
            "Components",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Hero(1))),
        )
        .dropdown(true),
        NavMenuItem::new(
            "Docs",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Hero(2))),
        )
        .dropdown(false),
        NavMenuItem::new(
            "List",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Hero(3))),
        )
        .dropdown(true),
        NavMenuItem::new(
            "Simple",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Hero(4))),
        )
        .dropdown(true),
        NavMenuItem::new(
            "With Icon",
            crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Hero(5))),
        )
        .dropdown(true),
    ];

    let mut menu = NavigationMenu::new(items, q.navm_hero_active).anim_id(ANIM_NAVM_HERO);
    if let Some(active) = q.navm_hero_active {
        let (panel, w) = build_hero_dropdown_panel(arena, theme, active);
        menu = menu.panel(panel).panel_width(w);
    }

    ui!(arena, theme =>
        Column(
            w_full,
            min_h: 260.0,
            items_center,
            gap: 14.0,
            children: [
                menu,
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Badge("Selected", tone: BadgeTone::Accent),
                        Text(
                            q.navm_last_link.as_str(),
                            color: theme.colors.text_secondary,
                            size: theme.type_scale.caption,
                        ),
                    ],
                ),
            ],
        )
    )
}

impl DocsApp {
    /// Scrollable shadcn Base-Nova examples for `/docs/components/navigation-menu`.
    pub(crate) fn examples_navigation_menu(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;

        // 1. Composition
        let comp_code = ui!(arena, t =>
            CodeBlock(
                "NavigationMenu::new(\n    [\n        NavMenuItem::new(\"Getting Started\", ACT_0).dropdown(true),\n        NavMenuItem::new(\"Docs\", ACT_1).dropdown(false),\n    ],\n    active,\n)\n.panel(NavigationMenuContent::new([link_a, link_b]).build(arena))\n.anim_id(1)\n.panel_width(480.0)\n.build(arena, theme)",
                filename: "navigation_menu.rs",
                language: "rust",
            )
        );
        let s_comp = ui!(arena, t =>
            Column(
                anchor: ANCHOR_NAVM_COMPOSITION,
                w_full,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose NavigationMenu with NavMenuItem triggers, NavigationMenuContent, NavigationMenuLink tiles, and .anim_id(...) for 120 FPS GPU spring dropdown motion.",
                    comp_code,
                ),
            )
        );
        let link_stage = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 14.0,
                children: [
                    // 2. Link Component (navigation_menu_trigger_style)
                    NavigationMenuList(
                        [
                            NavigationMenuItem::new(navigation_menu_trigger_style(
                                arena,
                                t,
                                "Documentation",
                                true,
                                crate::Msg::Demo(crate::DemoMsg::Navm(
                                    crate::NavmMsg::StandaloneLink,
                                )),
                            ))
                            .build(),
                            NavigationMenuItem::new(navigation_menu_trigger_style(
                                arena,
                                t,
                                "Components",
                                false,
                                crate::Msg::Demo(crate::DemoMsg::Navm(
                                    crate::NavmMsg::StandaloneLink,
                                )),
                            ))
                            .build(),
                            NavigationMenuItem::new(navigation_menu_trigger_style(
                                arena,
                                t,
                                "Themes",
                                false,
                                crate::Msg::Demo(crate::DemoMsg::Navm(
                                    crate::NavmMsg::StandaloneLink,
                                )),
                            ))
                            .build(),
                        ],
                    ),
                    CodeBlock(
                        "NavigationMenuList::new([\n    NavigationMenuItem::new(\n        navigation_menu_trigger_style(arena, theme, \"Documentation\", true, ACT_DOCS),\n    ).build(),\n])\n.build(arena, theme)",
                        filename: "link_component.rs",
                        language: "rust",
                    ),
                ],
            )
        );
        let s_link = ui!(arena, t =>
            Column(
                anchor: ANCHOR_NAVM_LINK,
                w_full,
                child: self.example_frame(
                    arena,
                    "Link Component",
                    "Use navigation_menu_trigger_style() to style direct top-level links without dropdown chevrons.",
                    link_stage,
                ),
            )
        );

        // 3. RTL
        let rtl_items = [
            NavMenuItem::new(
                "Home [RTL]",
                crate::Msg::Demo(crate::DemoMsg::Navm(crate::demo_msg::NavmMsg::Rtl(0))),
            )
            .dropdown(true),
            NavMenuItem::new(
                "Components",
                crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Rtl(1))),
            )
            .dropdown(true),
            NavMenuItem::new(
                "Docs",
                crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::Rtl(2))),
            )
            .dropdown(false),
        ];
        let mut rtl_menu = NavigationMenu::new(rtl_items, q.navm_rtl_active)
            .direction(NavigationMenuDirection::Rtl)
            .anim_id(ANIM_NAVM_RTL);
        if let Some(idx) = q.navm_rtl_active {
            let panel = match idx {
                0 => ui!(arena, t =>
                    NavigationMenuContent(
                        [
                            NavigationMenuLink(
                                "Overview",
                                crate::Msg::Demo(crate::DemoMsg::Navm(
                                    crate::demo_msg::NavmMsg::RtlLink(0),
                                )),
                                description: "Mirrored RTL dropdown layout and chevron placement.",
                                rtl: true,
                            ),
                            NavigationMenuLink(
                                "Installation",
                                crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::RtlLink(1))),
                                description: "Quick setup for RTL-aware Rust interfaces.",
                                rtl: true,
                            ),
                        ],
                    )
                ),
                _ => ui!(arena, t =>
                    NavigationMenuContent(
                        [
                            NavigationMenuLink(
                                "Popover",
                                crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::RtlLink(2))),
                                description: "Smooth spring-animated floating panel.",
                                rtl: true,
                            ),
                            NavigationMenuLink(
                                "Questionnaire",
                                crate::Msg::Demo(crate::DemoMsg::Navm(crate::NavmMsg::RtlLink(3))),
                                description: "Multi-step interactive flow with shortcuts.",
                                rtl: true,
                            ),
                        ],
                    )
                ),
            };
            rtl_menu = rtl_menu.panel(panel).panel_width(340.0);
        }
        let rtl_stage = ui!(arena, t =>
            Column(
                w_full,
                min_h: 190.0,
                items_center,
                gap: 12.0,
                children: [
                    rtl_menu,
                    Text(
                        format!("Active RTL selection: {}", q.navm_rtl_last),
                        color: t.colors.text_muted,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                ],
            )
        );
        let s_rtl = ui!(arena, t =>
            Column(
                anchor: ANCHOR_NAVM_RTL,
                w_full,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Set .direction(NavigationMenuDirection::Rtl) to reverse horizontal item flow, chevron side, and spring glide direction.",
                    rtl_stage,
                ),
            )
        );

        vec![s_comp, s_link, s_rtl]
    }
}
