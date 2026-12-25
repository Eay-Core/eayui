//! `dock-01`: responsive IDE dock layout template built on `DockPanel`.

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    CodeEditor, DockPane, DockPanel, IconKind, Terminal, TerminalLine, TerminalTone, TreeNode,
    TreeView, ui,
};
use eayui_core::{AUTO_ACTION, NodeId, UiArena};

const DOCK_SRC: &str = r#"use eayui::prelude::*;

struct Workspace;

impl EayApp for Workspace {
    fn render(&mut self, cx: &mut UiContext) -> NodeId {
        DockPanel::new("eayui workspace", "main.rs", editor)
            .left_pane(DockPane::new("Explorer", true, 220.0, tree, AUTO_ACTION))
            .build(cx.arena, cx.theme)
    }
}"#;

impl DocsApp {
    /// Renders `dock-01`: an IDE-style dock layout (explorer, editor, outline,
    /// terminal) whose panes resize, collapse and turn into drawers on phones.
    pub(crate) fn render_block_dock_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        const INDEX: usize = 18;
        let t = &self.theme;
        let preview_w = self.block_preview_width(arena, INDEX, max_w);

        // Lay the dock out for the simulated Desktop/Tablet/Mobile frame width.
        let preview = arena.with_viewport_width(preview_w, |arena| {
            let leaf = |name, icon| {
                TreeNode::leaf(name, eayui_core::Action::from_id(AUTO_ACTION)).icon(icon)
            };
            let tree = ui!(arena, t =>
                TreeView(
                    [
                        TreeNode::branch(
                            "src",
                            true,
                            eayui_core::Action::from_id(AUTO_ACTION),
                            [
                                leaf("main.rs", IconKind::Code).selected(true),
                                leaf("app.rs", IconKind::Code),
                                leaf("theme.rs", IconKind::Code),
                            ],
                        ),
                        TreeNode::branch(
                            "assets",
                            false,
                            eayui_core::Action::from_id(AUTO_ACTION),
                            [leaf("logo.svg", IconKind::Image)],
                        ),
                        leaf("Cargo.toml", IconKind::File),
                    ],
                )
            );
            let outline = ui!(arena, t =>
                TreeView(
                    [
                        leaf("struct Workspace", IconKind::Layers),
                        TreeNode::branch(
                            "impl EayApp",
                            true,
                            eayui_core::Action::from_id(AUTO_ACTION),
                            [leaf("fn render", IconKind::Code)],
                        ),
                    ],
                )
            );
            let term = ui!(arena, t =>
                Terminal(
                    "cargo run",
                    [
                        TerminalLine::command("cargo run -p workspace"),
                        TerminalLine::toned("   Compiling workspace v0.1.0", TerminalTone::Muted),
                        TerminalLine::toned("    Finished dev in 1.42s", TerminalTone::Success),
                    ],
                    cwd: "~/workspace",
                )
            );

            let problems = ui!(arena, t =>
                Terminal(
                    "problems",
                    [TerminalLine::toned(
                        "warning: unused variable `theme` (src/app.rs:42)",
                        TerminalTone::Warning,
                    )],
                )
            );
            let output = ui!(arena, t =>
                Terminal(
                    "output",
                    [TerminalLine::toned("[rust-analyzer] indexing done", TerminalTone::Muted)],
                )
            );
            let bottom_tabs = [
                ("Terminal", term),
                ("Problems", problems),
                ("Output", output),
            ];

            ui!(arena, t =>
                DockPanel(
                    "eayui workspace",
                    "main.rs",
                    CodeEditor(DOCK_SRC, filename: "main.rs", language: "rust", cursor: (6, 9)),
                    left_pane: DockPane::new(
                        "Explorer",
                        true,
                        210.0,
                        tree,
                        eayui_core::Action::from_id(AUTO_ACTION),
                    ),
                    right_pane: DockPane::new(
                        "Outline",
                        true,
                        200.0,
                        outline,
                        eayui_core::Action::from_id(AUTO_ACTION),
                    ),
                    bottom_pane: DockPane::new(
                        "Terminal",
                        true,
                        130.0,
                        term,
                        eayui_core::Action::from_id(AUTO_ACTION),
                    )
                    .tabs(&bottom_tabs),
                    height: 480.0,
                    status: "main · rust-analyzer ready",
                    id: 0xD0C_0001,
                )
            )
        });

        self.block_frame(
            arena,
            BlockMeta {
                index: INDEX,
                slug: "dock-01",
                title: "Dock Workspace Layout",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
