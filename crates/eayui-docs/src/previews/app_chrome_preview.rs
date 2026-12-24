use super::app_chrome_state::*;
use super::state::PreviewState;
use crate::catalog::ComponentId;
use eayui_components::{
    Badge, BadgeTone, BottomNavItem, BottomNavStyle, BottomNavigationBar, Button, ButtonSize,
    ButtonVariant, ExpansionTile, FabDialItem, FabSize, FabTone, FloatingActionButton, IconKind,
    NavRailDestination, NavigationRail, TagInput,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold};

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
    let controls = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([
            text_medium(
                arena,
                format!(
                    "{} of 3 sections expanded",
                    ac.exp_open.iter().filter(|&&v| v).count()
                ),
                c.text_muted,
                t.type_scale.caption,
            ),
            div()
                .row()
                .gap(6.0)
                .children([
                    Button::new("Expand All")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
                            crate::AcMsg::ExpExpandAll,
                        )))
                        .build(arena, t),
                    Button::new("Collapse All")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
                            crate::AcMsg::ExpCollapseAll,
                        )))
                        .build(arena, t),
                ])
                .build(arena),
        ])
        .build(arena);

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

    let mut tiles = Vec::with_capacity(3);
    for (idx, (title, sub, icon, badge_lbl, tone, body_copy)) in specs.into_iter().enumerate() {
        let body = div()
            .col()
            .gap(6.0)
            .children([
                text(arena, body_copy, c.text_secondary, t.type_scale.small),
                Badge::new("Spring collapsible · 100% Pure Rust")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);
        tiles.push(
            ExpansionTile::new(
                idx as u64 + 1,
                title,
                ac.exp_open[idx],
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::ExpToggle(idx))),
                body,
            )
            .subtitle(sub)
            .leading_icon(icon)
            .badge(badge_lbl, tone)
            .build(arena, t),
        );
    }

    div()
        .col()
        .w(460.0)
        .max_w(460.0)
        .gap(10.0)
        .child(controls)
        .children(tiles)
        .build(arena)
}

fn preview_bottom_nav(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;
    let styles = [
        ("Fixed", BottomNavStyle::Fixed),
        ("Shifting", BottomNavStyle::Shifting),
        ("FloatingPill", BottomNavStyle::FloatingPill),
    ];
    let mut style_btns = Vec::with_capacity(4);
    for (idx, (lbl, st)) in styles.into_iter().enumerate() {
        style_btns.push(
            Button::new(lbl)
                .variant(if ac.bnav_style == st {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
                    crate::AcMsg::BnavStyle(idx),
                )))
                .build(arena, t),
        );
    }
    style_btns.push(
        Button::new(if ac.bnav_show_labels {
            "Labels: On"
        } else {
            "Labels: Off"
        })
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
            crate::AcMsg::BnavLabels,
        )))
        .build(arena, t),
    );
    let toolbar = div()
        .row()
        .wrap()
        .gap(6.0)
        .children(style_btns)
        .build(arena);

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

    let screen_body = div()
        .col()
        .w_full()
        .h(120.0)
        .p(16.0)
        .justify_center()
        .gap(6.0)
        .bg(c.canvas)
        .rounded(t.radius.md)
        .border(1.0, c.border)
        .children([
            div()
                .row()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, page_title, c.text, t.type_scale.label),
                    Badge::new("Active Route")
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
            text(arena, page_desc, c.text_muted, t.type_scale.small),
        ])
        .build(arena);

    let bar = BottomNavigationBar::new(
        [
            BottomNavItem::new(
                "Feed",
                IconKind::Grid,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::BnavSelect(0))),
            ),
            BottomNavItem::new(
                "Inbox",
                IconKind::File,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(1))),
            )
            .badge("4"),
            BottomNavItem::new(
                "Files",
                IconKind::Folder,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(2))),
            ),
            BottomNavItem::new(
                "Settings",
                IconKind::Settings,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(3))),
            ),
        ],
        ac.bnav_active,
    )
    .style(ac.bnav_style)
    .show_labels(ac.bnav_show_labels)
    .build(arena, t);

    let phone = div()
        .col()
        .w(380.0)
        .p(12.0)
        .gap(12.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .children([screen_body, bar])
        .build(arena);

    div()
        .col()
        .items_center()
        .gap(12.0)
        .children([toolbar, phone])
        .build(arena)
}

