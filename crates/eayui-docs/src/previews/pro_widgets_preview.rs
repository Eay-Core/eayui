//! Live interactive GPU previews for `SegmentedControl`, `DockPanel`,
//! `MarkdownEditor`, `DateRangePicker`, and `KanbanBoard`.

use super::PreviewState;
use super::pro_widgets_state::*;
use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, CodeBlock, DateRangePicker, DateRangePreset, DockPane,
    DockPanel, IconKind, KanbanBoard, KanbanCard, KanbanColumn, MarkdownEditor,
    MarkdownEditorVariant, SegmentOption, SegmentedControl, SegmentedSize,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_mono};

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
            let ctrl = SegmentedControl::new(
                [
                    SegmentOption::new(
                        "Overview",
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::Seg(0))),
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
            )
            .size(sz)
            .full_width(p.seg_full_width)
            .disabled(state.control_state.disabled)
            .build(arena, t);

            let controls = div()
                .row()
                .wrap()
                .items_center()
                .gap(6.0)
                .children([
                    Button::new("Sm")
                        .variant(if p.seg_size == 0 {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                            crate::demo_msg::ProMsg::SegSize(0),
                        )))
                        .build(arena, t),
                    Button::new("Md")
                        .variant(if p.seg_size == 1 {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                            crate::ProMsg::SegSize(1),
                        )))
                        .build(arena, t),
                    Button::new("Lg")
                        .variant(if p.seg_size == 2 {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                            crate::ProMsg::SegSize(2),
                        )))
                        .build(arena, t),
                    Button::new(if p.seg_full_width {
                        "Full Width: On"
                    } else {
                        "Full Width: Off"
                    })
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                        crate::ProMsg::SegFullW,
                    )))
                    .build(arena, t),
                ])
                .build(arena);

            let labels = ["Overview", "Metrics", "Shaders", "Export"];
            let status = text(
                arena,
                format!("Active segment: {}", labels[p.seg_active.min(3)]),
                c.text_muted,
                t.type_scale.caption,
            );
            div()
                .col()
                .w_full()
                .max_w(540.0)
                .items_center()
                .gap(14.0)
                .children([controls, ctrl, status])
                .build(arena)
        }
        ComponentId::DockPanel => {
            let files = ["main.rs", "shader.wgsl", "theme.toml"];
            let active_file = files[p.dock_active_file.min(2)];
            let explorer_items: Vec<NodeId> = files
                .iter()
                .enumerate()
                .map(|(i, &fname)| {
                    Button::new(fname)
                        .variant(if p.dock_active_file == i {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Xs)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                            crate::ProMsg::DockFile(i),
                        )))
                        .build(arena, t)
                })
                .collect();
            let left_body = div()
                .col()
                .w_full()
                .gap(4.0)
                .children(explorer_items)
                .build(arena);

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
            let center_body = CodeBlock::new(center_lines)
                .language(lang)
                .filename(active_file)
                .highlighted_lines([2])
                .build(arena, t);

            let right_body = div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    text_medium(arena, "Target: wasm32", c.text, 11.5),
                    text(arena, "Backend: WebGPU / WebGL2", c.text_muted, 11.0),
                    text(arena, "Draw calls: 2 instanced", c.text_muted, 11.0),
                ])
                .build(arena);

            let bottom_body = div()
                .col()
                .w_full()
                .gap(3.0)
                .children([
                    text_mono(
                        arena,
                        "[ok] Compiled eayui-docs (wasm32-unknown-unknown)",
                        c.accent,
                        11.0,
                    ),
                    text_mono(
                        arena,
                        "[ok] 141 pure Rust GPU components ready",
                        c.text_muted,
                        11.0,
                    ),
                ])
                .build(arena);

            let dock = DockPanel::new("eayui IDE Workspace", active_file, center_body)
                .left_pane(DockPane::new(
                    "Explorer",
                    p.dock_left_open,
                    140.0,
                    left_body,
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockLeft)),
                ))
                .right_pane(DockPane::new(
                    "Inspector",
                    p.dock_right_open,
                    156.0,
                    right_body,
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockRight)),
                ))
                .bottom_pane(DockPane::new(
                    "Console",
                    p.dock_bottom_open,
                    74.0,
                    bottom_body,
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DockBottom)),
                ))
                .height(310.0)
                .status("Drag a splitter to resize · panes scroll")
                .build(arena, t);

            div().col().w_full().max_w(680.0).child(dock).build(arena)
        }
        ComponentId::MarkdownEditor => {
            let editor = MarkdownEditor::new(
                &p.md_source,
                p.md_mode,
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdFocus)),
                eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdMode(i)))
                }),
                eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdInsert(i)))
                }),
            )
            .field_id(crate::fields::FIELD_MD_EDITOR)
            .variant(p.md_variant)
            .title("README.md")
            .focused(
                state.md_editor_focused
                    || crate::fields::field_focused(arena, crate::fields::FIELD_MD_EDITOR),
            )
            .on_copy(
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdCopy)),
                p.md_copied,
            )
            .height(340.0)
            .scroll_ids(SCROLL_PRO_MD_SRC, SCROLL_PRO_MD_PREV)
            .build(arena, t);

            let variant_btns: Vec<NodeId> = [
                ("Default", MarkdownEditorVariant::Default),
                ("Minimal", MarkdownEditorVariant::Minimal),
                ("Borderless", MarkdownEditorVariant::Borderless),
                ("Document", MarkdownEditorVariant::Document),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (lbl, v))| {
                Button::new(lbl)
                    .variant(if p.md_variant == v {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                        crate::ProMsg::MdVariant(i),
                    )))
                    .build(arena, t)
            })
            .collect();

            let reset = Button::new("Reset Sample")
                .leading_icon(IconKind::RotateCcw)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                    crate::ProMsg::MdReset,
                )))
                .build(arena, t);

            let controls = div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children([
                    div()
                        .row()
                        .wrap()
                        .items_center()
                        .gap(6.0)
                        .children([text(arena, "Variant:", c.text_muted, 11.5)])
                        .children(variant_btns)
                        .build(arena),
                    reset,
                ])
                .build(arena);

            div()
                .col()
                .w_full()
                .max_w(780.0)
                .gap(10.0)
                .children([editor, controls])
                .build(arena)
        }
        ComponentId::DateRangePicker => {
            let picker = DateRangePicker::new(
                p.dr_year,
                p.dr_month,
                eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrDay(i)))
                }),
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPrev)),
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrNext)),
            )
            .range(p.dr_start, p.dr_end)
            .presets([
                DateRangePreset::new(
                    "7-Day Window",
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrPreset(0))),
                ),
                DateRangePreset::new(
                    "Sprint (14d)",
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPreset(1))),
                ),
                DateRangePreset::new(
                    "4-Week Cycle",
                    crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPreset(2))),
                ),
            ])
            .on_clear(crate::Msg::Demo(crate::DemoMsg::Pro(
                crate::ProMsg::DrClear,
            )))
            .build(arena, t);

            div().col().items_center().child(picker).build(arena)
        }
        ComponentId::KanbanBoard => {
            let make_cards = |col_idx: usize| -> Vec<KanbanCard<'_>> {
                p.kb_cards
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.col == col_idx)
                    .map(|(idx, item)| {
                        let left = (col_idx > 0).then_some(
                            eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Pro(
                                crate::ProMsg::KbLeft(idx),
                            )))
                            .id(),
                        );
                        let right = (col_idx < 2).then_some(
                            eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Pro(
                                crate::ProMsg::KbRight(idx),
                            )))
                            .id(),
                        );
                        KanbanCard::new(item.title, item.tag, item.assignee)
                            .priority(item.priority)
                            .progress(item.progress)
                            .move_actions(left, right)
                    })
                    .collect()
            };

            let board = KanbanBoard::new([
                KanbanColumn::new("Backlog", make_cards(0))
                    .on_add(crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::KbAdd))),
                KanbanColumn::new("In Progress", make_cards(1)).wip_limit(2),
                KanbanColumn::new("Done", make_cards(2)),
            ])
            .compact(p.kb_compact)
            .build(arena, t);

            let top = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text(
                        arena,
                        "Click ← / → to move cards across columns (In Progress WIP cap = 2)",
                        c.text_muted,
                        11.5,
                    ),
                    Button::new(if p.kb_compact {
                        "Density: Compact"
                    } else {
                        "Density: Comfortable"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Pro(
                        crate::ProMsg::KbCompact,
                    )))
                    .build(arena, t),
                ])
                .build(arena);

            div()
                .col()
                .w_full()
                .max_w(720.0)
                .gap(10.0)
                .children([top, board])
                .build(arena)
        }
        _ => return None,
    };
    Some(node)
}
