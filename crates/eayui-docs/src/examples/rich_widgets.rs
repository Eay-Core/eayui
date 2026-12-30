//! Scroll-down "Examples & Variants" sections for `TransferList`, `FilterBar`,
//! `RotaryKnob`, `Sparkline`, `ShortcutInput`, and `SpotlightTour`.

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    CodeDiff, CodeDiffMode, DotMatrix, FilterBar, FilterChip, FilterPreset, IconKind, JsonNode,
    JsonTree, NavIndicator, NavLink, NavLinks, QueryBuilder, QueryCombinator, QueryOperator,
    QueryRule, RotaryKnob, RotaryKnobSize, RotaryKnobTone, ShortcutInput, Sparkline, SparklineTone,
    SparklineVariant, SpotlightTour, TourStep, TransferItem, TransferList, ui,
};
use eayui_core::{NodeId, UiArena};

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
                let ex1 = ui!(arena, t =>
                    TransferList(
                        &locked,
                        titles: ("Optional Modules", "Enabled Modules"),
                        width: 540.0,
                        pane_height: 150.0,
                    )
                );
                let empty_target = [
                    TransferItem::new("us-east-1"),
                    TransferItem::new("eu-central-1"),
                    TransferItem::new("ap-southeast-1"),
                ];
                let ex2 = ui!(arena, t =>
                    TransferList(
                        &empty_target,
                        titles: ("Available Regions", "Replica Targets"),
                        empty_labels: ("All regions active", "Select regions to replicate"),
                        width: 540.0,
                        pane_height: 130.0,
                    )
                );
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
                let ex1 = ui!(arena, t =>
                    FilterBar(
                        &compact_chips,
                        show_add_button: false,
                        result_count: 7,
                        width: 520.0,
                    )
                );
                let empty_presets = [
                    FilterPreset::new("Last 24h", false),
                    FilterPreset::new("Assigned to me", false),
                    FilterPreset::new("Open PRs", false),
                ];
                let ex2 = ui!(arena, t =>
                    FilterBar(&[], presets: &empty_presets, result_count: 1_240, width: 520.0)
                );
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
                let ex1 = ui!(arena, t =>
                    QueryBuilder(
                        QueryCombinator::Any,
                        &any_rules,
                        title: "High-Value OR Segment",
                        match_count: 38,
                        width: 560.0,
                    )
                );
                let muted_rules = [
                    QueryRule::new("status", QueryOperator::NotEquals, "paused"),
                    QueryRule::new("region", QueryOperator::Contains, "ap").enabled(false),
                ];
                let ex2 = ui!(arena, t =>
                    QueryBuilder(
                        QueryCombinator::All,
                        &muted_rules,
                        title: "Compact Filter (SQL Hidden)",
                        show_sql_preview: false,
                        width: 560.0,
                    )
                );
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
                let sizes = ui!(arena, t =>
                    Row(
                        items_end,
                        gap: t.space.xl,
                        children: [
                            RotaryKnob(35.0, label: "Small", unit: "%", size: RotaryKnobSize::Sm),
                            RotaryKnob(62.0, label: "Medium", unit: "%", size: RotaryKnobSize::Md),
                            RotaryKnob(88.0, label: "Large", unit: "%", size: RotaryKnobSize::Lg),
                        ],
                    )
                );

                let tones = ui!(arena, t =>
                    Row(
                        items_center,
                        gap: t.space.lg,
                        children: [
                            RotaryKnob(76.0, label: "Accent", tone: RotaryKnobTone::Accent),
                            RotaryKnob(92.0, label: "Success", tone: RotaryKnobTone::Success),
                            RotaryKnob(58.0, label: "Warning", tone: RotaryKnobTone::Warning),
                            RotaryKnob(94.0, label: "Danger", tone: RotaryKnobTone::Danger),
                            RotaryKnob(40.0, label: "Disabled", disabled: true),
                        ],
                    )
                );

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
            ComponentId::DotMatrix => {
                let floors = [0.1, 0.2, 0.25, 0.4, 0.5, 0.55];
                let tops = [0.4, 0.45, 0.6, 0.7, 0.85, 0.95];
                let ex = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.lg,
                        children: [
                            DotMatrix(&[1.0], size: (160.0, 10.0), color: t.colors.success),
                            DotMatrix(&tops, floors: &floors, size: (160.0, 46.0), color: t.colors.info),
                            DotMatrix(&tops, size: (160.0, 46.0), dot: 4.0, alert_from: 0.7),
                        ],
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Strip, floating band & large dots",
                    "`.size(160.0, 10.0)` makes a progress strip, `.floors(..)` lifts the columns, and `.dot(4.0)` makes the lamps larger.",
                    ex,
                )]
            }
            ComponentId::Sparkline => {
                let up = [12.0, 14.0, 13.0, 18.0, 22.0, 21.0, 29.0, 34.0];
                let down = [42.0, 39.0, 41.0, 33.0, 29.0, 31.0, 24.0, 19.0];
                let bars = [8.0, 15.0, 12.0, 24.0, 19.0, 28.0, 22.0, 31.0, 26.0, 35.0];

                let row = ui!(arena, t =>
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.lg,
                        children: [
                            Sparkline(
                                &up,
                                variant: SparklineVariant::Area,
                                tone: SparklineTone::Success,
                                size: (160.0, 46.0),
                                label: "MRR",
                                value_text: "$48.2k",
                                delta_text: "+18.4%",
                            ),
                            Sparkline(
                                &down,
                                variant: SparklineVariant::Line,
                                tone: SparklineTone::Danger,
                                size: (160.0, 46.0),
                                label: "Error Rate",
                                value_text: "0.19%",
                                delta_text: "-54.7%",
                                show_baseline: true,
                            ),
                            Sparkline(
                                &bars,
                                variant: SparklineVariant::Bars,
                                tone: SparklineTone::Accent,
                                size: (160.0, 46.0),
                                label: "Deploys",
                                value_text: "35",
                                delta_text: "+9 today",
                            ),
                        ],
                    )
                );

                vec![self.example_frame(
                    arena,
                    "Area, Line & Micro-Bars",
                    "Drop inline sparklines straight into KPI headers, dashboards, or dense data tables.",
                    row,
                )]
            }
            ComponentId::ShortcutInput => {
                let states = ui!(arena, t =>
                    Column(
                        gap: t.space.md,
                        children: [
                            ShortcutInput(
                                &[],
                                label: "Unassigned Command",
                                placeholder: "Click to bind a shortcut",
                                width: 340.0,
                            ),
                            ShortcutInput(
                                &["⌘", "K"],
                                label: "Conflict Detection",
                                conflict: Some("Already assigned to Command Palette"),
                                width: 340.0,
                            ),
                            ShortcutInput(
                                &["Ctrl", "S"],
                                label: "System Shortcut (Locked)",
                                disabled: true,
                                width: 340.0,
                            ),
                        ],
                    )
                );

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
                let compact = ui!(arena, t =>
                    SpotlightTour(&steps, current: 0, show_progress_bar: false, width: 360.0)
                );
                let done = ui!(arena, t => SpotlightTour(&steps, completed: true, width: 360.0));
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
                let unified = ui!(arena, t =>
                    CodeDiff(
                        "fn fps() -> u32 { 60 }",
                        "fn fps() -> u32 { 120 }",
                        file_path: "src/clock.rs",
                        mode: CodeDiffMode::Unified,
                    )
                );
                let split = ui!(arena, t =>
                    CodeDiff(
                        "let radius = 8.0;\nlet blur = 0.0;",
                        "let radius = 16.0;\nlet blur = 14.0;",
                        file_path: "src/glass.rs",
                        mode: CodeDiffMode::Split,
                        show_line_numbers: false,
                    )
                );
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
                let open = ui!(arena, t =>
                    JsonTree(&payload, title: "ci_summary.json", expanded_mask: u64::MAX)
                );
                let folded = ui!(arena, t =>
                    JsonTree(&payload, title: "ci_summary.json (folded)", expanded_mask: 0)
                );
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
                let pill = ui!(arena, t =>
                    NavLinks(
                        0x4E4C_0E01,
                        [
                            NavLink::new("Inbox").icon(IconKind::Inbox).count(12),
                            NavLink::new("Mentions").icon(IconKind::AtSign).count(3),
                            NavLink::new("Archive").icon(IconKind::Folder),
                        ],
                        indicator: NavIndicator::Pill,
                    )
                );
                let tabs = ui!(arena, t =>
                    NavLinks(
                        0x4E4C_0E02,
                        ["Overview", "Deployments", "Logs", "Settings"].map(NavLink::new),
                        indicator: NavIndicator::Tab,
                    )
                );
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
