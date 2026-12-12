//! "Examples & Variants" sections for the 5 Pro components (`SegmentedControl`,
//! `DockPanel`, `MarkdownEditor`, `DateRangePicker`, `KanbanBoard`).

use crate::DocsApp;
use crate::previews::{
    ACT_PRO_DOCK_BOTTOM, ACT_PRO_DOCK_LEFT, ACT_PRO_DOCK_RIGHT, ACT_PRO_DR_CLEAR,
    ACT_PRO_DR_DAY_BASE, ACT_PRO_DR_NEXT, ACT_PRO_DR_PRESET_BASE, ACT_PRO_DR_PREV, ACT_PRO_KB_ADD,
    ACT_PRO_MD_FOCUS, ACT_PRO_MD_INSERT_BASE, ACT_PRO_MD_MODE_BASE, ACT_PRO_SEG_BASE,
};
use eayui_components::{
    DateRangePicker, DateRangePreset, DockPane, DockPanel, IconKind, KanbanBoard, KanbanCard,
    KanbanColumn, KanbanPriority, MarkdownEditor, MarkdownEditorMode, SegmentOption,
    SegmentedControl, SegmentedSize,
};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    pub(super) fn examples_segmented_control(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let active = self.preview.pro.seg_active;

        let sizes = div()
            .col()
            .items_center()
            .gap(10.0)
            .children([
                SegmentedControl::new(
                    [
                        SegmentOption::new("Day", ACT_PRO_SEG_BASE),
                        SegmentOption::new("Week", ACT_PRO_SEG_BASE + 1),
                        SegmentOption::new("Month", ACT_PRO_SEG_BASE + 2),
                    ],
                    active % 3,
                )
                .size(SegmentedSize::Sm)
                .build(arena, t),
                SegmentedControl::new(
                    [
                        SegmentOption::new("Code", ACT_PRO_SEG_BASE).icon(IconKind::Command),
                        SegmentOption::new("Preview", ACT_PRO_SEG_BASE + 1).icon(IconKind::Eye),
                        SegmentOption::new("Diff", ACT_PRO_SEG_BASE + 2).badge("+4"),
                    ],
                    active % 3,
                )
                .size(SegmentedSize::Lg)
                .build(arena, t),
            ])
            .build(arena);

        let full = div()
            .col()
            .w_full()
            .max_w(460.0)
            .child(
                SegmentedControl::new(
                    [
                        SegmentOption::new("Monthly", ACT_PRO_SEG_BASE),
                        SegmentOption::new("Annual", ACT_PRO_SEG_BASE + 1).badge("-20%"),
                    ],
                    active % 2,
                )
                .full_width(true)
                .build(arena, t),
            )
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Sizes, Icons & Badges",
                "Compare Sm and Lg density with optional leading icons and status pills.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Full-Width Billing Toggle",
                "Stretches options evenly across forms, pricing cards, and mobile toolbars.",
                full,
            ),
        ]
    }

    pub(super) fn examples_dock_panel(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let left = text(arena, "• src/lib.rs\n• src/shader.wgsl", c.text_muted, 11.5);
        let center = text_mono(
            arena,
            "pub struct EayApp { /* GPU layout */ }",
            c.text,
            12.0,
        );
        let bottom = text_mono(arena, "0 errors · 120 FPS WebGPU", c.accent, 11.0);
        let compact = div()
            .col()
            .w_full()
            .max_w(580.0)
            .child(
                DockPanel::new("Compact Inspector Layout", "lib.rs", center)
                    .left_pane(DockPane::new("Files", true, 130.0, left, ACT_PRO_DOCK_LEFT))
                    .bottom_pane(DockPane::new(
                        "Output",
                        true,
                        56.0,
                        bottom,
                        ACT_PRO_DOCK_BOTTOM,
                    ))
                    .height(230.0)
                    .build(arena, t),
            )
            .build(arena);

        let right_only_center = text(
            arena,
            "Canvas Viewport (Left & Bottom hidden)",
            c.text,
            12.0,
        );
        let right_props = text(
            arena,
            "Width: 100%\nRadius: 10px\nShadow: Md",
            c.text_muted,
            11.5,
        );
        let right_only = div()
            .col()
            .w_full()
            .max_w(580.0)
            .child(
                DockPanel::new("Design Tool Frame", "Artboard 1", right_only_center)
                    .right_pane(DockPane::new(
                        "Properties",
                        true,
                        160.0,
                        right_props,
                        ACT_PRO_DOCK_RIGHT,
                    ))
                    .height(200.0)
                    .build(arena, t),
            )
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Explorer + Bottom Console",
                "IDE-style layout with collapsible left sidebar and bottom build console.",
                compact,
            ),
            self.example_frame(
                arena,
                "Canvas + Right Inspector",
                "Focused creative workspace pairing a main canvas with a right properties rail.",
                right_only,
            ),
        ]
    }

    pub(super) fn examples_markdown_editor(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let note = "## Release Checklist\n\n- Verify **WebGPU** & WebGL2 shaders\n- Audit WCAG 2.1 contrast tokens\n\n> Ready for `v0.48.0` deploy.";
        let preview_only = div()
            .col()
            .w_full()
            .max_w(580.0)
            .child(
                MarkdownEditor::new(
                    note,
                    MarkdownEditorMode::Preview,
                    ACT_PRO_MD_FOCUS,
                    ACT_PRO_MD_MODE_BASE,
                    ACT_PRO_MD_INSERT_BASE,
                )
                .min_height(150.0)
                .build(arena, t),
            )
            .build(arena);

        vec![self.example_frame(
            arena,
            "Rendered Typeset Preview Mode",
            "Switch directly to clean GPU-typeset output while keeping the formatting bar accessible.",
            preview_only,
        )]
    }

    pub(super) fn examples_date_range_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let minimal = DateRangePicker::new(
            2026,
            12,
            ACT_PRO_DR_DAY_BASE,
            ACT_PRO_DR_PREV,
            ACT_PRO_DR_NEXT,
        )
        .range(Some(3), Some(11))
        .on_clear(ACT_PRO_DR_CLEAR)
        .build(arena, t);

        let with_presets = DateRangePicker::new(
            2026,
            12,
            ACT_PRO_DR_DAY_BASE,
            ACT_PRO_DR_PREV,
            ACT_PRO_DR_NEXT,
        )
        .range(Some(1), Some(14))
        .presets([
            DateRangePreset::new("7d", ACT_PRO_DR_PRESET_BASE),
            DateRangePreset::new("14d", ACT_PRO_DR_PRESET_BASE + 1),
        ])
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Minimal Single-Month Range",
                "Compact range selector without sidebar presets for tight modal forms.",
                minimal,
            ),
            self.example_frame(
                arena,
                "Range Picker with Quick Presets",
                "Pairs sidebar quick-range actions with interactive start/end calendar selection.",
                with_presets,
            ),
        ]
    }

    pub(super) fn examples_kanban_board(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let compact_board = div()
            .col()
            .w_full()
            .max_w(680.0)
            .child(
                KanbanBoard::new([
                    KanbanColumn::new(
                        "Queued",
                        [KanbanCard::new("Audit focus traps", "A11y", "Ada L.")
                            .priority(KanbanPriority::Medium)
                            .progress(0.2)],
                    )
                    .on_add(ACT_PRO_KB_ADD),
                    KanbanColumn::new(
                        "Active (WIP Exceeded)",
                        [
                            KanbanCard::new("Optimize atlas packing", "GPU", "Grace H.")
                                .priority(KanbanPriority::Urgent)
                                .progress(0.75),
                            KanbanCard::new("WASM gzip headers", "Web", "Alan T.")
                                .priority(KanbanPriority::High)
                                .progress(0.55),
                        ],
                    )
                    .wip_limit(1),
                ])
                .compact(true)
                .build(arena, t),
            )
            .build(arena);

        vec![self.example_frame(
            arena,
            "Compact Mode & WIP Limit Alert",
            "When a column exceeds its wip_limit, the column border and count badge automatically highlight in danger tone.",
            compact_board,
        )]
    }
}
