//! `review-01`: PR Code Review & AST Inspector showcase block composing
//! `CodeDiff`, `JsonTree`, file switcher, and PR approval controls.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, CodeDiff,
    IconKind, JsonNode, JsonTree,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap, text_semibold};

/// File entry in the `review-01` pull request diff list.
pub(crate) struct PrFile {
    pub path: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

/// Three realistic pull-request files inspected in `review-01`.
pub(crate) const PR_FILES: [PrFile; 3] = [
    PrFile {
        path: "crates/eayui-core/src/glass_shader.wgsl",
        before: "let blur_r = uniform.blur * 1.0;\nlet rim = smoothstep(0.85, 1.0, edge);\nreturn mix(bg_sample, tint, 0.22);",
        after: "let blur_r = uniform.blur * tune.blur_scale;\nlet rim = smoothstep(0.78, 1.0, edge) * tune.rim_scale;\nlet chroma = disperse_rgb(uv, uniform.dispersion * tune.disp_scale);\nreturn mix(chroma, tint, 0.18) + rim;",
    },
    PrFile {
        path: "crates/eayui-docs/src/glass_popover.rs",
        before: "pub fn open_popover(open: bool) {\n    // Static modal dialog\n    render_modal(open);\n}",
        after: "pub fn render_glass_popover(arena: &mut UiArena, tune: Tune) -> NodeId {\n    let code = generate_glass_rust_code(preset, tune);\n    build_floating_studio(arena, tune, &code)\n}",
    },
    PrFile {
        path: "crates/eayui-components/src/workspace_primitives/code_diff.rs",
        before: "pub fn diff(a: &str, b: &str) -> Vec<String> {\n    vec![a.into(), b.into()]\n}",
        after: "pub fn compute_line_diff(before: &str, after: &str) -> Vec<CodeDiffLine> {\n    lcs_lines(before, after)\n}",
    },
];

/// Builds the PR verification & AST check manifest for `file_idx`.
pub(crate) fn review_manifest_node(file_idx: usize, approval_state: u8) -> JsonNode {
    let file = &PR_FILES[file_idx % PR_FILES.len()];
    let status = match approval_state {
        1 => "approved",
        2 => "changes_requested",
        _ => "review_required",
    };
    JsonNode::object([
        (
            "pr",
            JsonNode::str("#418 · Seamless Liquid Glass & Diff Inspector"),
        ),
        ("status", JsonNode::str(status)),
        ("active_file", JsonNode::str(file.path)),
        (
            "checks",
            JsonNode::object([
                ("wasm_build", JsonNode::str("passed")),
                ("loc_guardrail", JsonNode::Bool(true)),
                ("missing_docs", JsonNode::Num(0.0)),
                ("frame_budget_ms", JsonNode::Num(0.42)),
            ]),
        ),
        (
            "ast_symbols",
            JsonNode::array([
                JsonNode::str("CodeDiff"),
                JsonNode::str("JsonTree"),
                JsonNode::str("LiquidGlass"),
            ]),
        ),
    ])
}

impl DocsApp {
    /// Renders `review-01` (Block #22): interactive PR Code Review & AST Inspector.
    pub(crate) fn render_block_review_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        const INDEX: usize = 21;
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, INDEX, max_w);

