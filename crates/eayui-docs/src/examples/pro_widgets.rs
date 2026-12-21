//! "Examples & Variants" sections for the 5 Pro components (`SegmentedControl`,
//! `DockPanel`, `MarkdownEditor`, `DateRangePicker`, `KanbanBoard`).

use crate::DocsApp;
use eayui_components::{
    DateRangePicker, DateRangePreset, DockPane, DockPanel, IconKind, KanbanBoard, KanbanCard,
    KanbanColumn, KanbanPriority, MarkdownEditor, MarkdownEditorMode, MarkdownEditorVariant,
    SegmentOption, SegmentedControl, SegmentedSize, TypesetConfig,
};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    pub(super) fn examples_segmented_control(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let sizes = div()
            .col()
            .items_center()
            .gap(10.0)
            .children([
                SegmentedControl::new(
                    [
                        SegmentOption::new("Day", crate::previews::ACT_PREVIEW_SECONDARY),
                        SegmentOption::new("Week", crate::previews::ACT_PREVIEW_SECONDARY),
                        SegmentOption::new("Month", crate::previews::ACT_PREVIEW_SECONDARY),
                    ],
                    0,
                )
                .size(SegmentedSize::Sm)
                .build(arena, t),
                SegmentedControl::new(
                    [
                        SegmentOption::new("Code", crate::previews::ACT_PREVIEW_SECONDARY)
                            .icon(IconKind::Command),
                        SegmentOption::new("Preview", crate::previews::ACT_PREVIEW_SECONDARY)
                            .icon(IconKind::Eye),
                        SegmentOption::new("Diff", crate::previews::ACT_PREVIEW_SECONDARY)
                            .badge("+4"),
                    ],
                    1,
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
                        SegmentOption::new("Monthly", crate::previews::ACT_PREVIEW_SECONDARY),
                        SegmentOption::new("Annual", crate::previews::ACT_PREVIEW_SECONDARY)
                            .badge("-20%"),
                    ],
                    0,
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
                    .left_pane(DockPane::new(
                        "Files",
                        true,
                        130.0,
                        left,
                        eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
                    ))
                    .bottom_pane(DockPane::new(
                        "Output",
                        true,
                        56.0,
                        bottom,
                        eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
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
                        eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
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
        let p = &self.preview.pro;

        // 1. Preview Only (Read-Only Document)
        let preview_doc = "\
## Architecture Overview

Pure Rust GPU rendering powered by **wgpu**, *taffy Flexbox*, and `cosmic-text`. See [API Reference](https://eayui.dev).

- [x] Zero HTML/DOM or WebView overhead
- [x] Inline **bold**, *italic*, `code` & ~~legacy~~ formatting
- [ ] Optional custom plugin hooks

> Every surface pulls tokens directly from `EayTheme`.";
        let preview_only = div()
            .col()
            .w_full()
            .max_w(700.0)
            .child(
                MarkdownEditor::preview_only(preview_doc)
                    .title("ARCHITECTURE.md")
                    .on_copy(
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::MdCopy)),
                        p.md_copied,
                    )
                    .build(arena, t),
            )
            .build(arena);

        // 2. Editor Only (Dedicated Write Mode)
        let editor_only_doc = "\
## Sprint Notes

Write clean **Markdown** with `eayui-components` formatting shortcuts.

- Focus click to type live
- Use toolbar buttons for `H2`, **Bold**, *Italic*, `Code`, `Task`, and `Table`";
        let editor_only = div()
            .col()
            .w_full()
            .max_w(700.0)
            .child(
                MarkdownEditor::editor_only(
                    editor_only_doc,
                    eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdInsert(i)))
                    }),
                )
                .title("NOTES.md")
                .min_height(155.0)
                .build(arena, t),
            )
            .build(arena);

        // 3. Editor + Preview (Locked Split Workbench)
        let split_doc = format!(
            "\
# Release v{version}

Ships **{components} GPU widgets** & `{icons}` SDF icons.

- [x] Standalone `eayui-icons` crate
- [x] Rich inline `Typeset` preview

> Instant side-by-side authoring.",
            version = crate::stats::VERSION,
            components = crate::stats::COMPONENT_COUNT,
            icons = crate::stats::thousands(crate::stats::ICON_COUNT),
        );
        let split_workbench = div()
            .col()
            .w_full()
            .max_w(740.0)
            .child(
                MarkdownEditor::new(
                    &split_doc,
                    MarkdownEditorMode::Split,
                    eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdMode(i)))
                    }),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdInsert(i)))
                    }),
                )
                .title("RELEASE.md")
                .show_mode_switcher(false)
                .min_height(185.0)
                .build(arena, t),
            )
            .build(arena);

        // 4. Minimal Distraction-Free Writer (No Line Numbers, No Footer)
        let minimal_doc = "Quick note: **Remember** to verify `wasm32-unknown-unknown` bundle size and *WCAG contrast* before tagging.";
        let minimal_writer = div()
            .col()
            .w_full()
            .max_w(700.0)
            .child(
                MarkdownEditor::editor_only(
                    minimal_doc,
                    eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdInsert(i)))
                    }),
                )
                .variant(MarkdownEditorVariant::Minimal)
                .show_line_numbers(false)
                .show_footer(false)
                .min_height(105.0)
                .build(arena, t),
            )
            .build(arena);

        // 5. Compact Comment Box (Interactive Write / Split / Preview Toggle)
        let comment_doc = "Looks great! Verified `MarkdownEditor` inline **bold** + `code` pills and checked the footer layout — zero clipping now.";
        let comment_box = div()
            .col()
            .w_full()
            .max_w(700.0)
            .child(
                MarkdownEditor::new(
                    comment_doc,
                    p.md_comment_mode,
                    eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(
                            crate::demo_msg::ProMsg::MdCommentMode(i),
                        ))
                    }),
                    eayui_core::indexed(|i| {
                        crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::MdInsert(i)))
                    }),
                )
                .variant(MarkdownEditorVariant::Minimal)
                .show_line_numbers(false)
                .min_height(115.0)
                .build(arena, t),
            )
            .build(arena);

        // 6. Rich Editorial Document Preview (Code Fence + GFM Table + Docs Rhythm)
        let rich_doc = "\
# Rendering Pipeline

