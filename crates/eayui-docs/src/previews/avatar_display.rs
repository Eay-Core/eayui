#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonVariant, Calendar, Card, Carousel, CarouselItem,
    Chart,
    ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker, ChatMessage, ChatRole,
    Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible, ColorPicker, ColorSwatch,
    ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize, ControlState, DataTable,
    DatePicker, DialogSize, DialogTone, Drawer, DropdownMenu, Dropzone, Empty, FormField,
    HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt, InteractiveTabItem,
    InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar, MenubarMenu, Meter, MeterTone,
    MultiSelect, MultiSelectOption, NavMenuItem, Navbar, NavigationMenu, Pagination, Popover,
    ProgressBar, RadioGroup, RadioItem, RadioOrientation, Rating, Resizable, ScrollArea, Select,
    SelectOption, Separator, SheetSide, Sidebar, SidebarGroup, SidebarItem, SidebarSubItem,
    Skeleton, Slider, Sonner, SonnerItem, SortDirection, Spinner, StatTile, Status, StatusKind,
    StepItem, StepStatus, Stepper, Steps, StepsOrientation, Switch, TabVariant, Table,
    TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline, TimelineItem, TimelineStatus,
    Toast, ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView,
    TreemapCanvas, TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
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
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE);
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
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 2)
                .build(arena, theme);

            // 3. Overlapping AvatarGroup with AvatarGroupCount("+3") (matching shadcn avatar-demo).
            let grp_items = [0usize, 1, 2]
                .into_iter()
                .map(|i| {
                    let prof = AVATAR_PROFILES[i];
                    Avatar::new(prof.name)
                        .avatar_size(state.avatar_size)
                        .image(AvatarImage::new(prof.src, prof.handle).loaded(state.avatar_show_image))
                        .fallback(AvatarFallback::new(prof.initials))
                        .ring(true)
                        .disabled(state.avatar_disabled)
                        .popup_enabled(state.avatar_popup_enabled)
                        .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + i as ActionId)
                        .build(arena, theme)
                })
                .collect::<Vec<_>>();
            let grp_count = AvatarGroupCount::new("+3")
                .size(state.avatar_size)
                .on_click(ACT_PREVIEW_AVATAR_OPEN_BASE + 3)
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
            .on_click(ACT_PREVIEW_AVATAR_POPUP_TOGGLE)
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
            .on_click(ACT_PREVIEW_AVATAR_DISABLED_TOGGLE)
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
                    .on_click(ACT_PREVIEW_AVATAR_SIZE_BASE + idx)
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
            .on_click(ACT_PREVIEW_AVATAR_IMAGE_TOGGLE)
            .build(arena, theme);

            let shape_btn = Button::new(match state.avatar_shape {
                AvatarShape::Circle => "Shape: Circle",
                AvatarShape::RoundedSquare => "Shape: Rounded",
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_SHAPE_TOGGLE)
            .build(arena, theme);

            let badge_btn = Button::new(format!(
                "Badge: {}",
                avatar_badge_label(state.avatar_badge_mode)
            ))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_BADGE_CYCLE)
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
            .on_click(ACT_PREVIEW_AVATAR_RING_TOGGLE)
            .build(arena, theme);

            let tint_btn = Button::new(format!("Tint: {}", avatar_tint_label(state.avatar_tint_idx)))
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_TINT_CYCLE)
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
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let email_field = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    text_medium(arena, "Email", theme.colors.text, theme.type_scale.small),
                    TextInput::new("m@example.com")
                        .placeholder("m@example.com")
                        .on_click(ACT_PREVIEW_INPUT)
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
                    TextInput::new("••••••••••••")
                        .placeholder("Enter password")
                        .on_click(ACT_PREVIEW_INPUT)
                        .build(arena, theme),
                ])
                .build(arena);
            let login_btn = Button::new("Login")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Md)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let google_btn = Button::new("Login with Google")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Md)
                .on_click(ACT_PREVIEW_SECONDARY)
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
            let filter_labels = ["All", "Paid", "Pending", "Failed"];
            let filter_query = if state.table_filter_idx == 0 {
                ""
            } else {
                filter_labels[state.table_filter_idx]
            };

            let filter_btns: Vec<NodeId> = filter_labels
                .iter()
                .enumerate()
                .map(|(idx, lbl)| {
                    Button::new(*lbl)
                        .variant(if state.table_filter_idx == idx {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_TABLE_FILTER_BASE + idx as u64)
                        .build(arena, theme)
                })
                .collect();
            let filter_row = div()
                .row()
                .items_center()
                .gap(4.0)
                .children(filter_btns)
                .build(arena);
            let compact_btn = Button::new(if state.table_compact {
                "Compact: On"
            } else {
                "Compact: Off"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_TABLE_COMPACT)
            .build(arena, theme);
            let toolbar = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .children([filter_row, compact_btn])
                .build(arena);

            let dataset = [
                ("INV-001", "Paid", "Credit Card", "$250.00"),
                ("INV-002", "Pending", "PayPal", "$150.00"),
                ("INV-003", "Failed", "Bank Transfer", "$350.00"),
                ("INV-004", "Paid", "Credit Card", "$450.00"),
                ("INV-005", "Paid", "Wire", "$550.00"),
                ("INV-006", "Pending", "PayPal", "$200.00"),
                ("INV-007", "Paid", "Credit Card", "$1,250.00"),
                ("INV-008", "Failed", "Wire", "$95.00"),
            ];
            let all_selected = state.table_selected.iter().all(|&s| s);
            let rows: Vec<TableRow<'_>> = dataset
                .iter()
                .enumerate()
                .map(|(i, &(inv, st, method, amt))| {
                    TableRow::new([inv, st, method, amt])
                        .selected(state.table_selected[i])
                        .on_click(ACT_PREVIEW_TABLE_ROW_BASE + i as u64)
                })
                .collect();

            let table = DataTable::new(
                [
                    TableColumn::new("Invoice")
                        .width(96.0)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE),
                    TableColumn::new("Status")
                        .width(86.0)
                        .align(ColumnAlign::Center)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 1),
                    TableColumn::new("Method").sortable(ACT_PREVIEW_TABLE_SORT_BASE + 2),
                    TableColumn::new("Amount")
                        .width(96.0)
                        .align(ColumnAlign::Right)
                        .sortable(ACT_PREVIEW_TABLE_SORT_BASE + 3),
                ],
                rows,
            )
            .sort(state.table_sort_col, state.table_sort_dir)
            .filter_query(filter_query)
            .selectable(all_selected, ACT_PREVIEW_TABLE_TOGGLE_ALL)
            .compact(state.table_compact)
            .pagination(
                state.table_page,
                4,
                ACT_PREVIEW_TABLE_PAGE_PREV,
                ACT_PREVIEW_TABLE_PAGE_NEXT,
            )
            .toolbar(toolbar)
            .build(arena, theme);

            div().col().w(stage_w.max(460.0)).child(table).build(arena)
        }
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
            let avatar = Skeleton::circle(40.0).build(arena, theme);
            let l1 = Skeleton::line((bar_w - 64.0).max(120.0)).build(arena, theme);
            let l2 = Skeleton::line((bar_w - 110.0).max(90.0)).build(arena, theme);
            let lines = div()
                .col()
                .gap(theme.space.xs)
                .children([l1, l2])
                .build(arena);
            let header = div()
                .row()
                .items_center()
                .gap(theme.space.md)
                .children([avatar, lines])
                .build(arena);
            let block = Skeleton::block(bar_w, 72.0).build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([header, block])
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
                TreemapItem::new("eayui-core", 44.0)
                    .tone(TreemapTone::Accent)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE),
                TreemapItem::new("wgpu-hal", 26.0)
                    .tone(TreemapTone::Neutral)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 1),
                TreemapItem::new("cosmic-text", 18.0)
                    .tone(TreemapTone::Success)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 2),
                TreemapItem::new("taffy", 12.0)
                    .tone(TreemapTone::Warning)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 3),
            ];
            let canvas = TreemapCanvas::new(&items, stage_w, 180.0)
                .selected(state.treemap_selected)
                .build(arena, theme);
            let selected_lbl = state
                .treemap_selected
                .and_then(|i| items.get(i))
                .map(|it| format!("Selected cell: {} ({:.0}%)", it.label, it.weight))
                .unwrap_or_else(|| "Click any treemap cell to inspect".to_string());
            let caption = text(
                arena,
                selected_lbl,
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.sm)
                .children([canvas, caption])
                .build(arena)
        }
        ComponentId::VirtualList => {
            let hdr = text(
                arena,
                "1,000,000 virtual rows (scroll with mouse wheel)",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let list = VirtualList::new(
                1_000_000,
                26.0,
                180.0,
                SCROLL_PREVIEW_VIRTUAL,
                |a, t, idx| {
                    let row_bg = if idx % 2 == 0 {
                        t.colors.surface
                    } else {
                        t.colors.elevated
                    };
                    let left = text(
                        a,
                        format!("Row #{idx:07} — O(viewport) arena nodes"),
                        t.colors.text,
                        t.type_scale.small,
                    );
                    div()
                        .row()
                        .h(26.0)
                        .px(t.space.sm)
                        .py(4.0)
                        .bg(row_bg)
                        .child(left)
                        .build(a)
                },
            )
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.xs)
                .children([hdr, list])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
