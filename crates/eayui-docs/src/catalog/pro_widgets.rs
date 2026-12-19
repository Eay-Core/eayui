//! Catalog specs for the 5 Pro productivity & workspace components (`101..=105`).

use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::SegmentedControl,
        slug: "segmented-control",
        name: "SegmentedControl",
        category: Category::FormControls,
        summary: "iOS / Linear-style sliding segmented switch with optional GPU icons, badges, Sm/Md/Lg sizing, and full-width mode.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{SegmentedControl, SegmentOption, SegmentedSize};",
        code_example: r#"SegmentedControl::new([
    SegmentOption::new("Overview", ACT_SEG_0).icon(IconKind::LayoutGrid),
    SegmentOption::new("Analytics", ACT_SEG_1).badge("Live"),
    SegmentOption::new("Settings", ACT_SEG_2).icon(IconKind::Settings),
], active_idx)
    .size(SegmentedSize::Md)
    .build(arena, theme)"#,
        props: &[
            (
                "new(options, active)",
                "IntoIterator<SegmentOption>, usize",
                "Ordered segment options and selected index",
            ),
            (
                "size(size)",
                "SegmentedSize",
                "Sm, Md, or Lg height & padding density",
            ),
            (
                "full_width(bool)",
                "bool",
                "Stretches segments evenly across available width",
            ),
            (
                "disabled(bool)",
                "bool",
                "Disables pointer interaction across all segments",
            ),
            (
                "glass(bool)",
                "bool",
                "Frosted glass strip with a clear glass thumb that swells while pressed",
            ),
            (
                "SegmentOption::icon",
                "IconKind",
                "Attaches a leading vector GPU icon",
            ),
            (
                "SegmentOption::badge",
                "&str",
                "Attaches a compact trailing count or status pill",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DockPanel,
        slug: "dock-panel",
        name: "DockPanel",
        category: Category::LayoutViews,
        summary: "Multi-pane dockable IDE & workspace container with collapsible Left explorer, Right inspector, and Bottom console panes.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DockPanel, DockPane};",
        code_example: r#"DockPanel::new("eayui Studio", "main.rs", editor_node)
    .left_pane(DockPane::new("Explorer", left_open, 176.0, tree_node, ACT_LEFT))
    .right_pane(DockPane::new("Inspector", right_open, 184.0, props_node, ACT_RIGHT))
    .bottom_pane(DockPane::new("Console", bottom_open, 92.0, logs_node, ACT_BOTTOM))
    .height(320.0)
    .status("Ln 12, Col 4") // splitters are drag-resizable by default
    .build(arena, theme)

// Uncontrolled: pass AUTO_ACTION and the panel keeps the open state itself.
DockPane::new("Explorer", true, 176.0, tree_node, AUTO_ACTION)"#,
        props: &[
            (
                "new(title, center_title, body)",
                "&str, &str, NodeId",
                "Workspace title, center tab header, and document body",
            ),
            (
                "left_pane(pane)",
                "DockPane",
                "Attaches collapsible left navigation/explorer panel",
            ),
            (
                "right_pane(pane)",
                "DockPane",
                "Attaches collapsible right inspector/details panel",
            ),
            (
                "bottom_pane(pane)",
                "DockPane",
                "Attaches collapsible bottom terminal/output drawer",
            ),
            (
                "height(px)",
                "f32",
                "Logical viewport height of the docked workspace frame",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::MarkdownEditor,
        slug: "markdown-editor",
        name: "MarkdownEditor",
        category: Category::FormControls,
        summary: "Pure Rust Markdown editor & preview widget with Write/Split/Preview modes, preview_only & editor_only presets, chrome variants, rich inline Typeset rendering, and live word/read-time stats.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{MarkdownEditor, MarkdownEditorMode, MarkdownEditorVariant};",
        code_example: r#"// Full Write | Split | Preview workbench:
MarkdownEditor::new(
    &source_markdown,
    mode,
    ACT_MD_FOCUS,
    ACT_MD_MODE_BASE,
    ACT_MD_INSERT_BASE,
)
    .variant(MarkdownEditorVariant::Default)
    .title("README.md")
    .focused(is_focused)
    .height(340.0)
    .scroll_ids(SCROLL_SRC, SCROLL_PREV)
    .build(arena, theme)

// Standalone Preview Only or Editor Only:
MarkdownEditor::preview_only(&doc).title("DOCS.md").build(arena, theme);
MarkdownEditor::editor_only(&draft, ACT_FOCUS, ACT_INSERT).build(arena, theme);"#,
        props: &[
            (
                "new / preview_only / editor_only",
                "constructors",
                "Full Write|Split|Preview workbench, standalone preview, or write-only composer",
            ),
            (
                "variant(MarkdownEditorVariant)",
                "Default | Minimal | Borderless | Document",
                "Switches chrome density, framing, and editorial preview padding",
            ),
            (
                "title / placeholder / on_copy",
                "&str / ActionId",
                "Optional filename badge, empty hint text, and header Copy button",
            ),
            (
                "show_toolbar / show_mode_switcher / show_footer / show_line_numbers",
                "bool",
                "Fine-grained chrome toggles to compose any editor or preview layout",
            ),
            (
                "height / min_height / scroll_ids",
                "f32 / (ScrollId, ScrollId)",
                "Fixed scrollable pane height or fluid minimum height with independent scrollbars",
            ),
            (
                "typeset_config(TypesetConfig)",
                "TypesetConfig",
                "Customizes preview typography preset (Docs, Compact, Reading, Chat, Large)",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DateRangePicker,
        slug: "date-range-picker",
        name: "DateRangePicker",
        category: Category::FormControls,
        summary: "Dual-end calendar date range picker with quick presets, highlighted span band, day counter, and clear control.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DateRangePicker, DateRangePreset, format_date_range};",
        code_example: r#"DateRangePicker::new(2026, 12, ACT_DAY_BASE, ACT_PREV, ACT_NEXT)
    .range(start_day, end_day)
    .presets([
        DateRangePreset::new("Last 7 days", ACT_PRESET_0),
        DateRangePreset::new("Sprint 14d", ACT_PRESET_1),
        DateRangePreset::new("Full Month", ACT_PRESET_2),
    ])
    .on_clear(ACT_CLEAR)
    .build(arena, theme)"#,
        props: &[
            (
                "new(year, month, ...)",
                "i32, u32, ActionId...",
                "Calendar month/year plus day-cell and month-nav actions",
            ),
            (
                "range(start, end)",
                "Option<u32>, Option<u32>",
                "Active start and end day-of-month selection",
            ),
            (
                "presets(iter)",
                "IntoIterator<DateRangePreset>",
                "Sidebar quick-select range buttons",
            ),
            (
                "on_clear(action)",
                "ActionId",
                "Adds a Clear button to reset the selected range",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::KanbanBoard,
        slug: "kanban-board",
        name: "KanbanBoard",
        category: Category::DataDisplay,
        summary: "Reusable multi-column GPU Kanban board with WIP limit warnings, priority badges, progress bars, and card transitions.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{KanbanBoard, KanbanColumn, KanbanCard, KanbanPriority};",
        code_example: r#"KanbanBoard::new([
    KanbanColumn::new("Backlog", backlog_cards).on_add(ACT_ADD_BACKLOG),
    KanbanColumn::new("In Progress", wip_cards).wip_limit(2),
    KanbanColumn::new("Done", done_cards),
])
    .compact(false)
    .build(arena, theme)"#,
        props: &[
            (
                "new(columns)",
                "IntoIterator<KanbanColumn>",
                "Ordered columns rendered in a responsive flex row",
            ),
            (
                "compact(bool)",
                "bool",
                "Reduces card and column spacing for dense dashboards",
            ),
            (
                "KanbanColumn::wip_limit",
                "usize",
                "Highlights column border and badge when card count exceeds cap",
            ),
            (
                "KanbanCard::priority",
                "KanbanPriority",
                "Low, Medium, High, or Urgent semantic tone badge",
            ),
            (
                "KanbanCard::move_actions",
                "Option<ActionId>, Option<ActionId>",
                "Wires left/right column transition arrow controls",
            ),
        ],
    },
];
