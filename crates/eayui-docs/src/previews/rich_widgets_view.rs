//! Live interactive preview stages for `TransferList`, `FilterBar`, `RotaryKnob`,
//! `Sparkline`, `ShortcutInput`, and `SpotlightTour`.

use super::rich_widgets_state::*;
use super::state::PreviewState;
use crate::catalog::ComponentId;
use eayui_components::{
    Button, ButtonSize, ButtonVariant, CodeDiff, DotMatrix, FilterBar, FilterChip, FilterPreset,
    IconKind, QueryBuilder, QueryRule, RotaryKnob, RotaryKnobSize, RotaryKnobTone, ShortcutInput,
    Sparkline, SparklineTone, SparklineVariant, SpotlightTour, TourStep, TransferItem,
    TransferList, sparkline_delta, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

const SPARK_SERIES: [f32; 12] = [
    14.2, 16.8, 15.1, 19.4, 23.0, 20.5, 26.8, 25.1, 31.4, 29.2, 34.6, 38.9,
];

/// Builds the live interactive preview for any of the 6 rich workspace/data components.
pub(crate) fn build_rich_widgets_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let rw = &state.rich_widgets;
    let c = &theme.colors;

    let node = match id {
        ComponentId::TransferList => {
            let items: Vec<TransferItem<'_>> = TRANSFER_LABELS
                .iter()
                .enumerate()
                .map(|(i, &(label, meta))| {
                    TransferItem::new(label)
                        .meta(meta)
                        .selected(rw.transfer_selected[i])
                        .in_target(rw.transfer_in_target[i])
                })
                .collect();

            let assigned = rw.transfer_in_target.iter().filter(|&&v| v).count();

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        TransferList(
                            &items,
                            titles: ("Available Scopes", "Assigned Scopes"),
                            width: 560.0,
                            pane_height: 210.0,
                            on_toggle: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferToggle(
                                    i,
                                )))
                            },
                            on_move: (
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferRight)),
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferLeft)),
                                crate::Msg::Demo(crate::DemoMsg::Rw(
                                    crate::RwMsg::TransferAllRight,
                                )),
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferAllLeft)),
                            ),
                            on_toggle_all: (
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferAllSrc)),
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TransferAllDst)),
                            ),
                        ),
                        Row(
                            w: 560.0,
                            items_center,
                            justify_between,
                            children: [
                                Text(
                                    format!("{assigned} of 6 scopes assigned to service role"),
                                    color: c.text_muted,
                                    size: theme.type_scale.caption,
                                ),
                                Button(
                                    "Reset",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                        crate::RwMsg::TransferReset,
                                    )),
                                ),
                            ],
                        ),
                    ],
                )
            )
        }

        ComponentId::FilterBar => {
            let chips: Vec<FilterChip<'_>> = rw
                .filters
                .iter()
                .map(|(f, op, v, active)| {
                    FilterChip::new(f.as_str(), op.as_str(), v.as_str()).active(*active)
                })
                .collect();
            let presets = [
                FilterPreset::new("Prod Core", rw.filter_preset == Some(0)),
                FilterPreset::new("High Latency", rw.filter_preset == Some(1)),
                FilterPreset::new("Zero Errors", rw.filter_preset == Some(2)),
            ];
            let active_count = rw.filters.iter().filter(|f| f.3).count();
            let matches = (148usize).saturating_sub(active_count * 29).max(6);

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        FilterBar(
                            &chips,
                            presets: &presets,
                            result_count: matches,
                            width: 580.0,
                            on_toggle: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::FilterToggle(i)))
                            },
                            on_remove: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::FilterRemove(i)))
                            },
                            on_preset: |i| {
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::FilterPreset(i)))
                            },
                            on_add: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::FilterAdd)),
                            on_clear_all: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::FilterClear)),
                        ),
                        Text(
                            "Click any filter pill to toggle it, × to dismiss, or pick a saved preset.",
                            color: c.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            )
        }

        ComponentId::QueryBuilder => {
            let rules: Vec<QueryRule<'_>> = rw
                .qb_rules
                .iter()
                .map(|(f, op, v, en)| QueryRule::new(f.as_str(), *op, v.as_str()).enabled(*en))
                .collect();
            let active_count = rules.iter().filter(|r| r.enabled).count();
            let matches = match rw.qb_combinator {
                eayui_components::QueryCombinator::All => {
                    (240usize).saturating_sub(active_count * 52).max(12)
                }
                eayui_components::QueryCombinator::Any => (64 + active_count * 44).min(240),
            };
            ui!(arena, theme =>
                Column(
                    w_full,
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        QueryBuilder(
                            rw.qb_combinator,
                            &rules,
                            title: "Revenue Segment Query",
                            match_count: matches,
                            width: 620.0,
                            copied_sql: rw.qb_copied,
                            on_toggle_combinator: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbToggleComb)),
                            on_toggle_rule: |i| crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbToggle(i))),
                            on_cycle_op: |i| crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbCycleOp(i))),
                            on_remove_rule: |i| crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbRemove(i))),
                            on_add_rule: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbAdd)),
                            on_clear_all: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbClear)),
                            on_copy_sql: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::QbCopySql)),
                        ),
                        Text(
                            "Toggle ALL (AND) / ANY (OR), click any operator chip to cycle comparisons, or copy the live SQL clause.",
                            color: c.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            )
        }

        ComponentId::RotaryKnob => ui!(arena, theme =>
            Column(
                items_center,
                gap: theme.space.md,
                children: [
                    Row(
                        items_center,
                        justify_center,
                        gap: theme.space.xl,
                        children: [
                            RotaryKnob(
                                rw.knob_gain,
                                range: (0.0, 100.0),
                                label: "Master Gain",
                                unit: "%",
                                size: RotaryKnobSize::Lg,
                                tone: RotaryKnobTone::Accent,
                                on_drag: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::KnobGainDrag)),
                                on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                    crate::RwMsg::KnobGainClick,
                                )),
                            ),
                            RotaryKnob(
                                rw.knob_freq,
                                range: (20.0, 2000.0),
                                label: "Low-Pass",
                                unit: " Hz",
                                size: RotaryKnobSize::Md,
                                tone: RotaryKnobTone::Success,
                                on_drag: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::KnobFreqDrag)),
                                on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                    crate::RwMsg::KnobFreqClick,
                                )),
                            ),
                            RotaryKnob(
                                rw.knob_mix,
                                range: (0.0, 100.0),
                                label: "Reverb Mix",
                                unit: "%",
                                size: RotaryKnobSize::Md,
                                tone: RotaryKnobTone::Warning,
                                on_drag: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::KnobMixDrag)),
                                on_click: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::KnobMixClick)),
                            ),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: theme.space.sm,
                        children: [
                            Text(
                                "Drag upward/rightward or click any dial to adjust.",
                                color: c.text_muted,
                                size: theme.type_scale.caption,
                            ),
                            Button(
                                "Reset",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::KnobReset)),
                            ),
                        ],
                    ),
                ],
            )
        ),

        ComponentId::DotMatrix => {
            let levels: [f32; 48] = std::array::from_fn(|k| {
                let x = k as f32;
                0.4 + 0.25 * (x * 0.21).sin() + 0.2 * (x * 0.53).cos() + x * 0.004
            });
            ui!(arena, theme =>
                DotMatrix(
                    &levels,
                    size: (360.0, 96.0),
                    alert_from: 0.86,
                    label: "Load over the day, high at the end",
                )
            )
        }

        ComponentId::Sparkline => {
            let delta = sparkline_delta(&SPARK_SERIES).unwrap_or(0.0);
            let delta_str = format!("{delta:+.1}%");
            let sel_idx = rw.spark_selected.unwrap_or(SPARK_SERIES.len() - 1);
            let sel_val = SPARK_SERIES[sel_idx.min(SPARK_SERIES.len() - 1)];

            let variants = [
                ("Area", SparklineVariant::Area, 0),
                ("Line", SparklineVariant::Line, 1),
                ("Bars", SparklineVariant::Bars, 2),
            ];

            let tones = [
                ("Accent", SparklineTone::Accent, 0),
                ("Success", SparklineTone::Success, 1),
                ("Warning", SparklineTone::Warning, 2),
                ("Danger", SparklineTone::Danger, 3),
            ];

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.xs,
                    children: [
                        Column(
                            items_center,
                            gap: theme.space.md,
                            p: theme.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: theme.radius.md,
                            children: [
                                Sparkline(
                                    &SPARK_SERIES,
                                    variant: rw.spark_variant,
                                    tone: rw.spark_tone,
                                    size: (340.0, 84.0),
                                    label: "Throughput (req/s)",
                                    value_text: format!("{sel_val:.1}k"),
                                    delta_text: delta_str,
                                    show_baseline: rw.spark_baseline,
                                    show_minmax: rw.spark_minmax,
                                    selected: rw.spark_selected,
                                    on_select: |i| {
                                        crate::Msg::Demo(crate::DemoMsg::Rw(
                                            crate::RwMsg::SparkPoint(i),
                                        ))
                                    },
                                ),
                                Column(
                                    items_center,
                                    gap: theme.space.xs,
                                    children: [
                                        Row(
                                            wrap,
                                            items_center,
                                            justify_center,
                                            gap: theme.space.xs,
                                            children: [
                                                for (lbl, v, idx) in variants {
                                                    Button(
                                                        lbl,
                                                        variant: if rw.spark_variant == v {
                                                            ButtonVariant::Primary
                                                        } else {
                                                            ButtonVariant::Outline
                                                        },
                                                        size: ButtonSize::Sm,
                                                        on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                                            crate::RwMsg::SparkVariant(idx),
                                                        )),
                                                    )
                                                }
                                                Button(
                                                    if rw.spark_baseline {
                                                        "Baseline: On"
                                                    } else {
                                                        "Baseline: Off"
                                                    },
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                                        crate::RwMsg::SparkBaseline,
                                                    )),
                                                ),
                                                Button(
                                                    if rw.spark_minmax {
                                                        "Min/Max: On"
                                                    } else {
                                                        "Min/Max: Off"
                                                    },
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                                        crate::RwMsg::SparkMinmax,
                                                    )),
                                                ),
                                            ],
                                        ),
                                        Row(
                                            wrap,
                                            items_center,
                                            justify_center,
                                            gap: theme.space.xs,
                                            children: [
                                                for (lbl, tone, idx) in tones.into_iter() {
                                                    Button(
                                                        lbl,
                                                        variant: if rw.spark_tone == tone {
                                                            ButtonVariant::Primary
                                                        } else {
                                                            ButtonVariant::Ghost
                                                        },
                                                        size: ButtonSize::Sm,
                                                        on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                                            crate::RwMsg::SparkTone(idx),
                                                        )),
                                                    )
                                                }
                                            ],
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        Text(
                            format!(
                                "Selected point #{} = {sel_val:.1}k req/s — click any point to inspect.",
                                sel_idx + 1
                            ),
                            color: c.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            )
        }

        ComponentId::ShortcutInput => {
            let key_refs: Vec<&str> = rw.shortcut_keys.iter().map(String::as_str).collect();
            let conflict = if key_refs == ["⌘", "K"] {
                Some("Conflicts with global Command Palette (⌘ + K)")
            } else {
                None
            };

            let presets = [
                "⌘ + Shift + P",
                "⌘ + K (Conflict)",
                "Ctrl + Alt + R",
                "Shift + Space",
            ];

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.md,
                    children: [
                        ShortcutInput(
                            &key_refs,
                            label: "Quick Action Palette",
                            hint: "Click the field and press any key, or choose a preset below.",
                            conflict: conflict,
                            recording: rw.shortcut_recording,
                            width: 380.0,
                            on_toggle_record: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::ShortcutRecord)),
                            on_clear: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::ShortcutClear)),
                            on_reset: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::ShortcutReset)),
                        ),
                        Row(
                            wrap,
                            items_center,
                            justify_center,
                            gap: theme.space.xs,
                            children: [
                                for (i, &lbl) in presets.iter().enumerate() {
                                    Button(
                                        lbl,
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Rw(
                                            crate::RwMsg::ShortcutPreset(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                    ],
                )
            )
        }

        ComponentId::SpotlightTour => {
            let steps = [
                TourStep::new(
                    "Instant GPU Theme Switching",
                    "Toggle Dark, Light, or custom token palettes in a single frame with zero layout thrash.",
                )
                .target_label("Theme Studio")
                .icon(IconKind::Sparkles)
                .badge("Step 1"),
                TourStep::new(
                    "Keyboard-First Navigation",
                    "Use Tab, Arrow keys, and Cmd+K anywhere to jump across all 147 GPU components.",
                )
                .target_label("Command Bar")
                .icon(IconKind::Keyboard)
                .badge("Pro Tip"),
                TourStep::new(
                    "Composable ui! Macro DSL",
                    "Every widget implements UiMount so you can mix declarative trees with Rust builders.",
                )
                .target_label("Code Tab")
                .icon(IconKind::Code)
                .badge("DSL"),
                TourStep::new(
                    "Native & WebAssembly Parity",
                    "Compile the exact same Rust UI code to Metal, Vulkan, DX12, WebGPU, and WebGL2.",
                )
                .target_label("Build Target")
                .icon(IconKind::Rocket)
                .badge("Ready"),
            ];

            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.xs,
                    children: [
                        SpotlightTour(
                            &steps,
                            current: rw.tour_step,
                            completed: rw.tour_completed,
                            width: 420.0,
                            on_nav: (
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TourPrev)),
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TourNext)),
                                crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TourSkip)),
                            ),
                            on_step: |i| crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TourStep(i))),
                            on_restart: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::TourRestart)),
                        ),
                        Text(
                            "Use Next / Back, click progress dots, or press Left / Right arrows.",
                            color: c.text_muted,
                            size: theme.type_scale.caption,
                            weight: Medium,
                        ),
                    ],
                )
            )
        }

        ComponentId::CodeDiff => ui!(arena, theme =>
            Column(
                w_full,
                max_w: 680.0,
                gap: theme.space.sm,
                children: [
                    CodeDiff(
                        DIFF_DEMO_BEFORE,
                        DIFF_DEMO_AFTER,
                        file_path: "src/glass_card.rs",
                        mode: rw.diff_mode,
                        show_line_numbers: rw.diff_line_nums,
                        on_mode_actions: (
                            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::DiffUnified)),
                            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::DiffSplit)),
                        ),
                        on_copy_patch: (
                            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::DiffCopy)),
                            rw.diff_copied,
                        ),
                    ),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                "Switch between Unified and Split views, toggle line gutters, or export the git patch.",
                                color: c.text_muted,
                                size: theme.type_scale.caption,
                            ),
                            Button(
                                if rw.diff_line_nums { "Hide Gutters" } else { "Show Gutters" },
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::DiffNums)),
                            ),
                        ],
                    ),
                ],
            )
        ),

        ComponentId::JsonTree => super::rich_widgets_view_more::json_tree_preview(arena, theme, rw),
        ComponentId::NavLinks => super::rich_widgets_view_more::nav_links_preview(arena, theme),
        _ => return None,
    };

    Some(node)
}