        let preview = arena.with_viewport_width(preview_w, |arena| {
            let compact = arena.viewport_width < 820.0;
            let file_idx = b.rev_file % PR_FILES.len();
            let file = &PR_FILES[file_idx];

            // Top PR status & approval bar
            let (status_lbl, status_tone) = match b.rev_approval {
                1 => ("Approved", BadgeTone::Success),
                2 => ("Changes Requested", BadgeTone::Warning),
                _ => ("Review Pending", BadgeTone::Accent),
            };
            let pr_left = div()
                .row()
                .wrap()
                .items_center()
                .gap(8.0)
                .children([
                    Badge::new("PR #418")
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                    text_semibold(arena, "Seamless Liquid Glass & CodeDiff", c.text, 13.5),
                    Badge::new(status_lbl).tone(status_tone).build(arena, t),
                ])
                .build(arena);

            let pr_actions = div()
                .row()
                .items_center()
                .gap(6.0)
                .shrink_0()
                .children([
                    Button::new("Request Changes")
                        .variant(if b.rev_approval == 2 {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ButtonSize::Sm)
                        .on_click(crate::Msg::from(
                            crate::block_msg::ExplorerBlockMsg::BlocksRevRequestChanges,
                        ))
                        .build(arena, t),
                    Button::new(if b.rev_approval == 1 {
                        "Approved"
                    } else {
                        "Approve PR"
                    })
                    .leading_icon(IconKind::Check)
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevApprove,
                    ))
                    .build(arena, t),
                ])
                .build(arena);

            let top_bar = div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .justify_between()
                .gap(10.0)
                .p(12.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .children([pr_left, pr_actions])
                .build(arena);

            // Switchable PR file strip
            let file_pills: Vec<NodeId> = PR_FILES
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let active = i == file_idx;
                    let act_t =
                        arena.animate_spring(0xB21_0000 + i as u64, if active { 1.0 } else { 0.0 });
                    let short = f.path.rsplit('/').next().unwrap_or(f.path);
                    let lbl = if active {
                        text_medium(arena, short, c.text, 11.5)
                    } else {
                        text(arena, short, c.text_muted.lerp(c.text, act_t), 11.5)
                    };
                    div()
                        .row()
                        .items_center()
                        .gap(5.0)
                        .px(9.0)
                        .py(5.0)
                        .rounded(t.radius.sm)
                        .bg(c.surface.lerp(c.elevated, act_t))
                        .border(1.0, c.border.lerp(c.accent.with_alpha(0.6), act_t))
                        .hover_bg(c.hover)
                        .on_click(crate::Msg::from(
                            crate::block_msg::ExplorerBlockMsg::BlocksRevFileBase(
                                (i as u64) as usize,
                            ),
                        ))
                        .child(text_no_wrap(arena, lbl))
                        .build(arena)
                })
                .collect();

            let file_bar = div()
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
                        .children(file_pills)
                        .build(arena),
                    text_mono(arena, "3 files changed · +14 -5", c.text_muted, 11.0),
                ])
                .build(arena);

            // Main diff + JSON AST inspector split
            let diff_raw = CodeDiff::new(file.before, file.after)
                .file_path(file.path)
                .mode(if compact {
                    eayui_components::CodeDiffMode::Unified
                } else {
                    b.rev_diff_mode
                })
                .on_mode_actions(
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevDiffUnified,
                    )),
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevDiffSplit,
                    )),
                )
                .on_copy_patch(
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevCopyPatch,
                    )),
                    b.rev_copied_patch,
                )
                .build(arena, t);
            let diff = AnimatedSwitcher::new(
                0xB21_0100,
                (file_idx * 4 + b.rev_diff_mode as usize) as u64,
                diff_raw,
            )
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

            let manifest = review_manifest_node(file_idx, b.rev_approval);
            let tree_raw = JsonTree::new(&manifest)
                .title("ast_checks.json")
                .expanded_mask(b.rev_json_mask)
                .on_toggle_base(eayui_core::indexed(|i| {
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevJsonToggleBase(i),
                    ))
                }))
                .on_expand_collapse(
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevJsonExpand,
                    )),
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevJsonCollapse,
                    )),
                )
                .on_copy_json(
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksRevCopyJson,
                    )),
                    b.rev_copied_json,
                )
                .build(arena, t);
            let tree = AnimatedSwitcher::new(
                0xB21_0101,
                (file_idx * 4 + b.rev_approval as usize) as u64,
                tree_raw,
            )
            .preset(AnimatePreset::Fade)
            .motion(t.motion)
            .build(arena);

            let workspace = if compact {
                div()
                    .col()
                    .w_full()
                    .gap(12.0)
                    .children([diff, tree])
                    .build(arena)
            } else {
                div()
                    .row()
                    .w_full()
                    .items_start()
                    .gap(12.0)
                    .children([
                        div()
                            .col()
                            .grow(1.45)
                            .basis(0.0)
                            .min_w(0.0)
                            .child(diff)
                            .build(arena),
                        div()
                            .col()
                            .grow(1.0)
                            .basis(0.0)
                            .min_w(0.0)
                            .child(tree)
                            .build(arena),
                    ])
                    .build(arena)
            };

            div()
                .col()
                .w_full()
                .gap(12.0)
                .p(14.0)
                .bg(c.canvas)
                .children([top_bar, file_bar, workspace])
                .build(arena)
        });

        self.block_frame(
            arena,
            BlockMeta {
                index: INDEX,
                slug: "review-01",
                title: "PR Code Review & AST Inspector",
                description: "Developer review workbench pairing the new Unified/Split CodeDiff viewer with a collapsible JsonTree CI & AST manifest and PR sign-off controls.",
                code: "",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
