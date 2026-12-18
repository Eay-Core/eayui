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
    Switch, TabVariant, Table, TableColumn, TableRow, Tabs, TextArea, TextInput, Timeline,
    TimelineItem, TimelineMarker, TimelineOrientation, TimelineRailStyle, TimelineStatus, Toast,
    ToastTone, Toggle, ToggleGroup, ToggleGroupItem, ToggleVariant, Toolbar, Tooltip,
    TooltipContent, TooltipPlacement, TooltipProvider, TreeNode, TreeView, TreemapCanvas,
    TreemapItem, TreemapTone, Typeset, TypesetPreset, UserTile, VirtualList,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, auto_set_action, auto_toggle_action, div,
    text, text_bold, text_medium, text_semibold,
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
    let component = id;
    let stage_w = (arena.viewport_width - 540.0).clamp(320.0, 560.0);
    let bar_w = stage_w.min(360.0);
    let _ = (component, stage_w, bar_w);
    let node = match id {
        ComponentId::ChatMessage => {
            let att = Attachment::new("shader.wgsl")
                .meta("4.2 KB")
                .build(arena, theme);
            let mk = ChatMarker::new("Today").build(arena, theme);
            let m1 = ChatMessage::new(
                "You",
                "Can eayui render 70 components natively in Pure Rust GPU?",
                ChatRole::User,
            )
            .timestamp("18:04")
            .id(1)
            .build(arena, theme);
            let m2 = ChatMessage::new(
                "Antigravity",
                "Yes! Every component runs on wgpu + taffy + cosmic-text at 120 FPS.",
                ChatRole::Assistant,
            )
            .timestamp("18:05")
            .attachments([att])
            .id(2)
            .build(arena, theme);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.sm)
                .children([mk, m1, m2])
                .build(arena)
        }
        ComponentId::InputPrompt => {
            let att = Attachment::new("Cargo.toml")
                .meta("1.1 KB")
                .on_remove(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let prompt = InputPrompt::new("", ACT_PREVIEW_PRIMARY)
                .model_badge("eayui-gpu")
                .attachments([att])
                .on_attach(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            div().col().w(stage_w).child(prompt).build(arena)
        }
        ComponentId::ButtonGroup => {
            let g_back = ButtonGroup::new([Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme)])
            .build(arena, theme);
            let g_mid = ButtonGroup::new([
                Button::new("Archive")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, theme),
                Button::new("Report")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
            ])
            .build(arena, theme);
            let g_end = ButtonGroup::new([
                Button::new("Snooze")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, theme),
                Button::new("")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .leading_icon(IconKind::ChevronDown)
                    .on_click(ACT_PREVIEW_DROPDOWN_TOGGLE)
                    .build(arena, theme),
            ])
            .build(arena, theme);
            ButtonGroup::new([g_back, g_mid, g_end])
                .nested(true)
                .aria_label("Mail actions")
                .build(arena, theme)
        }
        ComponentId::Chips => {
            let labels = ["Rust", "wgpu", "WASM", "120 FPS"];
            let items: Vec<ChipItem<'_>> = labels
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    let mut item = ChipItem::new(*lbl, state.chips_active[i])
                        .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + i as u64);
                    if state.chips_active[i] {
                        item = item.on_remove(ACT_PREVIEW_CHIP_TOGGLE_BASE + i as u64);
                    }
                    item
                })
                .collect();
            Chips::new(items).build(arena, theme)
        }
        ComponentId::Status => div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([
                Status::new("Online", StatusKind::Online).build(arena, theme),
                Status::new("Building", StatusKind::Building).build(arena, theme),
                Status::new("Degraded", StatusKind::Degraded).build(arena, theme),
                Status::new("Offline", StatusKind::Offline).build(arena, theme),
            ])
            .build(arena),
        ComponentId::MultiSelect => {
            let opts = ["Metal", "Vulkan", "WebGPU", "WebGL2"];
            let items: Vec<MultiSelectOption<'_>> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    MultiSelectOption::new(
                        *lbl,
                        state.multiselect_selected[i],
                        ACT_PREVIEW_MULTISELECT_OPT_BASE + i as u64,
                    )
                })
                .collect();
            MultiSelect::new(items, state.select_open, ACT_PREVIEW_SELECT_TOGGLE)
                .width(bar_w)
                .build(arena, theme)
        }
        ComponentId::Dropzone => {
            let dz = Dropzone::new("Drop WGSL shaders or assets here", ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            div().col().w(stage_w).child(dz).build(arena)
        }
        ComponentId::Toolbar => {
            let tg = ToggleGroup::new([
                // Two pressed = independent toggles (bold + italic), not single-select.
                ToggleGroupItem::new("B", true, ACT_PREVIEW_SECONDARY),
                ToggleGroupItem::new("I", true, ACT_PREVIEW_SECONDARY),
                ToggleGroupItem::new("U", false, ACT_PREVIEW_SECONDARY),
            ])
            .size(ControlSize::Sm)
            .build(arena, theme);
            let sep = Separator::vertical().length(18.0).build(arena, theme);
            let kbd = Kbd::new("Cmd+S").build(arena, theme);
            let save = Button::new("Save")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            Toolbar::new([tg, sep, kbd, save]).build(arena, theme)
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
            let replay = Button::new("Replay Animation")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_ANIMATE_REPLAY)
                .build(arena, theme);
            let preset_btns: Vec<NodeId> = preset_names
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if state.animate_preset_idx % 6 == i {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_ANIMATE_PRESET_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let controls = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .children([
                    replay,
                    div().row().gap(4.0).children(preset_btns).build(arena),
                ])
                .build(arena);

            let stage_node = if component == ComponentId::Animate {
                let card = Card::new("GPU Animated Card")
                    .subtitle("Pure Rust opacity + translate_y cubic ease-out at 120 FPS.")
                    .children([Badge::new(preset_names[state.animate_preset_idx % 6])
                        .tone(BadgeTone::Accent)
                        .build(arena, theme)])
                    .build(arena, theme);
                Animate::new(1000 + state.animate_replay_gen, card)
                    .preset(preset)
                    .duration_ms(380)
                    .distance(22.0)
                    .w_full(true)
                    .build(arena)
            } else {
                let items: Vec<NodeId> = [
                    ("01 · Layout Engine", "Taffy Flexbox with zero DOM overhead"),
                    (
                        "02 · SDF Shader",
                        "Instanced rounded rects & soft drop shadows",
                    ),
                    ("03 · Glyph Atlas", "Cached Inter & JetBrains Mono shaping"),
                    (
                        "04 · Stagger Motion",
                        "Per-node GPU opacity & cubic ease-out",
                    ),
                ]
                .into_iter()
                .map(|(ttl, sub)| {
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(theme.space.md)
                        .py(theme.space.sm)
                        .bg(theme.colors.surface)
                        .border(1.0, theme.colors.border)
                        .rounded(theme.radius.md)
                        .children([
                            text_semibold(arena, ttl, theme.colors.text, theme.type_scale.small),
                            text(
                                arena,
                                sub,
                                theme.colors.text_muted,
                                theme.type_scale.caption,
                            ),
                        ])
                        .build(arena)
                })
                .collect();
                AnimateGroup::new(2000 + state.animate_replay_gen, items)
                    .preset(preset)
                    .stagger_ms(70)
                    .duration_ms(360)
                    .distance(20.0)
                    .gap(theme.space.xs)
                    .build(arena)
            };

            div()
                .col()
                .w(stage_w.max(460.0))
                .gap(theme.space.md)
                .children([controls, stage_node])
                .build(arena)
        }
        ComponentId::Sheet => {
            let sides = [
                ("Right", SheetSide::Right),
                ("Left", SheetSide::Left),
                ("Top", SheetSide::Top),
                ("Bottom", SheetSide::Bottom),
            ];
            let side_btns: Vec<NodeId> = sides
                .iter()
                .enumerate()
                .map(|(i, (lbl, side))| {
                    Button::new(*lbl)
                        .variant(if state.sheet_side == *side {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_PREVIEW_SHEET_SIDE_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let open_btn = Button::new("Open Sheet Overlay")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_SHEET)
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([
                    div().row().gap(4.0).children(side_btns).build(arena),
                    open_btn,
                ])
                .build(arena)
        }
        ComponentId::CodeBlock => {
            let sample = "use eayui_components::{Button, ButtonVariant};\n\npub fn deploy_action(arena: &mut UiArena, theme: &EayTheme) -> NodeId {\n    Button::new(\"Compile WASM\")\n        .variant(ButtonVariant::Primary)\n        .on_click(ACT_BUILD)\n        .build(arena, theme)\n}";
            let cb = CodeBlock::new(sample)
                .filename("src/actions.rs")
                .language("rust")
                .highlighted_lines([4, 5])
                .copied(state.code_block_copied)
                .on_copy(ACT_PREVIEW_CODE_COPY)
                .build(arena, theme);
            div()
                .col()
                .w_full()
                .max_w(stage_w.max(580.0))
                .child(cb)
                .build(arena)
        }
        ComponentId::CodeEditor => {
            let ce = &state.code_editor;
            let active_idx = ce.active_tab.min(2);
            let buf = ce.active_buffer();
            let tabs: Vec<CodeEditorTab<'_>> = CE_TAB_SPECS
                .iter()
                .enumerate()
                .map(|(i, &(name, lang))| {
                    CodeEditorTab::new(name, lang, ACT_CE_TAB_BASE + i as ActionId)
                        .modified(ce.buffers[i].dirty)
                })
                .collect();
            let field = crate::fields_bridge::fid(crate::FocusedField::CodeEditor);
            let editor = CodeEditor::new(&buf.source)
                .field_id(field + active_idx as u64)
                .tabs(tabs, active_idx)
                .cursor(buf.cursor_line, buf.cursor_col)
                .selection(buf.selection_range())
                .focused(ce.focused)
                .line_numbers(ce.line_numbers)
                .height(270.0)
                .scroll_id(SCROLL_CE_MAIN)
                .on_focus(ACT_CE_FOCUS)
                .on_line_click_base(ACT_CE_LINE_BASE)
                .on_copy(ACT_CE_COPY)
                .copied(ce.copied)
                .on_toggle_lines(ACT_CE_TOGGLE_LINES)
                .on_reset(ACT_CE_RESET)
                .build(arena, theme);
            let hint = text(
                arena,
                "Click to type · Cmd/Ctrl+A/C/X/V/Z (Select, Copy, Cut, Paste, Undo/Redo) · Shift+Arrows select · Alt+Arrows word jump · Tab/Shift+Tab indent",
                theme.colors.text_muted,
                11.0,
            );
            div()
                .col()
                .w_full()
                .max_w(stage_w.max(640.0))
                .gap(8.0)
                .children([editor, hint])
                .build(arena)
        }
        ComponentId::TreeView => {
            let tv = TreeView::new([
                TreeNode::branch(
                    "crates",
                    state.tree_expanded[0],
                    ACT_PREVIEW_TREE_TOGGLE_BASE,
                    [
                        TreeNode::leaf("eayui-core/src/renderer.rs", ACT_PREVIEW_TREE_SELECT_BASE)
                            .selected(state.tree_selected == 0)
                            .badge("wgsl"),
                        TreeNode::leaf(
                            "eayui-components/src/lib.rs",
                            ACT_PREVIEW_TREE_SELECT_BASE + 1,
                        )
                        .selected(state.tree_selected == 1)
                        .badge("80"),
                        TreeNode::leaf("eayui-docs/src/lib.rs", ACT_PREVIEW_TREE_SELECT_BASE + 2)
                            .selected(state.tree_selected == 2)
                            .badge("wasm"),
                    ],
                ),
                TreeNode::branch(
                    "docs",
                    state.tree_expanded[1],
                    ACT_PREVIEW_TREE_TOGGLE_BASE + 1,
                    [
                        TreeNode::leaf("ARCHITECTURE.md", ACT_PREVIEW_TREE_SELECT_BASE + 3)
                            .selected(state.tree_selected == 3),
                        TreeNode::leaf("COMPONENTS.md", ACT_PREVIEW_TREE_SELECT_BASE + 4)
                            .selected(state.tree_selected == 4),
                    ],
                ),
            ])
            .build(arena, theme);
            div().col().w(stage_w).child(tv).build(arena)
        }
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
                        .on_click(ACT_PREVIEW_STEPS_BASE + i as u64)
                })
                .collect();
            let toggle = Button::new(if state.steps_vertical {
                "Orientation: Vertical (switch)"
            } else {
                "Orientation: Horizontal (switch)"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPS_ORIENT)
            .build(arena, theme);
            let steps = Steps::new(items)
                .orientation(if state.steps_vertical {
                    StepsOrientation::Vertical
                } else {
                    StepsOrientation::Horizontal
                })
                .build(arena, theme);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children([toggle, steps])
                .build(arena)
        }
        ComponentId::Timeline => {
            const K_HORIZ: u64 = 0x746C_7072_0001;
            const K_RAIL: u64 = 0x746C_7072_0002;
            const K_MARKER: u64 = 0x746C_7072_0003;
            const K_ACTIVE: u64 = 0x746C_7072_0004;
            let horiz = arena.auto_bool(K_HORIZ, false);
            let rail_idx = arena.auto_int(K_RAIL, 0, 0, 4) as usize;
            let marker_idx = arena.auto_int(K_MARKER, 2, 0, 3) as usize;
            let active_idx = arena.auto_int(K_ACTIVE, 1, 0, 2) as usize;
            let rails = [
                ("Solid", TimelineRailStyle::Solid),
                ("Dashed", TimelineRailStyle::Dashed),
                ("Dotted", TimelineRailStyle::Dotted),
                ("Thick", TimelineRailStyle::Thick),
                ("Gradient", TimelineRailStyle::Gradient),
            ];
            let markers = [
                ("Dot", TimelineMarker::Dot),
                ("Number", TimelineMarker::Numbered),
                ("Icon", TimelineMarker::Icon),
                ("Ring", TimelineMarker::Ring),
            ];
            let orient_btn = Button::new(if horiz { "Horizontal" } else { "Vertical" })
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(auto_toggle_action(K_HORIZ))
                .build(arena, theme);
            let mut ctrl_kids = vec![orient_btn];
            for (i, &(lbl, _)) in rails.iter().enumerate() {
                ctrl_kids.push(
                    Button::new(lbl)
                        .variant(if rail_idx == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Sm)
                        .on_click(auto_set_action(K_RAIL, i as u16))
                        .build(arena, theme),
                );
            }
            for (i, &(lbl, _)) in markers.iter().enumerate() {
                ctrl_kids.push(
                    Button::new(lbl)
                        .variant(if marker_idx == i {
                            ButtonVariant::Outline
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Sm)
                        .on_click(auto_set_action(K_MARKER, i as u16))
                        .build(arena, theme),
                );
            }
            let controls = div()
                .row()
                .wrap()
                .w_full()
                .gap(4.0)
                .children(ctrl_kids)
                .build(arena);
            let tl = Timeline::new([
                TimelineItem::new("Published eayui v0.22 WASM", "Just now")
                    .description(
                        "GPU-instanced components compiled with spring reveals and zero DOM.",
                    )
                    .status(TimelineStatus::Completed)
                    .icon(IconKind::Check)
                    .badge("Released")
                    .on_click(auto_set_action(K_ACTIVE, 0)),
                TimelineItem::new("Spring Motion & Theme Studio", "12m ago")
                    .description(
                        "Modal, Sheet, AlertDialog, Select, Toast, Sonner, and live presets.",
                    )
                    .status(TimelineStatus::Active)
                    .icon(IconKind::Sparkles)
                    .badge("Active")
                    .on_click(auto_set_action(K_ACTIVE, 1)),
                TimelineItem::new("Strict Clippy & Contrast Audit", "48m ago")
                    .description("Verified WCAG AA contrast across Dark and Light studio themes.")
                    .status(TimelineStatus::Neutral)
                    .icon(IconKind::ShieldCheck)
                    .on_click(auto_set_action(K_ACTIVE, 2)),
            ])
            .orientation(if horiz {
                TimelineOrientation::Horizontal
            } else {
                TimelineOrientation::Vertical
            })
            .rail_style(rails[rail_idx].1)
            .marker(markers[marker_idx].1)
            .active_index(active_idx)
            .anim_id(0x746C_7072_0099)
            .build(arena, theme);
            div()
                .col()
                .w(stage_w)
                .gap(theme.space.md)
                .children([controls, tl])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
