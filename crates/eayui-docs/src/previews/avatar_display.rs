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
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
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
    let component = id;
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let _ = (component, stage_w, bar_w);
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
            let main_node = av_main.build(arena, theme);

            // 2. Rounded avatar with emerald online badge (matching shadcn avatar-demo).
            let av_rounded = Avatar::new(p2.name)
                .avatar_size(state.avatar_size)
                .shape(AvatarShape::RoundedSquare)
                .image(AvatarImage::new(p2.src, p2.handle).loaded(state.avatar_show_image))
                .fallback(AvatarFallback::new(p2.initials))
                .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))
                .disabled(state.avatar_disabled)
                .popup_enabled(state.avatar_popup_enabled)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(2)))
                .build(arena, theme);

            // 3. Overlapping AvatarGroup with AvatarGroupCount("+3") (matching shadcn avatar-demo).
            let grp_items = [0usize, 1, 2]
                .into_iter()
                .map(|i| {
                    let prof = AVATAR_PROFILES[i];
                    Avatar::new(prof.name)
                        .avatar_size(state.avatar_size)
                        .image(
                            AvatarImage::new(prof.src, prof.handle).loaded(state.avatar_show_image),
                        )
                        .fallback(AvatarFallback::new(prof.initials))
                        .ring(true)
                        .disabled(state.avatar_disabled)
                        .popup_enabled(state.avatar_popup_enabled)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(i)))
                        .build(arena, theme)
                })
                .collect::<Vec<_>>();
            let grp_count = AvatarGroupCount::new("+3")
                .size(state.avatar_size)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarOpen(3)))
                .build(arena, theme);
            let grp = AvatarGroup::new(grp_items)
                .item_size(state.avatar_size.px())
                .overlap((state.avatar_size.px() * 0.25).round())
                .count(grp_count)
                .build(arena);

            let stage_row = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xl)
                .children([main_node, av_rounded, grp])
                .build(arena);

            let hint = text(
                arena,
                if state.avatar_disabled {
                    "Avatar is disabled — click interaction locked."
                } else if state.avatar_popup_enabled {
                    "Click any avatar above to open the smooth spring Detail Popup."
                } else {
                    "Click popup is disabled — toggle Popup: On below to inspect details."
                },
                theme.colors.text_muted,
                theme.type_scale.caption,
            );

            // Interactive custom-property toolbar (Row 1: Enable/Disable + Size).
            let popup_btn = Button::new(if state.avatar_popup_enabled {
                "Popup: Enabled"
            } else {
                "Popup: Disabled"
            })
            .variant(if state.avatar_popup_enabled {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarPopupToggle))
            .build(arena, theme);

            let disabled_btn = Button::new(if state.avatar_disabled {
                "State: Disabled"
            } else {
                "State: Enabled"
            })
            .variant(if state.avatar_disabled {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarDisabledToggle))
            .build(arena, theme);

            let size_btns = [
                ("Sm", AvatarSize::Sm, 0u64),
                ("Default", AvatarSize::Default, 1u64),
                ("Lg", AvatarSize::Lg, 2u64),
            ]
            .into_iter()
            .map(|(lbl, sz, idx)| {
                Button::new(lbl)
                    .variant(if state.avatar_size == sz {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarSize(
                        idx as usize,
                    )))
                    .build(arena, theme)
            })
            .collect::<Vec<_>>();
            let size_group = div()
                .row()
                .items_center()
                .gap(2.0)
                .p(2.0)
                .bg(theme.colors.surface)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.sm)
                .children(size_btns)
                .build(arena);

            let ctrl_row_1 = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children([popup_btn, disabled_btn, size_group])
                .build(arena);

            // Row 2: Custom properties (Image/Fallback, Shape, Badge, Ring, Tint).
            let img_btn = Button::new(if state.avatar_show_image {
                "Mode: Image"
            } else {
                "Mode: Fallback"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarImageToggle))
            .build(arena, theme);

            let shape_btn = Button::new(match state.avatar_shape {
                AvatarShape::Circle => "Shape: Circle",
                AvatarShape::RoundedSquare => "Shape: Rounded",
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarShapeToggle))
            .build(arena, theme);

            let badge_btn = Button::new(format!(
                "Badge: {}",
                avatar_badge_label(state.avatar_badge_mode)
            ))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarBadgeCycle))
            .build(arena, theme);

            let ring_btn = Button::new(if state.avatar_ring_enabled {
                "Ring: On"
            } else {
                "Ring: Off"
            })
            .variant(if state.avatar_ring_enabled {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarRingToggle))
            .build(arena, theme);

            let tint_btn = Button::new(format!(
                "Tint: {}",
                avatar_tint_label(state.avatar_tint_idx)
            ))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::AvatarTintCycle))
            .build(arena, theme);

            let ctrl_row_2 = div()
                .row()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children([img_btn, shape_btn, badge_btn, ring_btn, tint_btn])
                .build(arena);

            let _ = p1;
            div()
                .col()
                .items_center()
                .gap(theme.space.md)
                .children([stage_row, hint, ctrl_row_1, ctrl_row_2])
                .build(arena)
        }
        ComponentId::Badge => {
            let n = Badge::new("Neutral")
                .tone(BadgeTone::Neutral)
                .build(arena, theme);
            let a = Badge::new("Accent")
                .tone(BadgeTone::Accent)
                .build(arena, theme);
            let s = Badge::new("Success")
                .tone(BadgeTone::Success)
                .build(arena, theme);
            let w = Badge::new("Warning")
                .tone(BadgeTone::Warning)
                .build(arena, theme);
            let d = Badge::new("Danger")
                .tone(BadgeTone::Danger)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.sm)
                .children([n, a, s, w, d])
                .build(arena)
        }
        ComponentId::Card => {
            let sign_up_action = Button::new("Sign Up")
                .variant(ButtonVariant::Link)
                .size(ControlSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let email_field = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    text_medium(arena, "Email", theme.colors.text, theme.type_scale.small),
                    TextInput::new("m@example.com")
                        .placeholder("m@example.com")
                        .build(arena, theme),
                ])
                .build(arena);
            let pass_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_medium(arena, "Password", theme.colors.text, theme.type_scale.small),
                    text(
                        arena,
                        "Forgot your password?",
                        theme.colors.text_muted,
                        theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            let pass_field = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    pass_row,
                    TextInput::new("wgpu-120fps!")
                        .password(true)
                        .placeholder("Enter password")
                        .build(arena, theme),
                ])
                .build(arena);
            let login_btn = Button::new("Login")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Md)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, theme);
            let google_btn = Button::new("Login with Google")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Md)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, theme);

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
        ComponentId::DescriptionList => DescriptionList::new([
            DescriptionItem::new("Order", "#1042"),
            DescriptionItem::new("Customer", "Ada Lovelace"),
            DescriptionItem::missing("Phone"),
            DescriptionItem::new("Address", "1 Main St, Springfield").span(2),
        ])
        .columns(2)
        .bordered(true)
        .build(arena, theme),
        ComponentId::ProgressBar => {
            let p1 = ProgressBar::new(bar_w, 0.25).build(arena, theme);
            let p2 = ProgressBar::new(bar_w, 0.68).build(arena, theme);
            let p3 = ProgressBar::new(bar_w, 1.0).build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([p1, p2, p3])
                .build(arena)
        }
        ComponentId::Skeleton => {
            let avatar = Skeleton::circle(48.0).build(arena, theme);
            let l1 = Skeleton::line(250.0)
                .height(16.0)
                .phase_offset(0.25)
                .build(arena, theme);
            let l2 = Skeleton::line(200.0)
                .height(16.0)
                .phase_offset(0.55)
                .build(arena, theme);
            let lines = div()
                .col()
                .gap(theme.space.xs)
                .children([l1, l2])
                .build(arena);
            div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([avatar, lines])
                .build(arena)
        }
        ComponentId::StatTile => {
            let t1 = StatTile::new("Frame Time", "0.42 ms")
                .tag("120 FPS", BadgeTone::Success)
                .build(arena, theme);
            let t2 = StatTile::new("Draw Calls", "2").build(arena, theme);
            let t3 = StatTile::new("Components", "28")
                .tag("Pure Rust", BadgeTone::Accent)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.md)
                .children([t1, t2, t3])
                .build(arena)
        }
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
            TreemapCanvas::new(&items, canvas_w, 260.0)
                .title("WASM Release Bundle Profiler")
                .subtitle("Mode arsir GPU + staggered entrance · switch texture or replay")
                .unit("KB")
                .pattern(state.treemap_pattern)
                .animation_key(0x7E3E_0000_u64.wrapping_add(state.treemap_epoch.wrapping_mul(97)))
                .selected(state.treemap_selected)
                .on_pattern(|i| crate::Msg::Preview(crate::PreviewMsg::TreemapPattern(i)))
                .on_replay(crate::Msg::Preview(crate::PreviewMsg::TreemapReplay))
                .show_legend(true)
                .show_inspector(true)
                .build(arena, theme)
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
            let list = VirtualList::new(
                VIRTUAL_PREVIEW_ROWS,
                row_h,
                view_h,
                SCROLL_PREVIEW_VIRTUAL,
                |a, t, idx| {
                    let c = &t.colors;
                    let id_txt = eayui_core::text_mono(a, format!("#{idx:07}"), c.text_muted, 11.0);
                    let label = text(
                        a,
                        format!("Event {idx} · O(viewport) arena nodes"),
                        c.text,
                        t.type_scale.small,
                    );
                    div()
                        .row()
                        .w_full()
                        .h_full()
                        .items_center()
                        .gap(10.0)
                        .px(t.space.sm)
                        .children([id_txt, label])
                        .build(a)
                },
            )
            .row_gap(gap)
            .selected(selected)
            .on_row_click(|i| crate::Msg::Demo(crate::DemoMsg::Sg(crate::SgMsg::VirtualRow(i))))
            .build(arena, theme);

            let mut controls: Vec<NodeId> = ["Top", "Row 500,000", "Last row"]
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if selected == Some(VIRTUAL_JUMPS[i]) {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                            crate::SgMsg::VirtualJump(i),
                        )))
                        .build(arena, theme)
                })
                .collect();
            if selected.is_some() {
                controls.push(
                    Button::new("Clear")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Sg(
                            crate::SgMsg::VirtualClear,
                        )))
                        .build(arena, theme),
                );
            }
            let status = match selected {
                Some(i) => format!("Selected row #{i} of 1,000,000 — click any row, or jump"),
                None => "1,000,000 rows, only the visible ones are built — click a row to select"
                    .to_string(),
            };
            let hdr = text(
                arena,
                status,
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let controls = div().row().wrap().gap(6.0).children(controls).build(arena);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.sm)
                .children([hdr, controls, list])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
