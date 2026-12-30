use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for the 6 rich workspace & data components.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::TransferList,
        slug: "transfer-list",
        name: "TransferList",
        category: Category::FormControls,
        summary: "Dual-pane shuttle picker for moving permissions, features, or records between Available and Assigned columns with batch actions.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{TransferItem, TransferList};",
        code_example: r#"TransferList::new(&items)
    .titles("Available Scopes", "Assigned Scopes")
    .on_toggle(|i| Msg::Toggle(i))
    .on_move(ACT_RIGHT, ACT_LEFT, ACT_ALL_RIGHT, ACT_ALL_LEFT)
    .on_toggle_all(ACT_SRC_ALL, ACT_DST_ALL)
    .build(arena, theme)"#,
        props: &[
            (
                "items",
                "&[TransferItem]",
                "Items with label, optional meta tag, selected flag, and target-pane flag.",
            ),
            (
                "titles",
                "(source, target)",
                "Custom headers for the left and right shuttle columns.",
            ),
            (
                "on_toggle",
                "ActionId",
                "Dispatches `base + index` when clicking an item row.",
            ),
            (
                "on_move",
                "4 × ActionId",
                "Wires Move Right, Move Left, Move All Right, and Move All Left buttons.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::FilterBar,
        slug: "filter-bar",
        name: "FilterBar",
        category: Category::FormControls,
        summary: "Structured faceted query bar with toggleable `field op value` filter chips, dismiss controls, live match count, and saved view presets.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{FilterBar, FilterChip, FilterPreset};",
        code_example: r#"FilterBar::new(&chips)
    .presets(&presets)
    .result_count(matches)
    .on_toggle(|i| Msg::Toggle(i))
    .on_remove(|i| Msg::Remove(i))
    .on_preset(|i| Msg::Preset(i))
    .on_add(ACT_ADD)
    .on_clear_all(ACT_CLEAR)
    .build(arena, theme)"#,
        props: &[
            (
                "chips",
                "&[FilterChip]",
                "Structured filter pills with field, operator, value, and active toggle.",
            ),
            (
                "presets",
                "&[FilterPreset]",
                "One-click saved filter preset pills rendered below the bar.",
            ),
            (
                "result_count",
                "usize",
                "Optional live match counter shown on the trailing edge.",
            ),
            (
                "on_clear_all",
                "ActionId",
                "Clears all active filter pills in one click.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::QueryBuilder,
        slug: "query-builder",
        name: "QueryBuilder",
        category: Category::FormControls,
        summary: "Visual multi-condition AND/OR rule group builder with clickable operator cycling, per-rule enable toggles, match counters, and a live SQL WHERE preview.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{QueryBuilder, QueryCombinator, QueryOperator, QueryRule};",
        code_example: r#"QueryBuilder::new(combinator, &rules)
    .title("Revenue Segment Filter")
    .match_count(matches)
    .on_toggle_combinator(ACT_TOGGLE_COMB)
    .on_toggle_rule(|i| Msg::ToggleRule(i))
    .on_cycle_op(|i| Msg::CycleOp(i))
    .on_remove_rule(|i| Msg::RemoveRule(i))
    .on_add_rule(ACT_ADD_RULE)
    .on_clear_all(ACT_CLEAR)
    .on_copy_sql(ACT_COPY_SQL)
    .build(arena, theme)"#,
        props: &[
            (
                "combinator",
                "QueryCombinator",
                "Joins enabled rules with `All` (AND) or `Any` (OR).",
            ),
            (
                "rules",
                "&[QueryRule]",
                "Ordered rule rows specifying field, operator, value, and enabled flag.",
            ),
            (
                "show_sql_preview",
                "bool",
                "Toggles the live monospace SQL WHERE footer bar.",
            ),
            (
                "on_cycle_op",
                "ActionId",
                "Cycles comparison operators (`is`, `!=`, `contains`, `>`, `<`, `in`) on click.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::RotaryKnob,
        slug: "rotary-knob",
        name: "RotaryKnob",
        category: Category::FormControls,
        summary: "Pure-GPU SDF circular rotary dial with 270° rounded-cap arc sweep, radial tick marks, orbiting indicator dot, and smooth drag scrubbing.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{RotaryKnob, RotaryKnobSize, RotaryKnobTone, rotary_value_from_drag};",
        code_example: r#"RotaryKnob::new(gain)
    .range(0.0, 100.0)
    .label("Master Gain")
    .unit("%")
    .size(RotaryKnobSize::Md)
    .tone(RotaryKnobTone::Accent)
    .on_drag(ACT_KNOB_DRAG)
    .on_click(ACT_KNOB_STEP)
    .build(arena, theme)"#,
        props: &[
            (
                "value",
                "f32",
                "Current numeric parameter value inside `[min, max]`.",
            ),
            (
                "range",
                "(f32, f32)",
                "Inclusive minimum and maximum bounds.",
            ),
            (
                "size / tone",
                "RotaryKnobSize / Tone",
                "Diameter preset (`Sm`, `Md`, `Lg`) and semantic arc colour.",
            ),
            (
                "on_drag",
                "ActionId",
                "Continuous drag scrubbing paired with `rotary_value_from_drag`.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Sparkline,
        slug: "sparkline",
        name: "Sparkline",
        category: Category::DataDisplay,
        summary: "Ultra-compact inline GPU trend chart (`Area`, `Line`, and `Bars`) with gradient trapezoids, dashed average baseline, peak/trough dots, and delta badge.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Sparkline, SparklineTone, SparklineVariant, sparkline_delta};",
        code_example: r#"Sparkline::new(&series)
    .variant(SparklineVariant::Area)
    .tone(SparklineTone::Success)
    .size(220.0, 52.0)
    .label("p95 Latency")
    .value_text("18.4 ms")
    .delta_text("-12.6%")
    .show_baseline(true)
    .show_minmax(true)
    .build(arena, theme)"#,
        props: &[
            ("values", "&[f32]", "Ordered numeric time-series points."),
            (
                "variant",
                "SparklineVariant",
                "`Area` (gradient trapezoid fill), `Line`, or `Bars`.",
            ),
            (
                "show_baseline / show_minmax",
                "bool",
                "Renders a dashed average line and peak/trough highlight dots.",
            ),
            (
                "on_select",
                "ActionId",
                "Optional interactive point inspection dispatching `base + idx`.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DotMatrix,
        slug: "dot-matrix",
        name: "DotMatrix",
        category: Category::DataDisplay,
        summary: "A series drawn as columns of small square lamps that flicker softly: progress strips, levels, and floating bands.",
        supports_control_matrix: false,
        import_path: "use eayui_components::DotMatrix;",
        code_example: r#"DotMatrix::new(&levels)
    .size(320.0, 72.0)
    .alert_from(0.85)
    .label("Load, high in the last hour")
    .build(arena, theme)"#,
        props: &[
            (
                "new",
                "&[f32]",
                "Column heights from `0.0` to `1.0`, resampled to the width.",
            ),
            (
                "floors",
                "&[f32]",
                "Where each column starts, for bands that float.",
            ),
            (
                "size / dot",
                "f32",
                "Size of the chart (default `240 × 64`) and side of one dot (`2.0`).",
            ),
            (
                "alert_from",
                "f32",
                "Share of the width from which dots take the alert colour.",
            ),
            (
                "track / paused",
                "bool",
                "Shows the unlit dots, or holds the flicker still.",
            ),
            (
                "label",
                "impl Into<Cow<str>>",
                "What the chart says, for screen readers.",
            ),
            (
                "color / style",
                "Rgba / DotMatrixStyle",
                "Colour of the lit dots, or every colour at once.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ShortcutInput,
        slug: "shortcut-input",
        name: "ShortcutInput",
        category: Category::FormControls,
        summary: "Interactive keyboard shortcut and hotkey binder rendering keycap badges, live key-capture recording state, conflict alerts, and reset/clear controls.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ShortcutInput, format_shortcut_keys};",
        code_example: r#"ShortcutInput::new(&keys)
    .label("Quick Action")
    .recording(is_recording)
    .hint("Click and press any key to rebind")
    .conflict(conflict_msg)
    .on_toggle_record(ACT_RECORD)
    .on_clear(ACT_CLEAR)
    .on_reset(ACT_RESET)
    .build(arena, theme)"#,
        props: &[
            (
                "keys",
                "&[&str]",
                "Ordered modifier and primary key labels rendered as keycaps.",
            ),
            (
                "recording",
                "bool",
                "Highlights the field with a live capture indicator.",
            ),
            (
                "conflict",
                "Option<&str>",
                "Displays a warning hint when the binding collides with another command.",
            ),
            (
                "on_clear / on_reset",
                "ActionId",
                "Optional trailing clear and restore-default actions.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::SpotlightTour,
        slug: "spotlight-tour",
        name: "SpotlightTour",
        category: Category::Overlays,
        summary: "Multi-step interactive onboarding walkthrough and coachmark card with linear progress bar, target anchor tag, clickable dots, and completion summary.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{SpotlightTour, TourStep};",
        code_example: r#"SpotlightTour::new(&steps)
    .current(step_idx)
    .completed(is_done)
    .on_nav(ACT_PREV, ACT_NEXT, ACT_SKIP)
    .on_step(|i| Msg::Step(i))
    .on_restart(ACT_RESTART)
    .build(arena, theme)"#,
        props: &[
            (
                "steps",
                "&[TourStep]",
                "Ordered walkthrough steps with title, body, target label, icon, and badge.",
            ),
            ("current", "usize", "Active 0-based step index."),
            (
                "completed",
                "bool",
                "Switches to the completion card with a Restart button.",
            ),
            (
                "on_nav / on_step",
                "ActionId",
                "Wires Back, Next/Finish, Skip, and direct step-dot jumps.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::CodeDiff,
        slug: "code-diff",
        name: "CodeDiff",
        category: Category::DataDisplay,
        summary: "Structured LCS source-code diff viewer with Unified and Side-by-Side Split modes, line-number gutters, added/removed stats, and unified patch export.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CodeDiff, CodeDiffMode, format_unified_patch};",
        code_example: r#"CodeDiff::new(before_src, after_src)
    .file_path("src/renderer/glass.rs")
    .mode(CodeDiffMode::Split)
    .on_mode_actions(ACT_UNIFIED, ACT_SPLIT)
    .on_copy_patch(ACT_COPY_PATCH, copied)
    .build(arena, theme)"#,
        props: &[
            (
                "before / after",
                "&str",
                "Original and revised source strings compared via LCS.",
            ),
            (
                "mode",
                "CodeDiffMode",
                "Switches between `Unified` and two-column `Split` views.",
            ),
            (
                "show_line_numbers",
                "bool",
                "Shows or hides old/new 1-based line-number gutters.",
            ),
            (
                "on_copy_patch",
                "(ActionId, bool)",
                "Wires unified `.diff` patch copy with copied state.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::JsonTree,
        slug: "json-tree",
        name: "JsonTree",
        category: Category::DataDisplay,
        summary: "Collapsible typed JSON inspector with semantic value highlighting, u64 bitmask node folding, Expand/Collapse All toolbar controls, and pretty JSON export.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{JsonNode, JsonTree};",
        code_example: r#"JsonTree::new(&root_node)
    .title("pr_checks.json")
    .expanded_mask(mask)
    .on_toggle(|i| Msg::Toggle(i))
    .on_expand_collapse(ACT_EXPAND_ALL, ACT_COLLAPSE_ALL)
    .on_copy_json(ACT_COPY_JSON, copied)
    .build(arena, theme)"#,
        props: &[
            (
                "root",
                "&JsonNode",
                "Hierarchical JSON object, array, or primitive tree.",
            ),
            (
                "expanded_mask",
                "u64",
                "Bitmask controlling expanded state for up to 64 containers.",
            ),
            (
                "on_toggle",
                "ActionId",
                "Dispatches `base + container_idx` when toggling a node.",
            ),
            (
                "on_copy_json",
                "(ActionId, bool)",
                "Exports `root.to_pretty_json()` to clipboard.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::NavLinks,
        slug: "nav-links",
        name: "NavLinks",
        category: Category::Navigation,
        summary: "Navigation link row with a spring-animated sliding indicator: hover-following underline or highlight, segmented pill, or tab underline. Works uncontrolled out of the box.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{NavIndicator, NavLink, NavLinks};",
        code_example: r#"NavLinks::new(1, [
    NavLink::new("Product"),
    NavLink::new("Pricing"),
    NavLink::new("Inbox").icon(IconKind::Inbox).count(12),
])
.indicator(NavIndicator::Underline)
.build(arena, theme)"#,
        props: &[
            (
                "id / links",
                "u64 / IntoIterator<NavLink>",
                "Stable key for hover tracking and springs, plus the links.",
            ),
            (
                "indicator",
                "NavIndicator",
                "`Underline` / `Highlight` follow the pointer; `Pill` / `Tab` mark the active link.",
            ),
            (
                "active",
                "Option<usize>",
                "Active link (controlled), or the initial one when links have no `on_click`.",
            ),
            (
                "NavLink::icon / count / on_click",
                "IconKind / u32 / ActionId",
                "Leading icon, trailing count badge, and your router action.",
            ),
            ("icons_only", "bool", "Hide labels for narrow bars."),
        ],
    },
];