```rust
let card = MarkdownEditor::preview_only(doc)
    .variant(MarkdownEditorVariant::Document)
    .build(arena, theme);
```

| Stage | Backend | Target |
| --- | --- | --- |
| Layout | `taffy` Flexbox | 120 FPS |
| Glyphs | `cosmic-text` SDF | Crisp HiDPI |
| Shaders | `wgpu` WGSL | Native + WASM |";
        let rich_document = div()
            .col()
            .w_full()
            .max_w(700.0)
            .child(
                MarkdownEditor::preview_only(rich_doc)
                    .variant(MarkdownEditorVariant::Document)
                    .typeset_config(TypesetConfig::docs())
                    .show_footer(true)
                    .build(arena, t),
            )
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Preview Only (Read-Only Document)",
                "Standalone MarkdownEditor::preview_only(...) for docs, changelogs, and README cards with zero editor chrome.",
                preview_only,
            ),
            self.example_frame(
                arena,
                "Editor Only (Focused Markdown Composer)",
                "Dedicated MarkdownEditor::editor_only(...) with formatting toolbar, syntax highlighting, line numbers, and word count.",
                editor_only,
            ),
            self.example_frame(
                arena,
                "Editor + Preview (Locked Split Workbench)",
                "Side-by-side authoring with show_mode_switcher(false) so both Markdown source and live Typeset output stay visible.",
                split_workbench,
            ),
            self.example_frame(
                arena,
                "Minimal Distraction-Free Writer",
                "Compact MarkdownEditorVariant::Minimal hiding line numbers and footer for lightweight notes and forms.",
                minimal_writer,
            ),
            self.example_frame(
                arena,
                "Compact Comment Box (Write / Preview Toggle)",
                "Interactive PR & issue comment composer switching cleanly between Write, Split, and Preview modes.",
                comment_box,
            ),
            self.example_frame(
                arena,
                "Editorial Document Surface (Code + Table)",
                "MarkdownEditorVariant::Document paired with TypesetConfig::docs() for fenced code blocks, GFM tables, and reading stats.",
                rich_document,
            ),
        ]
    }

    pub(super) fn examples_date_range_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let minimal = DateRangePicker::new(
            2026,
            12,
            eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrDay(i)))
            }),
            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPrev)),
            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrNext)),
        )
        .range(Some(3), Some(11))
        .on_clear(crate::Msg::Demo(crate::DemoMsg::Pro(
            crate::ProMsg::DrClear,
        )))
        .build(arena, t);

        let with_presets = DateRangePicker::new(
            2026,
            12,
            eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrDay(i)))
            }),
            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPrev)),
            crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrNext)),
        )
        .range(Some(1), Some(14))
        .presets([
            DateRangePreset::new(
                "7d",
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::demo_msg::ProMsg::DrPreset(0))),
            ),
            DateRangePreset::new(
                "14d",
                crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::DrPreset(1))),
            ),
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
                    .on_add(crate::Msg::Demo(crate::DemoMsg::Pro(crate::ProMsg::KbAdd))),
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
