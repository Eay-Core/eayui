#![allow(unused_imports)]
use crate::catalog::ComponentId;
use eayui_components::{
    Accordion, AccordionItem, AlertBanner, Animate, AnimateGroup, AnimatePreset, AppShell,
    AspectRatio, Attachment, Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount,
    AvatarImage, AvatarShape, AvatarSize, AvatarStatus, Badge, BadgeTone, Breadcrumb,
    BreadcrumbItem, Button, ButtonGroup, ButtonSize, ButtonVariant, Calendar, Card, Carousel,
    CarouselItem, Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChatMarker,
    ChatMessage, ChatRole, Checkbox, CheckboxState, ChipItem, Chips, CodeBlock, CodeEditor,
    CodeEditorTab, Collapsible, ColorPicker, ColorSwatch, ColumnAlign, Combobox, ComboboxOption,
    ContextMenu, ControlSize, ControlState, DataTable, DatePicker, DialogSize, DialogTone, Drawer,
    DropdownMenu, Dropzone, Empty, FormField, HoverCard, Icon, IconKind, InputGroup, InputOtp,
    InputPrompt, InteractiveTabItem, InteractiveTabs, Kbd, Label, LayoutGrid, MenuItem, Menubar,
    MenubarMenu, Meter, MeterTone, MultiSelect, MultiSelectOption, NavMenuItem, Navbar,
    NavigationMenu, Pagination, Popover, ProgressBar, RadioGroup, RadioItem, RadioOrientation,
    Rating, Resizable, ScrollArea, Select, SelectOption, Separator, SheetSide, Sidebar,
    SidebarGroup, SidebarItem, SidebarSubItem, Skeleton, Slider, Sonner, SonnerItem, SortDirection,
    Spinner, StatTile, Status, StatusKind, StepItem, StepStatus, Stepper, Steps, StepsOrientation,
    Switch, TabVariant, Table, TableColumn, TableRow, Tabs, TextArea, TextInput, Toast, ToastTone,
    Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip, TooltipContent,
    TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas, TreemapItem, TreemapTone,
    Typeset, TypesetPreset, UserTile, VirtualList, ui,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_semibold,
};

use super::actions::*;
use super::code_editor_state::*;
use super::state::PreviewState;

