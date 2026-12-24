#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonVariant, Calendar, Card, Carousel, CarouselItem,
    Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker, ChatMessage, ChatRole,
    Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible, ColorPicker, ColorSwatch,
    ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize, ControlState, DataTable,
    DatePicker, DescriptionItem, DescriptionList, DialogSize, DialogTone, Drawer, DropdownMenu,
    Dropzone, Empty, FormField, HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt,
    InteractiveTabItem, InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu,
    Meter, MeterTone, MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu,
    Pagination, Popover, ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable,
    ScrollArea, Select, SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem,
    SidebarSubItem, Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status,
    StatusKind, StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table,
    TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus,
    Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas,
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList, ui,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_semibold,
};

use super::actions::*;
use super::state::PreviewState;

pub(super) fn build_avatar_display_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let node = match id {
        ComponentId::Avatar => {
            let tint = avatar_custom_tint(state.avatar_tint_idx);
            let p0 = AVATAR_PROFILES[0];
            let p1 = AVATAR_PROFILES[1];
            let p2 = AVATAR_PROFILES[2];

            // 1. Primary customizable avatar (reflects all live custom properties).
            let mut img0 = AvatarImage::new(p0.src, p0.handle).loaded(state.avatar_show_image);
            if let Some(col) = tint {
                img0 = img0.tint(col);
            }
            let mut av_main = Avatar::new(p0.name)
                .avatar_size(state.avatar_size)
                .shape(state.avatar_shape)
                .image(img0)
                .fallback(AvatarFallback::new(p0.initials))
                .ring(state.avatar_ring_enabled)
                .disabled(state.avatar_disabled)
                .popup_enabled(state.avatar_popup_enabled)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(0)));
            if let Some(col) = tint {
                av_main = av_main.ring_color(col);
                if !state.avatar_show_image {
                    av_main = av_main.bg(col.with_alpha(0.22));
                }
            }
            if let Some(badge) = avatar_custom_badge(state.avatar_badge_mode) {
                av_main = av_main.badge(badge);
            }

            // 3. Overlapping AvatarGroup with AvatarGroupCount("+3") (matching shadcn avatar-demo).
            let grp_items = [0usize, 1, 2]
                .into_iter()
                .map(|i| {
                    let prof = AVATAR_PROFILES[i];
                    ui!(arena, theme =>
                        Avatar(
                            prof.name,
                            avatar_size: state.avatar_size,
                            image: AvatarImage::new(prof.src, prof.handle)
                                .loaded(state.avatar_show_image),
                            fallback: AvatarFallback::new(prof.initials),
                            ring: true,
                            disabled: state.avatar_disabled,
                            popup_enabled: state.avatar_popup_enabled,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(i)),
                        )
                    )
                })
                .collect::<Vec<_>>();

            let _ = p1;
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.md,
                    children: [
                        Row(
                            items_center,
                            justify_center,
                            gap: theme.space.xl,
                            children: [
                                av_main,
                                // 2. Rounded avatar with emerald online badge (matching shadcn avatar-demo).
                                Avatar(
                                    p2.name,
                                    avatar_size: state.avatar_size,
                                    shape: AvatarShape::RoundedSquare,
                                    image: AvatarImage::new(p2.src, p2.handle)
                                        .loaded(state.avatar_show_image),
                                    fallback: AvatarFallback::new(p2.initials),
                                    badge: AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)),
                                    disabled: state.avatar_disabled,
                                    popup_enabled: state.avatar_popup_enabled,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(2)),
                                ),
                                AvatarGroup(
                                    grp_items,
                                    item_size: state.avatar_size.px(),
                                    overlap: (state.avatar_size.px() * 0.25).round(),
                                    count: AvatarGroupCount(
                                        "+3",
                                        size: state.avatar_size,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)),
                                    ),
                                ),
                            ],
                        ),
                        Text(
                            if state.avatar_disabled {
                                "Avatar is disabled — click interaction locked."
                            } else if state.avatar_popup_enabled {
                                "Click any avatar above to open the smooth spring Detail Popup."
                            } else {
                                "Click popup is disabled — toggle Popup: On below to inspect details."
                            },
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        ),
                        Row(
                            items_center,
                            justify_center,
                            gap: theme.space.xs,
                            children: [
                                // Interactive custom-property toolbar (Row 1: Enable/Disable + Size).
                                Button(
                                    if state.avatar_popup_enabled {
                                        "Popup: Enabled"
                                    } else {
                                        "Popup: Disabled"
                                    },
                                    variant: if state.avatar_popup_enabled {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarPopupToggle),
                                ),
                                Button(
                                    if state.avatar_disabled {
                                        "State: Disabled"
                                    } else {
                                        "State: Enabled"
                                    },
                                    variant: if state.avatar_disabled {
                                        ButtonVariant::Danger
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarDisabledToggle),
                                ),
                                Row(
                                    items_center,
                                    gap: 2.0,
                                    p: 2.0,
                                    bg: theme.colors.surface,
                                    border: (1.0, theme.colors.border),
                                    rounded: theme.radius.sm,
                                    children: [
                                        for (lbl, sz, idx) in [
                                            ("Sm", AvatarSize::Sm, 0u64),
                                            ("Default", AvatarSize::Default, 1u64),
                                            ("Lg", AvatarSize::Lg, 2u64),
                                        ]
                                        .into_iter() {
                                            Button(
                                                lbl,
                                                variant: if state.avatar_size == sz {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Ghost
                                                },
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Preview(
                                                    crate::PreviewMsg::AvatarSize(idx as usize),
                                                ),
                                            )
                                        }
                                    ],
                                ),
                            ],
                        ),
                        Row(
                            items_center,
                            justify_center,
                            gap: theme.space.xs,
                            children: [
                                // Row 2: Custom properties (Image/Fallback, Shape, Badge, Ring, Tint).
                                Button(
                                    if state.avatar_show_image {
                                        "Mode: Image"
                                    } else {
                                        "Mode: Fallback"
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarImageToggle),
                                ),
                                Button(
                                    match state.avatar_shape {
                                        AvatarShape::Circle => "Shape: Circle",
                                        AvatarShape::RoundedSquare => "Shape: Rounded",
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarShapeToggle),
                                ),
                                Button(
                                    format!(
                                        "Badge: {}",
                                        avatar_badge_label(state.avatar_badge_mode)
                                    ),
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarBadgeCycle),
                                ),
                                Button(
                                    if state.avatar_ring_enabled {
                                        "Ring: On"
                                    } else {
                                        "Ring: Off"
                                    },
                                    variant: if state.avatar_ring_enabled {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarRingToggle),
                                ),
                                Button(
                                    format!("Tint: {}", avatar_tint_label(state.avatar_tint_idx)),
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AvatarTintCycle),
                                ),
                            ],
                        ),
                    ],
                )
            )
        }
        ComponentId::Badge => ui!(arena, theme =>
            Row(
                gap: theme.space.sm,
                children: [
                    Badge("Neutral", tone: BadgeTone::Neutral),
                    Badge("Accent", tone: BadgeTone::Accent),
                    Badge("Success", tone: BadgeTone::Success),
                    Badge("Warning", tone: BadgeTone::Warning),
                    Badge("Danger", tone: BadgeTone::Danger),
                ],
            )
        ),
        ComponentId::Card => {
            let sign_up_action = ui!(arena, theme =>
                Button(
                    "Sign Up",
                    variant: ButtonVariant::Link,
                    size: ControlSize::Sm,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            );
            let email_field = ui!(arena, theme =>
                Column(
                    w_full,
                    gap: 6.0,
                    children: [
                        Text(
                            "Email",
                            color: theme.colors.text,
                            size: theme.type_scale.small,
                            weight: Medium,
                        ),
                        TextInput("m@example.com", placeholder: "m@example.com"),
                    ],
                )
            );
            let pass_field = ui!(arena, theme =>
                Column(
                    w_full,
                    gap: 6.0,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            children: [
                                Text(
                                    "Password",
                                    color: theme.colors.text,
                                    size: theme.type_scale.small,
                                    weight: Medium,
                                ),
                                Text(
                                    "Forgot your password?",
                                    color: theme.colors.text_muted,
                                    size: theme.type_scale.caption,
                                ),
                            ],
                        ),
                        TextInput("wgpu-120fps!", password: true, placeholder: "Enter password"),
                    ],
                )
            );
            let login_btn = ui!(arena, theme =>
                Button(
                    "Login",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Md,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                )
            );
            let google_btn = ui!(arena, theme =>
                Button(
                    "Login with Google",
                    variant: ButtonVariant::Outline,
                    size: ControlSize::Md,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            );

            Card::new("Login to your account")
                .description("Enter your email below to login to your account")
                .action(sign_up_action)
                .children([email_field, pass_field])
                .footer_children([login_btn, google_btn])
                .width(380.0)
                .build(arena, theme)
        }
        ComponentId::DataTable => {
            super::data_table_preview::build_data_table_preview(arena, theme, state, stage_w)
        }
        ComponentId::DescriptionList => ui!(arena, theme =>
            DescriptionList(
                [
                    DescriptionItem::new("Order", "#1042"),
                    DescriptionItem::new("Customer", "Ada Lovelace"),
                    DescriptionItem::missing("Phone"),
                    DescriptionItem::new("Address", "1 Main St, Springfield").span(2),
                ],
                columns: 2,
                bordered: true,
            )
        ),
        ComponentId::ProgressBar => ui!(arena, theme =>
            Column(
                gap: theme.space.md,
                children: [
                    ProgressBar(bar_w, 0.25),
                    ProgressBar(bar_w, 0.68),
                    ProgressBar(bar_w, 1.0),
                ],
            )
        ),
        ComponentId::Skeleton => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.md,
                children: [
                    Skeleton::circle(48.0),
                    Column(
                        gap: theme.space.xs,
                        children: [
                            Skeleton::line(250.0).height(16.0).phase_offset(0.25),
                            Skeleton::line(200.0).height(16.0).phase_offset(0.55),
                        ],
                    ),
                ],
            )
        ),
        ComponentId::StatTile => ui!(arena, theme =>
            Row(
                gap: theme.space.md,
                children: [
                    StatTile("Frame Time", "0.42 ms", tag: ("120 FPS", BadgeTone::Success)),
                    StatTile("Draw Calls", "2"),
                    StatTile("Components", "28", tag: ("Pure Rust", BadgeTone::Accent)),
                ],
            )
        ),
        ComponentId::TreemapCanvas => {
            let items = [
                TreemapItem::new("eayui-core", 440.0)
                    .subtitle("WGPU SDF pipeline & layout")
                    .value_label("440 KB")
                    .delta("-6.2%")
                    .tone(TreemapTone::Accent)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(0))),
                TreemapItem::new("wgpu-hal", 265.0)
                    .subtitle("WebGPU & Metal backend")
                    .value_label("265 KB")
                    .delta("+1.8%")
                    .tone(TreemapTone::Violet)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(1))),
                TreemapItem::new("cosmic-text", 195.0)
                    .subtitle("Shaping & glyph atlas")
                    .value_label("195 KB")
                    .delta("-2.4%")
                    .tone(TreemapTone::Info)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(2))),
                TreemapItem::new("eayui-widgets", 148.0)
                    .subtitle(format!("{} GPU components", crate::stats::COMPONENT_COUNT))
                    .value_label("148 KB")
                    .delta("+4.1%")
                    .tone(TreemapTone::Success)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(3))),
                TreemapItem::new("taffy", 96.0)
                    .subtitle("Flexbox & Grid engine")
                    .value_label("96 KB")
                    .tone(TreemapTone::Warning)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(4))),
                TreemapItem::new("shaders.wgsl", 68.0)
                    .subtitle("SDF & blur kernels")
                    .value_label("68 KB")
                    .delta("-1.1%")
                    .tone(TreemapTone::Danger)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(5))),
                TreemapItem::new("assets", 48.0)
                    .subtitle("Icons & tokens")
                    .value_label("48 KB")
                    .tone(TreemapTone::Neutral)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Treemap(6))),
            ];
            let canvas_w = stage_w.max(520.0);
            ui!(arena, theme =>
                TreemapCanvas(
                    &items,
                    canvas_w,
                    260.0,
                    title: "WASM Release Bundle Profiler",
                    subtitle: "Mode arsir GPU + staggered entrance · switch texture or replay",
                    unit: "KB",
                    pattern: state.treemap_pattern,
                    animation_key: 0x7E3E_0000_u64.wrapping_add(state.treemap_epoch.wrapping_mul(97)),
                    selected: state.treemap_selected,
                    on_pattern: |i| crate::Msg::Preview(crate::PreviewMsg::TreemapPattern(i)),
                    on_replay: crate::Msg::Preview(crate::PreviewMsg::TreemapReplay),
                    show_legend: true,
                    show_inspector: true,
                )
            )
        }
        ComponentId::VirtualList => {
            use super::scroll_gestures_state::{
                ACT_SG_VIRTUAL_CLEAR, ACT_SG_VIRTUAL_JUMP_BASE, ACT_SG_VIRTUAL_ROW_BASE,
                VIRTUAL_JUMPS, VIRTUAL_PREVIEW_ROWS,
            };
            let sg = &state.scroll_gestures;
            let (row_h, gap, view_h) = (28.0, 2.0, 220.0);
            if let Some(row) = sg.virtual_jump.take() {
                // Inner viewport: list height minus padding and border.
                let inner = view_h - theme.space.sm * 2.0 - 2.0;
                eayui_components::virtual_reveal(
                    arena,
                    SCROLL_PREVIEW_VIRTUAL,
                    row,
                    row_h,
                    gap,
                    inner,
                );
            }
            let selected = sg.virtual_selected;
            let status = match selected {
                Some(i) => format!("Selected row #{i} of 1,000,000 — click any row, or jump"),
                None => "1,000,000 rows, only the visible ones are built — click a row to select"
                    .to_string(),
            };
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.sm,
                    children: [
                        Text(status, color: theme.colors.text_muted, size: theme.type_scale.small),
                        Row(
                            wrap,
                            gap: 6.0,
                            children: [
                                for (i, lbl) in ["Top", "Row 500,000", "Last row"].iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if selected == Some(VIRTUAL_JUMPS[i]) {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                            crate::SgMsg::VirtualJump(i),
                                        )),
                                    )
                                }
                                if selected.is_some() {
                                    Button(
                                        "Clear",
                                        variant: ButtonVariant::Ghost,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Sg(
                                            crate::SgMsg::VirtualClear,
                                        )),
                                    )
                                }
                            ],
                        ),
                        VirtualList(
                            VIRTUAL_PREVIEW_ROWS,
                            row_h,
                            view_h,
                            SCROLL_PREVIEW_VIRTUAL,
                            |arena, t, idx| {
                                let c = &t.colors;
                                let id_txt = ui!(arena, theme =>
                                    Text(
                                        format!("#{idx:07}"),
                                        color: c.text_muted,
                                        size: 11.0,
                                        family: Mono,
                                    )
                                );
                                let label = ui!(arena, theme =>
                                    Text(
                                        format!("Event {idx} · O(viewport) arena nodes"),
                                        color: c.text,
                                        size: t.type_scale.small,
                                    )
                                );
                                ui!(arena, theme =>
                                    Row(
                                        w_full,
                                        h_full,
                                        items_center,
                                        gap: 10.0,
                                        px: t.space.sm,
                                        children: [id_txt, label],
                                    )
                                )
                            },
                            row_gap: gap,
                            selected: selected,
                            on_row_click: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::VirtualRow(i)))
                            },
                        ),
                    ],
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
