//! Live interactive GPU previews for `SegmentedControl`, `DockPanel`,
//! `MarkdownEditor`, `DateRangePicker`, and `KanbanBoard`.

use super::PreviewState;
use super::pro_widgets_state::*;
use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, CodeBlock, DateRangePicker, DateRangePreset, DockPane,
    DockPanel, IconKind, KanbanBoard, KanbanCard, KanbanColumn, MarkdownEditor,
    MarkdownEditorVariant, SegmentOption, SegmentedControl, SegmentedSize, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

pub(super) fn build_pro_widgets_preview(
    arena: &mut UiArena,
    t: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let c = &t.colors;
    let p = &state.pro;

    let node = match id {
        ComponentId::SegmentedControl => {
            let sz = match p.seg_size {
                0 => SegmentedSize::Sm,
                2 => SegmentedSize::Lg,
                _ => SegmentedSize::Md,
            };

            let labels = ["Overview", "Metrics", "Shaders", "Export"];
            ui!(arena, t =>
                Column(
                    w_full,
                    max_w: 540.0,
                    items_center,
                    gap: 14.0,
                    children: [
                        Row(
                            wrap,
                            items_center,
                            gap: 6.0,
                            children: [
                                Button(
                                    "Sm",
                                    variant: if p.seg_size == 0 {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::demo_msg::ProMsg::SegSize(0),
                                    )),
                                ),
                                Button(
                                    "Md",
                                    variant: if p.seg_size == 1 {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::ProMsg::SegSize(1),
                                    )),
                                ),
                                Button(
                                    "Lg",
                                    variant: if p.seg_size == 2 {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::ProMsg::SegSize(2),
                                    )),
                                ),
                                Button(
                                    if p.seg_full_width {
                                        "Full Width: On"
                                    } else {
                                        "Full Width: Off"
                                    },
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::ProMsg::SegFullW,
                                    )),
                                ),
                            ],
                        ),
                        SegmentedControl(
                            [
                                SegmentOption::new(
                                    "Overview",
                                    crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::demo_msg::ProMsg::Seg(0),
                                    )),
                                )
                                .icon(IconKind::Grid),
                                SegmentOption::new(
                                    "Metrics",
                                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::Seg(1))),
                                )
                                .badge("120fps"),
                                SegmentOption::new(
                                    "Shaders",
                                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::Seg(2))),
                                )
                                .icon(IconKind::Sparkles),
                                SegmentOption::new(
                                    "Export",
                                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::Seg(3))),
                                ),
                            ],
                            p.seg_active,
                            size: sz,
                            full_width: p.seg_full_width,
                            disabled: state.control_state.disabled,
                        ),
                        Text(
                            format!("Active segment: {}", labels[p.seg_active.min(3)]),
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                )
            )
        }
        ComponentId::DockPanel => {
            let files = ["main.rs", "shader.wgsl", "theme.toml"];
            let active_file = files[p.dock_active_file.min(2)];
            let left_body = ui!(arena, t =>
                Column(
                    w_full,
                    gap: 4.0,
                    children: [
                        for (i, &fname) in files.iter().enumerate() {
                            Button(
                                fname,
                                variant: if p.dock_active_file == i {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Ghost
                                },
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockFile(
                                    i,
                                ))),
                            )
                        }
                    ],
                )
            );

            let (center_lines, lang) = match p.dock_active_file {
                1 => (
                    "// WGSL SDF rounded-rect pipeline\n@fragment fn fs_main(in: VsOut) -> @location(0) vec4<f32> {\n    let d = sdf_round_rect(in.local, in.half, in.radius);\n    return vec4<f32>(in.color.rgb, in.color.a * aa(d));\n}",
                    "wgsl",
                ),
                2 => (
                    "[theme]\nbase = \"zinc\"\nmode = \"dark\"\nradius_px = 10.0\naccent = \"#3B82F6\"",
                    "toml",
                ),
                _ => (
                    "fn main() -> eayui_core::Result<()> {\n    eayui_core::run_app(StudioApp::default())\n}",
                    "rust",
                ),
            };

            let right_body = ui!(arena, t =>
                Column(
                    w_full,
                    gap: 6.0,
                    children: [
                        Text("Target: wasm32", color: c.text, size: 11.5, weight: Medium),
                        Text("Backend: WebGPU / WebGL2", color: c.text_muted, size: 11.0),
                        Text("Draw calls: 2 instanced", color: c.text_muted, size: 11.0),
                    ],
                )
            );

            let bottom_body = ui!(arena, t =>
                Column(
                    w_full,
                    gap: 3.0,
                    children: [
                        Text(
                            "[ok] Compiled eayui-docs (wasm32-unknown-unknown)",
                            color: c.accent,
                            size: 11.0,
                            family: Mono,
                        ),
                        Text(
                            format!(
                                "[ok] {} pure Rust GPU components ready",
                                crate::stats::COMPONENT_COUNT
                            ),
                            color: c.text_muted,
                            size: 11.0,
                            family: Mono,
                        ),
                    ],
                )
            );

            ui!(arena, t =>
                Column(
                    w_full,
                    max_w: 680.0,
                    child: DockPanel(
                        "eayui IDE Workspace",
                        active_file,
                        CodeBlock(
                            center_lines,
                            language: lang,
                            filename: active_file,
                            highlighted_lines: [2],
                        ),
                        left_pane: DockPane::new(
                            "Explorer",
                            p.dock_left_open,
                            140.0,
                            left_body,
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockLeft)),
                        ),
                        right_pane: DockPane::new(
                            "Inspector",
                            p.dock_right_open,
                            156.0,
                            right_body,
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockRight)),
                        ),
                        bottom_pane: DockPane::new(
                            "Console",
                            p.dock_bottom_open,
                            74.0,
                            bottom_body,
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockBottom)),
                        ),
                        height: 310.0,
                        status: "Drag a splitter to resize · panes scroll",
                    ),
                )
            )
        }
        ComponentId::MarkdownEditor => ui!(arena, t =>
            Column(
                w_full,
                max_w: 780.0,
                gap: 10.0,
                children: [
                    MarkdownEditor(
                        &p.md_source,
                        p.md_mode,
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdFocus)),
                        |i| {
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdMode(
                                i,
                            )))
                        },
                        |i| {
                            crate::Msg::Demo(crate::DemoMsg::Pro(
                                crate::demo_msg::ProMsg::MdInsert(i),
                            ))
                        },
                        field_id: crate::fields::FIELD_MD_EDITOR,
                        variant: p.md_variant,
                        title: "README.md",
                        focused: state.md_editor_focused
                            || crate::fields::field_focused(arena, crate::fields::FIELD_MD_EDITOR),
                        on_copy: (
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdCopy)),
                            p.md_copied,
                        ),
                        height: 340.0,
                        scroll_ids: (SCROLL_PRO_MD_SRC, SCROLL_PRO_MD_PREV),
                    ),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    Text("Variant:", color: c.text_muted, size: 11.5),
                                    for (i, (lbl, v)) in [
                                        ("Default", MarkdownEditorVariant::Default),
                                        ("Minimal", MarkdownEditorVariant::Minimal),
                                        ("Borderless", MarkdownEditorVariant::Borderless),
                                        ("Document", MarkdownEditorVariant::Document),
                                    ]
                                    .into_iter()
                                    .enumerate() {
                                        Button(
                                            lbl,
                                            variant: if p.md_variant == v {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Outline
                                            },
                                            size: ButtonSize::Xs,
                                            on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                                crate::ProMsg::MdVariant(i),
                                            )),
                                        )
                                    }
                                ],
                            ),
                            Button(
                                "Reset Sample",
                                leading_icon: IconKind::RotateCcw,
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Xs,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdReset)),
                            ),
                        ],
                    ),
                ],
            )
        ),
        ComponentId::DateRangePicker => ui!(arena, t =>
            Column(
                items_center,
                child: DateRangePicker(
                    p.dr_year,
                    p.dr_month,
                    |i| crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrDay(i))),
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPrev)),
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrNext)),
                    range: (p.dr_start, p.dr_end),
                    presets: [
                        DateRangePreset::new(
                            "7-Day Window",
                            crate::Msg::Demo(crate::DemoMsg::Pro(
                                crate::demo_msg::ProMsg::DrPreset(0),
                            )),
                        ),
                        DateRangePreset::new(
                            "Sprint (14d)",
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPreset(1))),
                        ),
                        DateRangePreset::new(
                            "4-Week Cycle",
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPreset(2))),
                        ),
                    ],
                    on_clear: crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrClear)),
                ),
            )
        ),
        ComponentId::KanbanBoard => {
            let make_cards = |col_idx: usize| -> Vec<KanbanCard<'_>> {
                p.kb_cards
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.col == col_idx)
                    .map(|(idx, item)| {
                        let left = (col_idx > 0).then_some(eayui_core::Action::from(
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::KbLeft(idx))),
                        ));
                        let right = (col_idx < 2).then_some(eayui_core::Action::from(
                            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::KbRight(idx))),
                        ));
                        KanbanCard::new(item.title, item.tag, item.assignee)
                            .priority(item.priority)
                            .progress(item.progress)
                            .move_actions(left, right)
                    })
                    .collect()
            };

            ui!(arena, t =>
                Column(
                    w_full,
                    max_w: 720.0,
                    gap: 10.0,
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            children: [
                                Text(
                                    "Click ← / → to move cards across columns (In Progress WIP cap = 2)",
                                    color: c.text_muted,
                                    size: 11.5,
                                ),
                                Button(
                                    if p.kb_compact {
                                        "Density: Compact"
                                    } else {
                                        "Density: Comfortable"
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Xs,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Pro(
                                        crate::ProMsg::KbCompact,
                                    )),
                                ),
                            ],
                        ),
                        KanbanBoard(
                            [
                                KanbanColumn::new("Backlog", make_cards(0)).on_add(
                                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::KbAdd)),
                                ),
                                KanbanColumn::new("In Progress", make_cards(1)).wip_limit(2),
                                KanbanColumn::new("Done", make_cards(2)),
                            ],
                            compact: p.kb_compact,
                        ),
                    ],
                )
            )
        }
        _ => return None,
    };
    Some(node)
}
