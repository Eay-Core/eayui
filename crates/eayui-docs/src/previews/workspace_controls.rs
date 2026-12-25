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
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList, ui,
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
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let node = match id {
        ComponentId::Rating => ui!(arena, theme =>
            Rating(
                state.rating_value,
                5,
                label: "GPU Engine Craft",
                size: state.size,
                read_only: state.control_state.disabled,
                on_select: |i| crate::Msg::Preview(crate::PreviewMsg::Rating(i)),
            )
        ),
        ComponentId::ColorPicker => {
            let swatches = [
                ColorSwatch::new("Monochrome", theme.colors.text),
                ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                ColorSwatch::new("Violet", Rgba::hex(0x8B5CF6)),
                ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
                ColorSwatch::new("Rose", Rgba::hex(0xF43F5E)),
                ColorSwatch::new("Amber", Rgba::hex(0xF59E0B)),
            ];
            ui!(arena, theme =>
                Column(
                    w: bar_w,
                    child: ColorPicker(
                        swatches,
                        state.color.selected,
                        |i| { crate::Msg::Preview(crate::PreviewMsg::Color(i)) },
                        label: "Accent Token Swatch",
                    ),
                )
            )
        }
        ComponentId::Meter => {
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
            ui!(arena, theme =>
                Column(
                    w: bar_w,
                    gap: theme.space.md,
                    children: [
                        Row(
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    format!(
                                        "Load: {}% (step +18%)",
                                        state.meter_value.round() as u32
                                    ),
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::MeterStep),
                                ),
                                Button(
                                    if state.meter_segmented {
                                        "Style: Segmented"
                                    } else {
                                        "Style: Continuous"
                                    },
                                    variant: ButtonVariant::Ghost,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::MeterSegments),
                                ),
                            ],
                        ),
                        m1,
                        m2,
                    ],
                )
            )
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
            ui!(arena, theme => Column(w: bar_w, child: BarList(folders, percent: true)))
        }
        ComponentId::Island => crate::examples::island::status_island(arena, theme, true),
        ComponentId::InteractiveTabs => {
            let variants = [
                ("Underline", TabVariant::Underline),
                ("Pill", TabVariant::Pill),
                ("Enclosed", TabVariant::Enclosed),
            ];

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
                let panel = ui!(arena, theme =>
                    Column(
                        gap: theme.space.xs,
                        children: [
                            Text(
                                *heading,
                                color: theme.colors.text,
                                size: theme.type_scale.label,
                                weight: SemiBold,
                            ),
                            Text(
                                *body_copy,
                                color: theme.colors.text_muted,
                                size: theme.type_scale.small,
                            ),
                        ],
                    )
                );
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

            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.md,
                    children: [
                        Row(
                            gap: theme.space.xs,
                            children: [
                                for (i, (lbl, var)) in variants.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.itabs_variant == *var {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::ItabsVariant(i)),
                                    )
                                }
                            ],
                        ),
                        InteractiveTabs(
                            items,
                            state.itabs_active,
                            variant: state.itabs_variant,
                            size: state.size,
                            trailing: Row(
                                items_center,
                                justify_center,
                                p: 5.0,
                                rounded: theme.radius.sm,
                                hover_bg: theme.colors.hover,
                                accessible: eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    "Restore all tabs",
                                ),
                                on_click: crate::Msg::Preview(crate::PreviewMsg::ItabsReset),
                                child: Icon(
                                    IconKind::Plus,
                                    size: 13.0,
                                    color: theme.colors.text_muted,
                                ),
                            ),
                        ),
                        if state.itabs_open.iter().all(|&open| !open) {
                            let empty_btn = ui!(arena, theme =>
                                Button(
                                    "Restore All Tabs",
                                    variant: ButtonVariant::Secondary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::ItabsReset),
                                )
                            );
                            empty_btn
                        }
                    ],
                )
            )
        }
        ComponentId::ModalDialog => {
            let sizes = [
                ("Sm", DialogSize::Sm),
                ("Md", DialogSize::Md),
                ("Lg", DialogSize::Lg),
                ("Xl", DialogSize::Xl),
            ];

            let tones = [
                ("Neutral", DialogTone::Neutral),
                ("Info", DialogTone::Info),
                ("Warning", DialogTone::Warning),
                ("Destructive", DialogTone::Destructive),
            ];

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: 4.0,
                            children: [
                                for (i, (lbl, sz)) in sizes.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.mdialog_size == *sz {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::MdialogSize(i)),
                                    )
                                }
                            ],
                        ),
                        Row(
                            gap: 4.0,
                            children: [
                                for (i, (lbl, tn)) in tones.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.mdialog_tone == *tn {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::MdialogTone(i)),
                                    )
                                }
                            ],
                        ),
                        Button(
                            if state.mdialog_dismiss_scrim {
                                "Backdrop Click: Dismiss"
                            } else {
                                "Backdrop Click: Locked"
                            },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::MdialogScrimToggle),
                        ),
                        Button(
                            "Open Modal Dialog",
                            variant: if state.mdialog_tone == DialogTone::Destructive {
                                ButtonVariant::Danger
                            } else {
                                ButtonVariant::Primary
                            },
                            on_click: crate::Msg::Preview(crate::PreviewMsg::MdialogOpen),
                        ),
                    ],
                )
            )
        }
        ComponentId::Typeset => {
            let sample = "\
## Pure Rust Typeset

Three controls — **size**, **leading**, and **flow** — drive headings, lists, blockquotes, and tables natively on the GPU.

- **Theme-native.** Inherits your active Dark, Light, or Cobalt palette.
- **Append-stable.** Built for streaming Markdown without layout shift.

```rust
Typeset::markdown(src).preset(TypesetPreset::Docs).build(arena, theme)
```
";
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.md,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            children: [
                                Row(
                                    gap: 4.0,
                                    children: [
                                        for (i, &p) in TypesetPreset::ALL.iter().enumerate() {
                                            Button(
                                                p.label(),
                                                variant: if state.typeset_preview_preset == p {
                                                    ButtonVariant::Primary
                                                } else {
                                                    ButtonVariant::Secondary
                                                },
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Preview(
                                                    crate::PreviewMsg::TypesetPreset(i),
                                                ),
                                            )
                                        }
                                    ],
                                ),
                                Button(
                                    "Open Typeset Builder",
                                    variant: ButtonVariant::Ghost,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::TypesetOpenBuilder),
                                ),
                            ],
                        ),
                        Column(
                            w_full,
                            p: theme.space.lg,
                            bg: theme.colors.canvas,
                            border: (1.0, theme.colors.border),
                            rounded: theme.radius.lg,
                            child: Typeset::markdown(sample).preset(state.typeset_preview_preset),
                        ),
                    ],
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
