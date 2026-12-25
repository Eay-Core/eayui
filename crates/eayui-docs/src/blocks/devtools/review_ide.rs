//! `review-01`: PR Code Review & AST Inspector showcase block composing
//! `CodeDiff`, `JsonTree`, file switcher, and PR approval controls.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask_each, asked, pick, put, set};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, CodeDiff,
    CodeDiffMode, IconKind, JsonNode, JsonTree, format_unified_patch, ui,
};
use eayui_core::{NodeId, UiArena, text_no_wrap};

/// File entry in the `review-01` pull request diff list.
struct PrFile {
    pub path: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

/// Three realistic pull-request files inspected in `review-01`.
const PR_FILES: [PrFile; 3] = [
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
fn review_manifest_node(file_idx: usize, approval_state: usize) -> JsonNode {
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
        // Which folds of the checks are open, one bit for each.
        let folds = pick(arena, INDEX, 3, 65_536, 0xFFFF);
        if let Some(fold) = asked(arena, INDEX, 4, 16) {
            put(arena, INDEX, 3, folds ^ (1 << fold));
        }
        let folds = pick(arena, INDEX, 3, 65_536, 0xFFFF);
        let approval = pick(arena, INDEX, 1, 3, 0);
        let split = pick(arena, INDEX, 2, 2, 1);
        let preview_w = self.block_preview_width(arena, INDEX, max_w);

        let preview = arena.with_viewport_width(preview_w, |arena| {
            let compact = arena.viewport_width < 820.0;
            let file_idx = pick(arena, INDEX, 0, PR_FILES.len(), 0);
            let file = &PR_FILES[file_idx];

            // Top PR status & approval bar
            let (status_lbl, status_tone) = match approval {
                1 => ("Approved", BadgeTone::Success),
                2 => ("Changes Requested", BadgeTone::Warning),
                _ => ("Review Pending", BadgeTone::Accent),
            };

            // Main diff + JSON AST inspector split
            let copy_patch = set(INDEX, 5, file_idx + 1);
            let patch = format_unified_patch(file.path, file.before, file.after);
            arena.copy_on_action(copy_patch.id(), patch);
            let patch_copied = pick(arena, INDEX, 5, 4, 0) == file_idx + 1;
            let diff = ui!(arena, t =>
                AnimatedSwitcher(
                    0xB21_0100,
                    (file_idx * 4 + split) as u64,
                    CodeDiff(
                        file.before,
                        file.after,
                        file_path: file.path,
                        mode: if compact {
                            CodeDiffMode::Unified
                        } else {
                            [CodeDiffMode::Unified, CodeDiffMode::Split][split]
                        },
                        on_mode_actions: (set(INDEX, 2, 0), set(INDEX, 2, 1)),
                        on_copy_patch: (copy_patch, patch_copied),
                    ),
                    preset: AnimatePreset::SlideUp,
                    distance: 8.0,
                    motion: t.motion,
                )
            );

            let manifest = review_manifest_node(file_idx, approval);
            let shown = file_idx * 3 + approval + 1;
            let copy_json = set(INDEX, 6, shown);
            arena.copy_on_action(copy_json.id(), manifest.to_pretty_json());
            let json_copied = pick(arena, INDEX, 6, 10, 0) == shown;
            let tree = ui!(arena, t =>
                AnimatedSwitcher(
                    0xB21_0101,
                    (file_idx * 4 + approval) as u64,
                    JsonTree(
                        &manifest,
                        title: "ast_checks.json",
                        expanded_mask: folds as u64,
                        on_toggle: ask_each(INDEX, 4),
                        on_expand_collapse: (set(INDEX, 3, 0xFFFF), set(INDEX, 3, 1)),
                        on_copy_json: (copy_json, json_copied),
                    ),
                    preset: AnimatePreset::Fade,
                    motion: t.motion,
                )
            );

            ui!(arena, t =>
                Column(
                    w_full,
                    gap: 12.0,
                    p: 14.0,
                    bg: c.canvas,
                    children: [
                        Row(
                            wrap,
                            w_full,
                            items_center,
                            justify_between,
                            gap: 10.0,
                            p: 12.0,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            children: [
                                Row(
                                    wrap,
                                    items_center,
                                    gap: 8.0,
                                    children: [
                                        Badge("PR #418", tone: BadgeTone::Neutral),
                                        Text(
                                            "Seamless Liquid Glass & CodeDiff",
                                            color: c.text,
                                            size: 13.5,
                                            weight: SemiBold,
                                        ),
                                        Badge(status_lbl, tone: status_tone),
                                    ],
                                ),
                                Row(
                                    items_center,
                                    gap: 6.0,
                                    shrink_0,
                                    children: [
                                        Button(
                                            "Request Changes",
                                            variant: if approval == 2 {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Outline
                                            },
                                            size: ButtonSize::Sm,
                                            on_click: set(INDEX, 1, if approval == 2 { 0 } else { 2 }),
                                        ),
                                        Button(
                                            if approval == 1 { "Approved" } else { "Approve PR" },
                                            leading_icon: IconKind::Check,
                                            variant: ButtonVariant::Primary,
                                            size: ButtonSize::Sm,
                                            on_click: set(INDEX, 1, if approval == 1 { 0 } else { 1 }),
                                        ),
                                    ],
                                ),
                            ],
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
                                        // Switchable PR file strip
                                        for (i, f) in PR_FILES.iter().enumerate() {
                                            let active = i == file_idx;
                                            let act_t = arena.animate_spring(
                                                0xB21_0000 + i as u64,
                                                if active { 1.0 } else { 0.0 },
                                            );
                                            let short = f.path.rsplit('/').next().unwrap_or(f.path);
                                            let lbl = if active {
                                                ui!(arena, t =>
                                                    Text(
                                                        short,
                                                        color: c.text,
                                                        size: 11.5,
                                                        weight: Medium,
                                                    )
                                                )
                                            } else {
                                                ui!(arena, t =>
                                                    Text(
                                                        short,
                                                        color: c.text_muted.lerp(c.text, act_t),
                                                        size: 11.5,
                                                    )
                                                )
                                            };
                                            Row(
                                                items_center,
                                                gap: 5.0,
                                                px: 9.0,
                                                py: 5.0,
                                                rounded: t.radius.sm,
                                                bg: c.surface.lerp(c.elevated, act_t),
                                                border: (
                                                    1.0,
                                                    c.border.lerp(c.accent.with_alpha(0.6), act_t),
                                                ),
                                                hover_bg: c.hover,
                                                on_click: set(INDEX, 0, i),
                                                child: text_no_wrap(arena, lbl),
                                            )
                                        }
                                    ],
                                ),
                                Text(
                                    "3 files changed · +14 -5",
                                    color: c.text_muted,
                                    size: 11.0,
                                    family: Mono,
                                ),
                            ],
                        ),
                        if compact {
                            Column(w_full, gap: 12.0, children: [diff, tree])
                        } else {
                            Row(
                                w_full,
                                items_start,
                                gap: 12.0,
                                children: [
                                    Column(grow: 1.45, basis: 0.0, min_w: 0.0, child: diff),
                                    Column(grow: 1.0, basis: 0.0, min_w: 0.0, child: tree),
                                ],
                            )
                        }
                    ],
                )
            )
        });

        self.block_frame(
            arena,
            BlockMeta {
                index: INDEX,
                slug: "review-01",
                title: "PR Code Review & AST Inspector",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