fn preview_fab(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;
    let sizes = [
        ("Small", FabSize::Small),
        ("Regular", FabSize::Regular),
        ("Large", FabSize::Large),
        ("Extended", FabSize::Extended),
    ];
    let size_row = div()
        .row()
        .wrap()
        .gap(6.0)
        .children(sizes.into_iter().enumerate().map(|(i, (l, s))| {
            Button::new(l)
                .variant(if ac.fab_size == s {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabSize(
                    i,
                ))))
                .build(arena, t)
        }))
        .build(arena);

    let tones = [
        ("Accent", FabTone::Accent),
        ("Surface", FabTone::Surface),
        ("Danger", FabTone::Danger),
    ];
    let tone_row = div()
        .row()
        .wrap()
        .gap(6.0)
        .children(tones.into_iter().enumerate().map(|(i, (l, tn))| {
            Button::new(l)
                .variant(if ac.fab_tone == tn {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabTone(
                    i,
                ))))
                .build(arena, t)
        }))
        .build(arena);

    let fab = FloatingActionButton::new(
        IconKind::Plus,
        crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
    )
    .size(ac.fab_size)
    .tone(ac.fab_tone)
    .label("New Action")
    .speed_dial(
        ac.fab_dial_open,
        [
            FabDialItem::new(
                "New Document",
                IconKind::File,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::FabDial(0))),
            ),
            FabDialItem::new(
                "New Folder",
                IconKind::Folder,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabDial(1))),
            ),
            FabDialItem::new(
                "Run Benchmark",
                IconKind::Sparkles,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabDial(2))),
            ),
        ],
    )
    .build(arena, t);

    let stage = div()
        .row()
        .w(420.0)
        .min_h(210.0)
        .p(16.0)
        .items_end()
        .justify_between()
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .children([
            div()
                .col()
                .gap(4.0)
                .max_w(210.0)
                .children([
                    Badge::new("Speed Dial Interactive")
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                    text(
                        arena,
                        ac.fab_last_action,
                        c.text_secondary,
                        t.type_scale.small,
                    ),
                ])
                .build(arena),
            fab,
        ])
        .build(arena);

    div()
        .col()
        .items_center()
        .gap(10.0)
        .children([size_row, tone_row, stage])
        .build(arena)
}

fn preview_nav_rail(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let c = &t.colors;
    let toggle = Button::new(if ac.rail_extended {
        "Collapse"
    } else {
        "Expand"
    })
    .leading_icon(IconKind::Menu)
    .variant(ButtonVariant::Outline)
    .size(ButtonSize::Xs)
    .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
        crate::AcMsg::RailExtended,
    )))
    .build(arena, t);

    let rail = NavigationRail::new(
        [
            NavRailDestination::new(
                "Overview",
                IconKind::Grid,
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::RailSelect(0))),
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
    )
    .extended(ac.rail_extended)
    .leading(
        div()
            .row()
            .w(32.0)
            .h(32.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(c.accent)
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    if ac.rail_extended {
                        "Collapse navigation rail"
                    } else {
                        "Expand navigation rail"
                    },
                )
                .expanded(ac.rail_extended),
            )
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(
                crate::AcMsg::RailExtended,
            )))
            .child(
                eayui_components::Icon::new(IconKind::Menu)
                    .size(14.0)
                    .color(c.on_accent)
                    .build(arena, t),
            )
            .build(arena),
    )
    .height(250.0)
    .build(arena, t);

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

    let content = div()
        .col()
        .grow(1.0)
        .h(250.0)
        .p(16.0)
        .gap(8.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_semibold(arena, v_title, c.text, t.type_scale.label),
                    toggle,
                ])
                .build(arena),
            text(arena, v_desc, c.text_muted, t.type_scale.small),
            text(
                arena,
                "Tip: Use Up / Down arrow keys to step destinations.",
                c.text_muted,
                t.type_scale.caption,
            ),
        ])
        .build(arena);

    div()
        .row()
        .w(480.0)
        .max_w(480.0)
        .gap(10.0)
        .children([rail, content])
        .build(arena)
}

fn preview_tag_input(arena: &mut UiArena, t: &EayTheme, ac: &AppChromeDemoState) -> NodeId {
    let sugs = TAG_INPUT_SUGGESTIONS.iter().enumerate().map(|(i, &lbl)| {
        (
            lbl,
            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagSug(i))),
        )
    });

    let field = TagInput::new(
        &ac.tag_items,
        &ac.tag_draft,
        crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagFocus)),
        |i| crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::TagRemove(i))),
    )
    .field_id(crate::fields_bridge::fid(crate::FocusedField::TagInput))
    .focused(ac.tag_focused)
    .max_tags(8)
    .suggestions(sugs)
    .width(440.0)
    .build(arena, t);

    let reset = Button::new("Reset Tags")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagReset)))
        .build(arena, t);

    div()
        .col()
        .w(440.0)
        .gap(10.0)
        .children([
            field,
            div().row().justify_end().w_full().child(reset).build(arena),
        ])
        .build(arena)
}
