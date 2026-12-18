//! Scroll-down "Examples & Variants" sections for `TransferList`, `FilterBar`,
//! `RotaryKnob`, `Sparkline`, `ShortcutInput`, and `SpotlightTour`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    CodeDiff, CodeDiffMode, FilterBar, FilterChip, FilterPreset, IconKind, JsonNode, JsonTree,
    NavIndicator, NavLink, NavLinks, QueryBuilder, QueryCombinator, QueryOperator, QueryRule,
    RotaryKnob, RotaryKnobSize, RotaryKnobTone, ShortcutInput, Sparkline, SparklineTone,
    SparklineVariant, SpotlightTour, TourStep, TransferItem, TransferList,
};
use eayui_core::{NodeId, UiArena, div};

impl DocsApp {
    pub(super) fn examples_rich_widgets(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> Vec<NodeId> {
        let t = &self.theme;
        match id {
            ComponentId::TransferList => {
                let locked = [
                    TransferItem::new("Core GPU Pipeline")
                        .in_target(true)
                        .disabled(true)
                        .meta("required"),
                    TransferItem::new("WebGL2 Fallback").in_target(true),
                    TransferItem::new("Font Atlas Cache").selected(true),
                    TransferItem::new("SVG Rasterizer").meta("optional"),
                ];
                let ex1 = TransferList::new(&locked)
                    .titles("Optional Modules", "Enabled Modules")
                    .width(540.0)
                    .pane_height(150.0)
                    .build(arena, t);
                let empty_target = [
                    TransferItem::new("us-east-1"),
                    TransferItem::new("eu-central-1"),
                    TransferItem::new("ap-southeast-1"),
                ];
                let ex2 = TransferList::new(&empty_target)
                    .titles("Available Regions", "Replica Targets")
                    .empty_labels("All regions active", "Select regions to replicate")
                    .width(540.0)
                    .pane_height(130.0)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Locked & Required Items",
                        "Items marked `.disabled(true)` stay pinned while remaining items transfer freely.",
                        ex1,
                    ),
                    self.example_frame(
                        arena,
                        "Custom Empty-State Messaging",
                        "Configure empty source and target messages for clarity before items are moved.",
                        ex2,
                    ),
                ]
            }
            ComponentId::FilterBar => {
                let compact_chips = [
                    FilterChip::new("severity", "is", "critical"),
                    FilterChip::new("service", "contains", "billing").active(false),
                ];
                let ex1 = FilterBar::new(&compact_chips)
                    .show_add_button(false)
                    .result_count(7)
                    .width(520.0)
                    .build(arena, t);
                let empty_presets = [
                    FilterPreset::new("Last 24h", false),
                    FilterPreset::new("Assigned to me", false),
                    FilterPreset::new("Open PRs", false),
                ];
                let ex2 = FilterBar::new(&[])
                    .presets(&empty_presets)
                    .result_count(1_240)
                    .width(520.0)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Active & Muted Filter Pills",
                        "Toggle individual facets off without deleting them to compare result counts.",
                        ex1,
                    ),
                    self.example_frame(
                        arena,
                        "Empty State with Quick Presets",
                        "When no filters are active, presets offer one-click saved views.",
                        ex2,
                    ),
                ]
            }
            ComponentId::QueryBuilder => {
                let any_rules = [
                    QueryRule::new("tier", QueryOperator::Equals, "enterprise"),
                    QueryRule::new("arr", QueryOperator::GreaterThan, "50000"),
                ];
                let ex1 = QueryBuilder::new(QueryCombinator::Any, &any_rules)
                    .title("High-Value OR Segment")
                    .match_count(38)
                    .width(560.0)
                    .build(arena, t);
                let muted_rules = [
                    QueryRule::new("status", QueryOperator::NotEquals, "paused"),
                    QueryRule::new("region", QueryOperator::Contains, "ap").enabled(false),
                ];
                let ex2 = QueryBuilder::new(QueryCombinator::All, &muted_rules)
                    .title("Compact Filter (SQL Hidden)")
                    .show_sql_preview(false)
                    .width(560.0)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "OR Combinator with Live SQL Preview",
                        "Switch between AND and OR logic while rendering a real-time SQL WHERE clause.",
                        ex1,
                    ),
                    self.example_frame(
                        arena,
                        "Muted Rules & Compact Mode",
                        "Temporarily disable individual predicates without removing them from the rule group.",
                        ex2,
                    ),
                ]
            }
            ComponentId::RotaryKnob => {
                let sizes = div()
                    .row()
                    .items_end()
                    .gap(t.space.xl)
                    .children([
                        RotaryKnob::new(35.0)
                            .label("Small")
                            .unit("%")
                            .size(RotaryKnobSize::Sm)
                            .build(arena, t),
                        RotaryKnob::new(62.0)
                            .label("Medium")
                            .unit("%")
                            .size(RotaryKnobSize::Md)
                            .build(arena, t),
                        RotaryKnob::new(88.0)
                            .label("Large")
                            .unit("%")
                            .size(RotaryKnobSize::Lg)
                            .build(arena, t),
                    ])
                    .build(arena);

                let tones = div()
                    .row()
                    .items_center()
                    .gap(t.space.lg)
                    .children([
                        RotaryKnob::new(76.0)
                            .label("Accent")
                            .tone(RotaryKnobTone::Accent)
                            .build(arena, t),
                        RotaryKnob::new(92.0)
                            .label("Success")
                            .tone(RotaryKnobTone::Success)
                            .build(arena, t),
                        RotaryKnob::new(58.0)
                            .label("Warning")
                            .tone(RotaryKnobTone::Warning)
                            .build(arena, t),
                        RotaryKnob::new(94.0)
                            .label("Danger")
                            .tone(RotaryKnobTone::Danger)
                            .build(arena, t),
                        RotaryKnob::new(40.0)
                            .label("Disabled")
                            .disabled(true)
                            .build(arena, t),
                    ])
                    .build(arena);

                vec![
                    self.example_frame(
                        arena,
                        "Size Scale",
                        "Three calibrated diameters (`Sm`, `Md`, `Lg`) with proportional inner caps and readouts.",
                        sizes,
                    ),
                    self.example_frame(
                        arena,
                        "Semantic Tones & Disabled State",
                        "Use semantic tones for headroom meters, thermal limits, or audio thresholds.",
                        tones,
                    ),
                ]
            }
            ComponentId::Sparkline => {
                let up = [12.0, 14.0, 13.0, 18.0, 22.0, 21.0, 29.0, 34.0];
                let down = [42.0, 39.0, 41.0, 33.0, 29.0, 31.0, 24.0, 19.0];
                let bars = [8.0, 15.0, 12.0, 24.0, 19.0, 28.0, 22.0, 31.0, 26.0, 35.0];

                let row = div()
                    .row()
                    .wrap()
                    .items_center()
                    .justify_center()
                    .gap(t.space.lg)
                    .children([
                        Sparkline::new(&up)
                            .variant(SparklineVariant::Area)
                            .tone(SparklineTone::Success)
                            .size(160.0, 46.0)
                            .label("MRR")
                            .value_text("$48.2k")
                            .delta_text("+18.4%")
                            .build(arena, t),
                        Sparkline::new(&down)
                            .variant(SparklineVariant::Line)
                            .tone(SparklineTone::Danger)
                            .size(160.0, 46.0)
                            .label("Error Rate")
                            .value_text("0.19%")
                            .delta_text("-54.7%")
                            .show_baseline(true)
                            .build(arena, t),
                        Sparkline::new(&bars)
                            .variant(SparklineVariant::Bars)
                            .tone(SparklineTone::Accent)
                            .size(160.0, 46.0)
                            .label("Deploys")
                            .value_text("35")
                            .delta_text("+9 today")
                            .build(arena, t),
                    ])
                    .build(arena);

                vec![self.example_frame(
                    arena,
                    "Area, Line & Micro-Bars",
                    "Drop inline sparklines straight into KPI headers, dashboards, or dense data tables.",
                    row,
                )]
            }
            ComponentId::ShortcutInput => {
                let states = div()
                    .col()
                    .gap(t.space.md)
                    .children([
                        ShortcutInput::new(&[])
                            .label("Unassigned Command")
                            .placeholder("Click to bind a shortcut")
                            .width(340.0)
                            .build(arena, t),
                        ShortcutInput::new(&["⌘", "K"])
                            .label("Conflict Detection")
                            .conflict(Some("Already assigned to Command Palette"))
                            .width(340.0)
                            .build(arena, t),
                        ShortcutInput::new(&["Ctrl", "S"])
                            .label("System Shortcut (Locked)")
                            .disabled(true)
                            .width(340.0)
                            .build(arena, t),
                    ])
                    .build(arena);

                vec![self.example_frame(
                    arena,
                    "Empty, Conflict & Disabled States",
                    "Handles unbound placeholders, collision warnings, and read-only system bindings.",
                    states,
                )]
            }
            ComponentId::SpotlightTour => {
                let steps = [
                    TourStep::new(
                        "Compact Coachmark",
                        "Disable the top progress bar for lightweight feature callouts.",
                    )
                    .icon(IconKind::Info)
                    .badge("Tip"),
                    TourStep::new("Step Two", "Second step body."),
                ];
                let compact = SpotlightTour::new(&steps)
                    .current(0)
                    .show_progress_bar(false)
                    .width(360.0)
                    .build(arena, t);
                let done = SpotlightTour::new(&steps)
                    .completed(true)
                    .width(360.0)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Compact Callout (No Progress Bar)",
                        "Minimal coachmark card ideal for single-feature tips.",
                        compact,
                    ),
                    self.example_frame(
                        arena,
                        "Completed State",
                        "Clean confirmation banner with one-click restart when a walkthrough finishes.",
                        done,
                    ),
                ]
            }
            ComponentId::CodeDiff => {
                let unified = CodeDiff::new("fn fps() -> u32 { 60 }", "fn fps() -> u32 { 120 }")
                    .file_path("src/clock.rs")
                    .mode(CodeDiffMode::Unified)
                    .build(arena, t);
                let split = CodeDiff::new(
                    "let radius = 8.0;\nlet blur = 0.0;",
                    "let radius = 16.0;\nlet blur = 14.0;",
                )
                .file_path("src/glass.rs")
                .mode(CodeDiffMode::Split)
                .show_line_numbers(false)
                .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Unified Inline Patch",
                        "Compact single-column view with paired old/new line-number gutters.",
                        unified,
                    ),
                    self.example_frame(
                        arena,
                        "Borderless Split View (Gutters Hidden)",
                        "Two-column comparison ideal for side-by-side PR reviews.",
                        split,
                    ),
                ]
            }
            ComponentId::JsonTree => {
                let payload = JsonNode::object([
                    ("status", JsonNode::str("passed")),
                    ("checks", JsonNode::Num(14.0)),
                    ("coverage", JsonNode::Num(94.6)),
                    ("artifact", JsonNode::Null),
                ]);
                let open = JsonTree::new(&payload)
                    .title("ci_summary.json")
                    .expanded_mask(u64::MAX)
                    .build(arena, t);
                let folded = JsonTree::new(&payload)
                    .title("ci_summary.json (folded)")
                    .expanded_mask(0)
                    .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Expanded Typed Payload",
                        "Distinct theme colours for strings, numbers, booleans, and null literals.",
                        open,
                    ),
                    self.example_frame(
                        arena,
                        "Collapsed Root Summary",
                        "Set `expanded_mask(0)` to start with a single-line summary badge.",
                        folded,
                    ),
                ]
            }
            ComponentId::NavLinks => {
                let pill = NavLinks::new(
                    0x4E4C_0E01,
                    [
                        NavLink::new("Inbox").icon(IconKind::Inbox).count(12),
                        NavLink::new("Mentions").icon(IconKind::AtSign).count(3),
                        NavLink::new("Archive").icon(IconKind::Folder),
                    ],
                )
                .indicator(NavIndicator::Pill)
                .build(arena, t);
                let tabs = NavLinks::new(
                    0x4E4C_0E02,
                    ["Overview", "Deployments", "Logs", "Settings"].map(NavLink::new),
                )
                .indicator(NavIndicator::Tab)
                .build(arena, t);
                vec![
                    self.example_frame(
                        arena,
                        "Segmented Pill with Counts",
                        "Icons, labels and count badges; the raised pill slides to the clicked item.",
                        pill,
                    ),
                    self.example_frame(
                        arena,
                        "Tab Strip",
                        "`NavIndicator::Tab` keeps a flush underline on the active tab only.",
                        tabs,
                    ),
                ]
            }
            _ => Vec::new(),
        }
    }
}
