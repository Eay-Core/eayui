//! `DevTools` category blocks: `review-01`, `ide-01`, and `workflow-01`.

pub(crate) mod ide_workflow;
pub(crate) mod review_ide;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `DevTools` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[
    BlockEntry {
        index: 21,
        slug: "review-01",
        short_name: "PR Code Review",
        title: "PR Code Review & AST Inspector",
        category: BlockCategory::DevTools,
        subgroup: "Code review",
        summary: "Developer review workbench pairing Unified/Split CodeDiff with a collapsible JsonTree CI & AST manifest and PR sign-off controls.",
        overview: "Built for code review tools, CI dashboards, and diff-first developer workspaces. A compact PR header tracks branch status and approval state while a 3-file switcher swaps live Rust patches inside CodeDiff (supporting both Unified and side-by-side Split views with one-click patch export). Alongside it, JsonTree inspects structured CI checks, shader uniforms, and AST metrics with bitmask node folding and formatted JSON copy. Below 840px the split columns stack seamlessly.",
        widgets: &["code-diff", "json-tree", "badge", "button"],
        faqs: &[
            (
                "How do I feed real git diffs into CodeDiff?",
                "Pass the before and after strings directly to CodeDiff::new(path, before, after). The built-in LCS differ computes line-by-line additions, removals, and dual gutter numbers automatically, or use format_unified_patch for clipboard export.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 13,
        slug: "ide-01",
        short_name: "Developer IDE",
        title: "Developer IDE & API Inspector",
        category: BlockCategory::DevTools,
        subgroup: "Editors",
        summary: "Multi-file GPU CodeEditor paired with a live build Terminal and collapsible JSON response inspector.",
        overview: "Combines a syntax-highlighted CodeEditor with tabbed Rust files, an interactive command Terminal for build logs, and an API JSON response pane. Designed for embedded developer consoles, shader playgrounds, and in-app scripting environments that need zero WebView overhead.",
        widgets: &["code-editor", "terminal", "json-viewer", "tabs"],
        faqs: &[
            (
                "Can users edit files directly inside CodeEditor?",
                "Yes. Bind .field_id(...) on CodeEditor to enable full native caret movement, text selection, clipboard paste, and undo/redo synced with EayApp::on_field_change.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
    BlockEntry {
        index: 14,
        slug: "workflow-01",
        short_name: "Agent Pipeline",
        title: "AI Agent Pipeline & Trace Studio",
        category: BlockCategory::Ai,
        subgroup: "Agents and pipelines",
        summary: "Animated FlowEditor node graph synced with ChainOfThought reasoning trace and live payload inspection.",
        overview: "Visualizes multi-step AI agent pipelines with selectable FlowEditor nodes, zoom controls, a collapsible ChainOfThought reasoning trace, and live structured payload inspection. Ideal for LLM orchestration consoles, DAG builders, and observability tools.",
        widgets: &["flow-editor", "chain-of-thought", "json-viewer", "badge"],
        faqs: &[
            (
                "How are graph nodes linked to the trace inspector?",
                "Each node emits a deterministic ActionId on click; store the active node index in your app state and pass it to both FlowEditor and the side inspector pane.",
            ),
            STD_FAQ_THEME,
            STD_FAQ_RESPONSIVE,
        ],
    },
];

impl DocsApp {
    /// Dispatches rendering for `DevTools` category blocks.
    pub(crate) fn render_devtools_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            13 => Some(self.render_block_ide_01(arena, max_w, order)),
            14 => Some(self.render_block_workflow_01(arena, max_w, order)),
            21 => Some(self.render_block_review_01(arena, max_w, order)),
            _ => None,
        }
    }
}
