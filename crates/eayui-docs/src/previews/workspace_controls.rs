#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, BarList, BarListItem,
    Breadcrumb, BreadcrumbItem, Button, ButtonGroup, ButtonVariant, Calendar, Card, Carousel,
    CarouselItem, Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker,
    ChatMessage, ChatRole, Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, Collapsible,
    ColorPicker, ColorSwatch, ColumnAlign, Combobox, ComboboxOption, ContextMenu, ControlSize,
    ControlState, DataTable, DatePicker, DialogSize, DialogTone, Drawer, DropdownMenu, Dropzone,
    Empty, FormField, HoverCard, Icon, IconKind, InputGroup, InputOtp, InputPrompt,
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

pub(super) fn build_workspace_controls_preview(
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
        ComponentId::Rating => Rating::new(state.rating_value, 5)
            .label("GPU Engine Craft")
            .size(state.size)
            .read_only(state.control_state.disabled)
            .on_select(|i| crate::Msg::Preview(crate::PreviewMsg::Rating(i)))
            .build(arena, theme),
        ComponentId::ColorPicker => {
            let swatches = [
                ColorSwatch::new("Monochrome", theme.colors.text),
                ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                ColorSwatch::new("Violet", Rgba::hex(0x8B5CF6)),
                ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
                ColorSwatch::new("Rose", Rgba::hex(0xF43F5E)),
                ColorSwatch::new("Amber", Rgba::hex(0xF59E0B)),
            ];
            let picker = ColorPicker::new(swatches, state.color.selected, |i| {
                crate::Msg::Preview(crate::PreviewMsg::Color(i))
            })
            .label("Accent Token Swatch")
            .build(arena, theme);
            div().col().w(bar_w).child(picker).build(arena)
        }
        ComponentId::Meter => {
            let step_btn = Button::new(format!(
                "Load: {}% (step +18%)",
                state.meter_value.round() as u32
            ))
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::MeterStep))
            .build(arena, theme);
            let seg_btn = Button::new(if state.meter_segmented {
                "Style: Segmented"
            } else {
                "Style: Continuous"
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::MeterSegments))
            .build(arena, theme);
            let mut m1 = Meter::new("GPU VRAM Allocation", state.meter_value * 0.08, 8.0)
                .unit("GB")
                .width(bar_w)
                .tone(MeterTone::Auto);
            if state.meter_segmented {
                m1 = m1.segments(12);
            }
            let m2 = Meter::new("Glyph Atlas Occupancy", 42.0, 100.0)
                .width(bar_w)
                .tone(MeterTone::Accent);
            div()
                .col()
                .w(bar_w)
                .gap(theme.space.md)
                .children([
                    div()
                        .row()
                        .gap(theme.space.xs)
                        .children([step_btn, seg_btn])
                        .build(arena),
                    m1.build(arena, theme),
                    m2.build(arena, theme),
                ])
                .build(arena)
        }
        ComponentId::BarList => {
            let folder = |name: &'static str, megabytes: u64, detail: &'static str| {
                BarListItem::new(name, megabytes as f64)
                    .icon(IconKind::Folder)
                    .detail(detail)
                    .value(arena.locale.format_bytes(megabytes * 1_000_000))
            };
            let folders = [
                folder("Videos", 10_400, "6 items"),
                folder("Projects", 2_700, "31 items"),
                folder("Screenshots and screen recordings", 940, "212 items"),
                folder("Invoices", 38, "57 items"),
            ];
            let list = BarList::new(folders).percent(true).build(arena, theme);
            div().col().w(bar_w).child(list).build(arena)
        }
        ComponentId::Island => crate::examples::island::status_island(arena, theme, true),
        ComponentId::InteractiveTabs => {
            let variants = [
                ("Underline", TabVariant::Underline),
                ("Pill", TabVariant::Pill),
                ("Enclosed", TabVariant::Enclosed),
            ];
            let variant_btns: Vec<NodeId> = variants
                .iter()
                .enumerate()
                .map(|(i, (lbl, var))| {
                    Button::new(*lbl)
                        .variant(if state.itabs_variant == *var {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ItabsVariant(i)))
                        .build(arena, theme)
                })
                .collect();

            let tab_defs: [(&str, IconKind, &str, &str, &str); 3] = [
                (
                    "Overview",
                    IconKind::Grid,
                    "82",
                    "Pure Rust GPU Workspace",
                    "All 82 eayui components render through wgpu instanced quads, Taffy flexbox, and cosmic-text.",
                ),
                (
                    "Shaders",
                    IconKind::Sparkles,
                    "WGSL",
                    "SDF Pipeline Active",
                    "Rounded corners, hairline borders, crisp shadows, and 26 SDF vector icons execute in a single pass.",
                ),
                (
                    "Tokens",
                    IconKind::Settings,
                    "AA",
                    "Semantic Theme Roles",
                    "Monochrome zinc tokens adapt live across Dark, Light, and custom accent presets.",
                ),
            ];

            let mut items = Vec::new();
            for (orig_idx, (label, icon, badge, heading, body_copy)) in tab_defs.iter().enumerate()
            {
                if !state.itabs_open[orig_idx] {
                    continue;
                }
                let rendered_idx = items.len();
                let panel = div()
                    .col()
                    .gap(theme.space.xs)
                    .children([
                        text_semibold(arena, *heading, theme.colors.text, theme.type_scale.label),
                        text(
                            arena,
                            *body_copy,
                            theme.colors.text_muted,
                            theme.type_scale.small,
                        ),
                    ])
                    .build(arena);
                items.push(
                    InteractiveTabItem::new(
                        *label,
                        crate::Msg::Preview(crate::PreviewMsg::ItabsSelect(rendered_idx)),
                    )
                    .icon(*icon)
                    .badge(*badge)
                    .on_close(crate::Msg::Preview(crate::PreviewMsg::ItabsClose(orig_idx)))
                    .panel(panel),
                );
            }
            items.push(
                InteractiveTabItem::new("Legacy", eayui_core::Action::from_id(0)).disabled(true),
            );

            let restore_btn = div()
                .row()
                .items_center()
                .justify_center()
                .p(5.0)
                .rounded(theme.radius.sm)
                .hover_bg(theme.colors.hover)
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    "Restore all tabs",
                ))
                .on_click(crate::Msg::Preview(crate::PreviewMsg::ItabsReset))
                .child(
                    Icon::new(IconKind::Plus)
                        .size(13.0)
                        .color(theme.colors.text_muted)
                        .build(arena, theme),
                )
                .build(arena);

            let tabs_widget = InteractiveTabs::new(items, state.itabs_active)
                .variant(state.itabs_variant)
                .size(state.size)
                .trailing(restore_btn)
                .build(arena, theme);

            let mut col_children = vec![
                div()
                    .row()
                    .gap(theme.space.xs)
                    .children(variant_btns)
                    .build(arena),
                tabs_widget,
            ];
            if state.itabs_open.iter().all(|&open| !open) {
                let empty_btn = Button::new("Restore All Tabs")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::ItabsReset))
                    .build(arena, theme);
                col_children.push(empty_btn);
            }

            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children(col_children)
                .build(arena)
        }
        ComponentId::ModalDialog => {
            let sizes = [
                ("Sm", DialogSize::Sm),
                ("Md", DialogSize::Md),
                ("Lg", DialogSize::Lg),
                ("Xl", DialogSize::Xl),
            ];
            let size_btns: Vec<NodeId> = sizes
                .iter()
                .enumerate()
                .map(|(i, (lbl, sz))| {
                    Button::new(*lbl)
                        .variant(if state.mdialog_size == *sz {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::MdialogSize(i)))
                        .build(arena, theme)
                })
                .collect();

            let tones = [
                ("Neutral", DialogTone::Neutral),
                ("Info", DialogTone::Info),
                ("Warning", DialogTone::Warning),
                ("Destructive", DialogTone::Destructive),
            ];
            let tone_btns: Vec<NodeId> = tones
                .iter()
                .enumerate()
                .map(|(i, (lbl, tn))| {
                    Button::new(*lbl)
                        .variant(if state.mdialog_tone == *tn {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::MdialogTone(i)))
                        .build(arena, theme)
                })
                .collect();

            let scrim_btn = Button::new(if state.mdialog_dismiss_scrim {
                "Backdrop Click: Dismiss"
            } else {
                "Backdrop Click: Locked"
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::MdialogScrimToggle))
            .build(arena, theme);

            let open_btn = Button::new("Open Modal Dialog")
                .variant(if state.mdialog_tone == DialogTone::Destructive {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Primary
                })
                .on_click(crate::Msg::Preview(crate::PreviewMsg::MdialogOpen))
                .build(arena, theme);

            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div().row().gap(4.0).children(size_btns).build(arena),
                    div().row().gap(4.0).children(tone_btns).build(arena),
                    scrim_btn,
                    open_btn,
                ])
                .build(arena)
        }
        ComponentId::Typeset => {
            let preset_btns: Vec<NodeId> = TypesetPreset::ALL
                .iter()
                .enumerate()
                .map(|(i, &p)| {
                    Button::new(p.label())
                        .variant(if state.typeset_preview_preset == p {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::TypesetPreset(i)))
                        .build(arena, theme)
                })
                .collect();
            let open_builder = Button::new("Open Typeset Builder")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::TypesetOpenBuilder))
                .build(arena, theme);
            let top_bar = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    div().row().gap(4.0).children(preset_btns).build(arena),
                    open_builder,
                ])
                .build(arena);

            let sample = "\
## Pure Rust Typeset

Three controls — **size**, **leading**, and **flow** — drive headings, lists, blockquotes, and tables natively on the GPU.

- **Theme-native.** Inherits your active Dark, Light, or Cobalt palette.
- **Append-stable.** Built for streaming Markdown without layout shift.

```rust
Typeset::markdown(src).preset(TypesetPreset::Docs).build(arena, theme)
```
";
            let prose = Typeset::markdown(sample)
                .preset(state.typeset_preview_preset)
                .build(arena, theme);
            let card = div()
                .col()
                .w_full()
                .p(theme.space.lg)
                .bg(theme.colors.canvas)
                .border(1.0, theme.colors.border)
                .rounded(theme.radius.lg)
                .child(prose)
                .build(arena);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children([top_bar, card])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