pub(super) fn build_workspace_editors_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let node = match id {
        ComponentId::ChatMessage => {
            let att = ui!(arena, theme => Attachment("shader.wgsl", meta: "4.2 KB"));
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.sm,
                    children: [
                        ChatMarker("Today"),
                        ChatMessage(
                            "You",
                            "Can eayui render 70 components natively in Pure Rust GPU?",
                            ChatRole::User,
                            timestamp: "18:04",
                            id: 1,
                        ),
                        ChatMessage(
                            "Antigravity",
                            "Yes! Every component runs on wgpu + taffy + cosmic-text at 120 FPS.",
                            ChatRole::Assistant,
                            timestamp: "18:05",
                            attachments: [att],
                            id: 2,
                        ),
                    ],
                )
            )
        }
        ComponentId::InputPrompt => {
            let att = ui!(arena, theme =>
                Attachment(
                    "Cargo.toml",
                    meta: "1.1 KB",
                    on_remove: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            );
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    child: InputPrompt(
                        "",
                        crate::Msg::Preview(crate::PreviewMsg::Primary),
                        model_badge: "eayui-gpu",
                        attachments: [att],
                        on_attach: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                )
            )
        }
        ComponentId::ButtonGroup => {
            let g_back = ui!(arena, theme =>
                ButtonGroup(
                    [
                        Button(
                            "",
                            a11y_label: "Back",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            leading_icon: IconKind::ArrowLeft,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    ],
                )
            );
            let g_mid = ui!(arena, theme =>
                ButtonGroup(
                    [
                        Button(
                            "Archive",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                        ),
                        Button(
                            "Report",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                    ],
                )
            );
            let g_end = ui!(arena, theme =>
                ButtonGroup(
                    [
                        Button(
                            "Snooze",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                        ),
                        Button(
                            "",
                            a11y_label: "More options",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            leading_icon: IconKind::ChevronDown,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                        ),
                    ],
                )
            );
            ui!(arena, theme =>
                ButtonGroup([g_back, g_mid, g_end], nested: true, aria_label: "Mail actions")
            )
        }
        ComponentId::Chips => {
            let labels = ["Rust", "wgpu", "WASM", "120 FPS"];
            let items: Vec<ChipItem<'_>> = labels
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    let mut item = ChipItem::new(*lbl, state.chips_active[i])
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(i)));
                    if state.chips_active[i] {
                        item =
                            item.on_remove(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(i)));
                    }
                    item
                })
                .collect();
            ui!(arena, theme => Chips(items))
        }
        ComponentId::Status => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.sm,
                children: [
                    Status("Online", StatusKind::Online),
                    Status("Building", StatusKind::Building),
                    Status("Degraded", StatusKind::Degraded),
                    Status("Offline", StatusKind::Offline),
                ],
            )
        ),
        ComponentId::MultiSelect => {
            let opts = ["Metal", "Vulkan", "WebGPU", "WebGL2"];
            let items: Vec<MultiSelectOption<'_>> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    MultiSelectOption::new(
                        *lbl,
                        state.multiselect_selected[i],
                        crate::Msg::Preview(crate::PreviewMsg::MultiselectOpt(i)),
                    )
                })
                .collect();
            ui!(arena, theme =>
                MultiSelect(
                    items,
                    state.select_open,
                    crate::Msg::Preview(crate::PreviewMsg::SelectToggle),
                    width: bar_w,
                )
            )
        }
        ComponentId::Dropzone => ui!(arena, theme =>
            Column(
                w: stage_w,
                gap: theme.space.xs,
                children: [
                    Dropzone(
                        "Drop WGSL shaders or assets here",
                        crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    if state.dropped_files.is_empty() {
                        Text(
                            "Drop a file on the window, or paste one, to see its name here.",
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        )
                    }
                    for name in &state.dropped_files {
                        Text(
                            format!("Received: {name}"),
                            color: theme.colors.text,
                            size: theme.type_scale.caption,
                        )
                    }
                ],
            )
        ),
        ComponentId::Toolbar => {
            let tg = ui!(arena, theme =>
                ToggleGroup(
                    [
                        // Two pressed = independent toggles (bold + italic), not single-select.
                        ToggleGroupItem::new("B", true, crate::previews::ACT_PREVIEW_SECONDARY),
                        ToggleGroupItem::new("I", true, crate::previews::ACT_PREVIEW_SECONDARY),
                        ToggleGroupItem::new("U", false, crate::previews::ACT_PREVIEW_SECONDARY),
                    ],
                    size: ControlSize::Sm,
                )
            );
            let sep = Separator::vertical().length(18.0).build(arena, theme);
            let kbd = ui!(arena, theme => Kbd("Cmd+S"));
            let save = ui!(arena, theme =>
                Button(
                    "Save",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                )
            );
            ui!(arena, theme => Toolbar([tg, sep, kbd, save]))
        }
        ComponentId::Animate | ComponentId::AnimateGroup => {
            let preset_names = [
                "Fade",
                "SlideUp",
                "SlideDown",
                "SlideLeft",
                "SlideRight",
                "Pop",
            ];
            let preset = match state.animate_preset_idx % 6 {
                0 => AnimatePreset::Fade,
                2 => AnimatePreset::SlideDown,
                3 => AnimatePreset::SlideLeft,
                4 => AnimatePreset::SlideRight,
                5 => AnimatePreset::Pop,
                _ => AnimatePreset::SlideUp,
            };

            let stage_node = if id == ComponentId::Animate {
                let card = Card::new("GPU Animated Card")
                    .subtitle("Pure Rust opacity + translate_y cubic ease-out at 120 FPS.")
                    .children([ui!(arena, theme =>
                        Badge(preset_names[state.animate_preset_idx % 6], tone: BadgeTone::Accent)
                    )])
                    .build(arena, theme);
                ui!(arena, theme =>
                    Animate(
                        1000 + state.animate_replay_gen,
                        card,
                        preset: preset,
                        duration_ms: 380,
                        distance: 22.0,
                        w_full: true,
                    )
                )
            } else {
                let items: Vec<NodeId> = [
                    ("01 · Layout Engine", "Taffy Flexbox with zero DOM overhead"),
                    (
                        "02 · SDF Shader",
                        "Instanced rounded rects & soft drop shadows",
                    ),
                    ("03 · Glyph Atlas", "Cached Geist & JetBrains Mono shaping"),
                    (
                        "04 · Stagger Motion",
                        "Per-node GPU opacity & cubic ease-out",
                    ),
                ]
                .into_iter()
                .map(|(ttl, sub)| {
                    ui!(arena, theme =>
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            px: theme.space.md,
                            py: theme.space.sm,
                            bg: theme.colors.surface,
                            border: (1.0, theme.colors.border),
                            rounded: theme.radius.md,
                            children: [
                                Text(
                                    ttl,
                                    color: theme.colors.text,
                                    size: theme.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Text(
                                    sub,
                                    color: theme.colors.text_muted,
                                    size: theme.type_scale.caption,
                                ),
                            ],
                        )
                    )
                })
                .collect();
                ui!(arena, theme =>
                    AnimateGroup(
                        2000 + state.animate_replay_gen,
                        items,
                        preset: preset,
                        stagger_ms: 70,
                        duration_ms: 360,
                        distance: 20.0,
                        gap: theme.space.xs,
                    )
                )
            };

            ui!(arena, theme =>
                Column(
                    w: stage_w.max(460.0),
                    gap: theme.space.md,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    "Replay Animation",
                                    variant: ButtonVariant::Primary,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::AnimateReplay),
                                ),
                                Row(
                                    gap: 4.0,
                                    children: [
                                        for (i, lbl) in preset_names.iter().enumerate() {
                                            Button(
                                                *lbl,
                                                variant: if state.animate_preset_idx % 6 == i {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Ghost
                                                },
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Preview(
                                                    crate::PreviewMsg::AnimatePreset(i),
                                                ),
                                            )
                                        }
                                    ],
                                ),
                            ],
                        ),
                        stage_node,
                    ],
                )
            )
        }
        ComponentId::Sheet => {
            let sides = [
                ("Right", SheetSide::Right),
                ("Left", SheetSide::Left),
                ("Top", SheetSide::Top),
                ("Bottom", SheetSide::Bottom),
            ];
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Row(
                            gap: 4.0,
                            children: [
                                for (i, (lbl, side)) in sides.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.sheet_side == *side {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Preview(crate::PreviewMsg::SheetSide(i)),
                                    )
                                }
                            ],
                        ),
                        Button(
                            "Open Sheet Overlay",
                            variant: ButtonVariant::Primary,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::OpenSheet),
                        ),
                    ],
                )
            )
        }
        ComponentId::CodeBlock => {
            let sample = "use eayui_components::{Button, ButtonVariant};\n\npub fn deploy_action(arena: &mut UiArena, theme: &EayTheme) -> NodeId {\n    Button::new(\"Compile WASM\")\n        .variant(ButtonVariant::Primary)\n        .on_click(ACT_BUILD)\n        .build(arena, theme)\n}";
            ui!(arena, theme =>
                Column(
                    w_full,
                    max_w: stage_w.max(580.0),
                    child: CodeBlock(
                        sample,
                        filename: "src/actions.rs",
                        language: "rust",
                        highlighted_lines: [4, 5],
                        copied: state.code_block_copied,
                        on_copy: crate::Msg::Preview(crate::PreviewMsg::CodeCopy),
                    ),
                )
            )
        }
        ComponentId::CodeEditor => {
            let ce = &state.code_editor;
            let active_idx = ce.active_tab.min(2);
            let buf = ce.active_buffer();
            let tabs: Vec<CodeEditorTab<'_>> = CE_TAB_SPECS
                .iter()
                .enumerate()
                .map(|(i, &(name, lang))| {
                    CodeEditorTab::new(
                        name,
                        lang,
                        crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::Tab(i))),
                    )
                    .modified(ce.buffers[i].dirty)
                })
                .collect();
            let field = crate::fields_bridge::fid(crate::FocusedField::CodeEditor);
            ui!(arena, theme =>
                Column(
                    w_full,
                    max_w: stage_w.max(640.0),
                    gap: 8.0,
                    children: [
                        CodeEditor(
                            &buf.source,
                            field_id: field + active_idx as u64,
                            tabs: (tabs, active_idx),
                            cursor: (buf.cursor_line, buf.cursor_col),
                            selection: buf.selection_range(),
                            focused: ce.focused,
                            line_numbers: ce.line_numbers,
                            height: 270.0,
                            scroll_id: SCROLL_CE_MAIN,
                            on_focus: crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::Focus)),
                            on_line_click: |i| crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::Line(i))),
                            on_copy: crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::Copy)),
                            copied: ce.copied,
                            on_toggle_lines: crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::ToggleLines)),
                            on_reset: crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::Reset)),
                        ),
                        Text(
                            "Click to type · Cmd/Ctrl+A/C/X/V/Z (Select, Copy, Cut, Paste, Undo/Redo) · Shift+Arrows select · Alt+Arrows word jump · Tab/Shift+Tab indent",
                            color: theme.colors.text_muted,
                            size: 11.0,
                        ),
                    ],
                )
            )
        }
        ComponentId::TreeView => ui!(arena, theme =>
            Column(
                w: stage_w,
                child: TreeView(
                    [
                        TreeNode::branch(
                            "crates",
                            state.tree_expanded[0],
                            crate::Msg::Preview(crate::PreviewMsg::TreeToggle(0)),
                            [
                                TreeNode::leaf(
                                    "eayui-core/src/renderer.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(0)),
                                )
                                .selected(state.tree_selected == 0)
                                .badge("wgsl"),
                                TreeNode::leaf(
                                    "eayui-components/src/lib.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(1)),
                                )
                                .selected(state.tree_selected == 1)
                                .badge("80"),
                                TreeNode::leaf(
                                    "eayui-docs/src/lib.rs",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(2)),
                                )
                                .selected(state.tree_selected == 2)
                                .badge("wasm"),
                            ],
                        ),
                        TreeNode::branch(
                            "docs",
                            state.tree_expanded[1],
                            crate::Msg::Preview(crate::PreviewMsg::TreeToggle(1)),
                            [
                                TreeNode::leaf(
                                    "ARCHITECTURE.md",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(3)),
                                )
                                .selected(state.tree_selected == 3),
                                TreeNode::leaf(
                                    "COMPONENTS.md",
                                    crate::Msg::Preview(crate::PreviewMsg::TreeSelect(4)),
                                )
                                .selected(state.tree_selected == 4),
                            ],
                        ),
                    ],
                ),
            )
        ),
        ComponentId::Steps => {
            let labels = [
                ("Configure", "Tokens & layout"),
                ("Compile", "wasm32 release"),
                ("Verify", "80 unit tests"),
                ("Publish", "Serve WASM"),
            ];
            let items: Vec<StepItem<'_>> = labels
                .iter()
                .enumerate()
                .map(|(i, (ttl, desc))| {
                    let status = if i < state.steps_current {
                        StepStatus::Completed
                    } else if i == state.steps_current {
                        StepStatus::Current
                    } else {
                        StepStatus::Upcoming
                    };
                    StepItem::new(*ttl, status)
                        .description(*desc)
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::Steps(i)))
                })
                .collect();
            ui!(arena, theme =>
                Column(
                    w: stage_w,
                    gap: theme.space.md,
                    children: [
                        Button(
                            if state.steps_vertical {
                                "Orientation: Vertical (switch)"
                            } else {
                                "Orientation: Horizontal (switch)"
                            },
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::StepsOrient),
                        ),
                        Steps(
                            items,
                            orientation: if state.steps_vertical {
                                StepsOrientation::Vertical
                            } else {
                                StepsOrientation::Horizontal
                            },
                        ),
                    ],
                )
            )
        }
        ComponentId::Timeline => {
            super::workspace_editors_timeline::timeline_preview(arena, theme, stage_w)
        }
        _ => return None,
    };
    Some(node)
}
