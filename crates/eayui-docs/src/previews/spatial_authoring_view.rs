use super::PreviewState;
use super::spatial_authoring_state::*;
use crate::catalog::ComponentId;
use eayui_components::{
    CurrencyInput, EmojiPicker, FlowEdge, FlowEdgeAnim, FlowEdgeCurve, FlowEditor, FlowNode,
    FlowNodeTone, FlowNodeVariant, GanttBoard, GanttTask, GanttTaskTone, MentionCandidate,
    MentionInput, PasswordInput, PhoneInput, RichTextEditor, SignaturePad, Spreadsheet,
};
use eayui_core::{EayTheme, NodeId, UiArena, div};

/// Builds live hero previews for all 10 Spatial Tools & Authoring Inputs components.
pub(super) fn build_spatial_authoring_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let sa = &state.spatial_authoring;
    let active_slot = sa.active_slot;
    let node = match id {
        ComponentId::FlowEditor => {
            let nodes: Vec<FlowNode<'_>> = sa
                .flow_nodes
                .iter()
                .map(|n| {
                    let tone = match n.tone_idx {
                        1 => FlowNodeTone::Accent,
                        2 => FlowNodeTone::Success,
                        3 => FlowNodeTone::Warning,
                        4 => FlowNodeTone::Danger,
                        _ => FlowNodeTone::Neutral,
                    };
                    let variant = match n.tone_idx {
                        1 => FlowNodeVariant::Solid,
                        2 => FlowNodeVariant::Stripe,
                        _ => FlowNodeVariant::Card,
                    };
                    FlowNode::new(n.id.as_str(), n.title.as_str(), n.kind.as_str(), n.x, n.y)
                        .variant(variant)
                        .subtitle(n.subtitle.as_str())
                        .tone(tone)
                        .ports(n.inputs, n.outputs)
                })
                .collect();
            let mut edges = vec![
                FlowEdge::new(0, 1)
                    .label("json")
                    .active(true)
                    .curve(FlowEdgeCurve::Soft),
                FlowEdge::new(0, 2)
                    .label("embed")
                    .curve(FlowEdgeCurve::Smooth),
                FlowEdge::new(1, 3)
                    .label("prompt")
                    .active(true)
                    .curve(FlowEdgeCurve::Orthogonal),
                FlowEdge::new(2, 3).label("ctx").curve(FlowEdgeCurve::Soft),
            ];
            for extra in 4..nodes.len() {
                edges.push(
                    FlowEdge::new(extra - 1, extra)
                        .label("pipe")
                        .curve(FlowEdgeCurve::Smooth),
                );
            }
            FlowEditor::new(&nodes, &edges)
                .selected(sa.flow_selected)
                .zoom(sa.flow_zoom)
                .size(700.0, 360.0)
                .edge_curve(FlowEdgeCurve::Soft)
                .edge_anim(FlowEdgeAnim::Flow)
                .on_node_drag_base(eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::FlowNodeDrag(i)))
                }))
                .snap_to_grid(true)
                .on_zoom(
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::FlowZoomOut)),
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::FlowZoomIn)),
                )
                .on_add_node(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::FlowAdd)))
                .on_reset(crate::Msg::Demo(crate::DemoMsg::Sa(
                    crate::SaMsg::FlowReset,
                )))
                .build(arena, theme)
        }
        ComponentId::GanttBoard => {
            let p = sa.gantt_progress;
            let g = sa.gantt_sched;
            let tasks = [
                GanttTask::new(
                    "CORE-1",
                    "Dynamic Cursors & 2D Scroll",
                    "Core",
                    g[0].0,
                    g[0].1,
                )
                .progress(p[0])
                .tone(GanttTaskTone::Success),
                GanttTask::new("CORE-2", "Clipboard Cmd/Ctrl Sync", "Core", g[1].0, g[1].1)
                    .progress(p[1])
                    .tone(GanttTaskTone::Accent)
                    .depends_on("CORE-1"),
                GanttTask::new("UI-10", "Spatial Tools Suite", "Design", g[2].0, g[2].1)
                    .progress(p[2])
                    .tone(GanttTaskTone::Warning)
                    .depends_on("CORE-1"),
                GanttTask::new("UI-11", "Authoring Inputs Pack", "Design", g[3].0, g[3].1)
                    .progress(p[3])
                    .tone(GanttTaskTone::Accent),
                GanttTask::new("QA-01", "WASM Parity & Perf Gate", "QA", g[4].0, g[4].1)
                    .progress(p[4])
                    .tone(GanttTaskTone::Danger)
                    .depends_on("UI-11"),
                GanttTask::new("v0.76", "Release Milestone", "Ship", g[5].0, g[5].1)
                    .milestone(true)
                    .tone(GanttTaskTone::Success),
            ];
            GanttBoard::new("eayui v0.76 Roadmap", &tasks)
                .total_days(22)
                .today_day(6.5)
                .selected(sa.gantt_selected)
                .zoom(sa.gantt_zoom)
                .on_select_base(eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::GanttSelect(i)))
                }))
                .on_zoom_base(eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::GanttZoom(i)))
                }))
                .on_advance_progress(crate::Msg::Demo(crate::DemoMsg::Sa(
                    crate::SaMsg::GanttAdvance,
                )))
                .on_drag_base(eayui_core::indexed(|i| {
                    crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::GanttDrag(i)))
                }))
                .build(arena, theme)
        }
        ComponentId::Spreadsheet => Spreadsheet::new(&sa.sheet_rows)
            .active_cell(sa.sheet_row, sa.sheet_col)
            .editing(active_slot == Some(SLOT_SPREADSHEET))
            .on_cell_click_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SheetCell(i)))
            }))
            .on_formula_click(crate::Msg::Demo(crate::DemoMsg::Sa(
                crate::SaMsg::SheetFxFocus,
            )))
            .on_preset_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SheetPreset(i)))
            }))
            .build(arena, theme),
        ComponentId::SignaturePad => SignaturePad::new(&sa.sig_strokes)
            .size(560.0, 210.0)
            .active_color(sa.sig_color)
            .active_width(sa.sig_width)
            .on_draw_drag(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigDrag)))
            .on_color_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigColor(i)))
            }))
            .on_width_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigWidth(i)))
            }))
            .on_actions(
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigUndo)),
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigClear)),
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::SigSample)),
            )
            .build(arena, theme),
        ComponentId::RichTextEditor => RichTextEditor::new(&sa.rich_blocks)
            .active_block(sa.rich_active)
            .focused(active_slot == Some(SLOT_RICH_TEXT))
            .slash_open(sa.rich_slash_open)
            .on_block_click_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::RichBlk(i)))
            }))
            .on_check_toggle_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::RichChk(i)))
            }))
            .on_format_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::RichFmt(i)))
            }))
            .on_bold_toggle(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::RichBold)))
            .on_add_block(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::RichAdd)))
            .on_slash_toggle(crate::Msg::Demo(crate::DemoMsg::Sa(
                crate::SaMsg::RichSlash,
            )))
            .build(arena, theme),
        ComponentId::PasswordInput => div()
            .w(420.0)
            .child(
                PasswordInput::new(&sa.pw_value)
                    .label("Workspace Vault Password")
                    .revealed(sa.pw_revealed)
                    .focused(active_slot == Some(SLOT_PASSWORD))
                    .field_id(crate::fields_bridge::fid(
                        crate::FocusedField::SpatialAuthoring(SLOT_PASSWORD),
                    ))
                    .on_focus(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::PwFocus)))
                    .on_toggle_reveal(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::PwReveal)))
                    .on_generate(crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::PwGen)))
                    .build(arena, theme),
            )
            .build(arena),
        ComponentId::PhoneInput => div()
            .w(420.0)
            .child(
                PhoneInput::new(&sa.phone_digits, sa.phone_country)
                    .label("Verification Phone")
                    .focused(active_slot == Some(SLOT_PHONE))
                    .dropdown_open(sa.phone_dropdown)
                    .field_id(crate::fields_bridge::fid(
                        crate::FocusedField::SpatialAuthoring(SLOT_PHONE),
                    ))
                    .on_focus(crate::Msg::Demo(crate::DemoMsg::Sa(
                        crate::SaMsg::PhoneFocus,
                    )))
                    .on_toggle_dropdown(crate::Msg::Demo(crate::DemoMsg::Sa(
                        crate::SaMsg::PhoneDropdown,
                    )))
                    .on_select_country_base(eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::PhoneCountry(i)))
                    }))
                    .on_clear(crate::Msg::Demo(crate::DemoMsg::Sa(
                        crate::SaMsg::PhoneClear,
                    )))
                    .build(arena, theme),
            )
            .build(arena),
        ComponentId::CurrencyInput => div()
            .w(460.0)
            .child(
                CurrencyInput::new(&sa.curr_amount, sa.curr_idx)
                    .label("Payout Amount")
                    .focused(active_slot == Some(SLOT_CURRENCY))
                    .field_id(crate::fields_bridge::fid(
                        crate::FocusedField::SpatialAuthoring(SLOT_CURRENCY),
                    ))
                    .on_focus(crate::Msg::Demo(crate::DemoMsg::Sa(
                        crate::SaMsg::CurrFocus,
                    )))
                    .on_currency_base(eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::CurrCode(i)))
                    }))
                    .on_quick_base(eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::CurrQuick(i)))
                    }))
                    .build(arena, theme),
            )
            .build(arena),
        ComponentId::MentionInput => {
            let candidates = [
                MentionCandidate::user("nadia", "Nadia Kusuma", "Design Lead"),
                MentionCandidate::user("rafi", "Rafi Pratama", "GPU Engineer"),
                MentionCandidate::user("siti", "Siti Rahma", "Product Ops"),
                MentionCandidate::user("alex", "Alex Chen", "Rust Systems"),
                MentionCandidate::channel("design-systems", "design-systems", "UI tokens & specs"),
                MentionCandidate::channel("gpu-core", "gpu-core", "WGSL & wgpu shaders"),
                MentionCandidate::channel("releases", "releases", "Shipping notes"),
            ];
            div()
                .w(520.0)
                .child(
                    MentionInput::new(&sa.mention_value, &candidates)
                        .focused(active_slot == Some(SLOT_MENTION))
                        .field_id(crate::fields_bridge::fid(
                            crate::FocusedField::SpatialAuthoring(SLOT_MENTION),
                        ))
                        .on_focus(crate::Msg::Demo(crate::DemoMsg::Sa(
                            crate::SaMsg::MentionFocus,
                        )))
                        .on_pick_base(eayui_core::indexed(|i| {
                            crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::MentionPick(i)))
                        }))
                        .on_triggers(
                            crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::MentionAt)),
                            crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::MentionHash)),
                            crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::MentionClear)),
                        )
                        .build(arena, theme),
                )
                .build(arena)
        }
        ComponentId::EmojiPicker => EmojiPicker::new(&sa.emoji_query)
            .category(sa.emoji_cat)
            .tone(sa.emoji_tone)
            .selected(sa.emoji_selected)
            .recent(&sa.emoji_recent)
            .search_focused(active_slot == Some(SLOT_EMOJI_SEARCH))
            .on_search_click(crate::Msg::Demo(crate::DemoMsg::Sa(
                crate::SaMsg::EmojiSearch,
            )))
            .on_category_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::EmojiCat(i)))
            }))
            .on_tone_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::EmojiTone(i)))
            }))
            .on_pick_base(eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Sa(crate::SaMsg::EmojiPick(i)))
            }))
            .build(arena, theme),
        _ => return None,
    };
    Some(node)
}
