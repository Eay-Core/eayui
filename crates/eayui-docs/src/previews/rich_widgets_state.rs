//! Interactive preview state & handlers for the 6 rich workspace/data components.

use crate::DocsApp;
use eayui_components::{
    SparklineTone, SparklineVariant, rotary_value_from_drag,
};
use eayui_core::ActionId;

// Dedicated non-overlapping action ID range: 15_000..15_200
pub(crate) const ACT_RW_TRANSFER_TOGGLE_BASE: ActionId = 15_000; // +0..8
pub(crate) const ACT_RW_TRANSFER_RIGHT: ActionId = 15_010;
pub(crate) const ACT_RW_TRANSFER_LEFT: ActionId = 15_011;
pub(crate) const ACT_RW_TRANSFER_ALL_RIGHT: ActionId = 15_012;
pub(crate) const ACT_RW_TRANSFER_ALL_LEFT: ActionId = 15_013;
pub(crate) const ACT_RW_TRANSFER_ALL_SRC: ActionId = 15_014;
pub(crate) const ACT_RW_TRANSFER_ALL_DST: ActionId = 15_015;
pub(crate) const ACT_RW_TRANSFER_RESET: ActionId = 15_016;

pub(crate) const ACT_RW_FILTER_TOGGLE_BASE: ActionId = 15_020; // +0..8
pub(crate) const ACT_RW_FILTER_REMOVE_BASE: ActionId = 15_030; // +0..8
pub(crate) const ACT_RW_FILTER_PRESET_BASE: ActionId = 15_040; // +0..4
pub(crate) const ACT_RW_FILTER_ADD: ActionId = 15_045;
pub(crate) const ACT_RW_FILTER_CLEAR: ActionId = 15_046;

pub(crate) const ACT_RW_KNOB_GAIN_DRAG: ActionId = 15_050;
pub(crate) const ACT_RW_KNOB_GAIN_CLICK: ActionId = 15_051;
pub(crate) const ACT_RW_KNOB_FREQ_DRAG: ActionId = 15_052;
pub(crate) const ACT_RW_KNOB_FREQ_CLICK: ActionId = 15_053;
pub(crate) const ACT_RW_KNOB_MIX_DRAG: ActionId = 15_054;
pub(crate) const ACT_RW_KNOB_MIX_CLICK: ActionId = 15_055;
pub(crate) const ACT_RW_KNOB_RESET: ActionId = 15_056;

pub(crate) const ACT_RW_SPARK_VARIANT_BASE: ActionId = 15_060; // +0..3
pub(crate) const ACT_RW_SPARK_TONE_BASE: ActionId = 15_065; // +0..4
pub(crate) const ACT_RW_SPARK_BASELINE: ActionId = 15_070;
pub(crate) const ACT_RW_SPARK_MINMAX: ActionId = 15_071;
pub(crate) const ACT_RW_SPARK_POINT_BASE: ActionId = 15_080; // +0..16

pub(crate) const ACT_RW_SHORTCUT_RECORD: ActionId = 15_100;
pub(crate) const ACT_RW_SHORTCUT_CLEAR: ActionId = 15_101;
pub(crate) const ACT_RW_SHORTCUT_RESET: ActionId = 15_102;
pub(crate) const ACT_RW_SHORTCUT_PRESET_BASE: ActionId = 15_105; // +0..4

pub(crate) const ACT_RW_TOUR_PREV: ActionId = 15_120;
pub(crate) const ACT_RW_TOUR_NEXT: ActionId = 15_121;
pub(crate) const ACT_RW_TOUR_SKIP: ActionId = 15_122;
pub(crate) const ACT_RW_TOUR_RESTART: ActionId = 15_123;
pub(crate) const ACT_RW_TOUR_STEP_BASE: ActionId = 15_125; // +0..6

/// Static dataset for the live `TransferList` preview.
pub(crate) const TRANSFER_LABELS: [(&str, &str); 6] = [
    ("Read telemetry", "read"),
    ("Write deployments", "write"),
    ("Manage billing", "admin"),
    ("Rotate API keys", "sec"),
    ("Inspect GPU logs", "read"),
    ("Publish releases", "write"),
];

/// Pool of extra filters cycled by `+ Add filter`.
pub(crate) const EXTRA_FILTERS: [(&str, &str, &str); 4] = [
    ("region", "is", "ap-southeast"),
    ("latency", ">=", "120ms"),
    ("tier", "is", "enterprise"),
    ("errors", ">", "0"),
];

/// Interactive demo state for `TransferList`, `FilterBar`, `RotaryKnob`, `Sparkline`,
/// `ShortcutInput`, and `SpotlightTour`.
pub(crate) struct RichWidgetsDemoState {
    // TransferList
    pub transfer_in_target: [bool; 6],
    pub transfer_selected: [bool; 6],
    // FilterBar
    pub filters: Vec<(String, String, String, bool)>,
    pub filter_preset: Option<usize>,
    pub filter_add_cursor: usize,
    // RotaryKnob
    pub knob_gain: f32,
    pub knob_freq: f32,
    pub knob_mix: f32,
    // Sparkline
    pub spark_variant: SparklineVariant,
    pub spark_tone: SparklineTone,
    pub spark_baseline: bool,
    pub spark_minmax: bool,
    pub spark_selected: Option<usize>,
    // ShortcutInput
    pub shortcut_keys: Vec<String>,
    pub shortcut_recording: bool,
    // SpotlightTour
    pub tour_step: usize,
    pub tour_completed: bool,
}

impl Default for RichWidgetsDemoState {
    fn default() -> Self {
        Self {
            transfer_in_target: [true, false, false, false, true, false],
            transfer_selected: [false, true, false, false, false, false],
            filters: vec![
                ("env".into(), "is".into(), "production".into(), true),
                ("status".into(), "!=".into(), "archived".into(), true),
                ("owner".into(), "is".into(), "core-gpu".into(), true),
            ],
            filter_preset: Some(0),
            filter_add_cursor: 0,
            knob_gain: 72.0,
            knob_freq: 640.0,
            knob_mix: 45.0,
            spark_variant: SparklineVariant::Area,
            spark_tone: SparklineTone::Accent,
            spark_baseline: true,
            spark_minmax: true,
            spark_selected: Some(8),
            shortcut_keys: vec!["⌘".into(), "Shift".into(), "P".into()],
            shortcut_recording: false,
            tour_step: 0,
            tour_completed: false,
        }
    }
}

impl DocsApp {
    /// Handles clicks for all 6 rich workspace & data component demos.
    pub(crate) fn handle_rich_widgets_action(&mut self, action_id: ActionId) -> bool {
        let rw = &mut self.preview.rich_widgets;
        match action_id {
            // TransferList
            id if (ACT_RW_TRANSFER_TOGGLE_BASE..ACT_RW_TRANSFER_TOGGLE_BASE + 6).contains(&id) => {
                let idx = (id - ACT_RW_TRANSFER_TOGGLE_BASE) as usize;
                rw.transfer_selected[idx] = !rw.transfer_selected[idx];
            }
            ACT_RW_TRANSFER_RIGHT => {
                for i in 0..6 {
                    if !rw.transfer_in_target[i] && rw.transfer_selected[i] {
                        rw.transfer_in_target[i] = true;
                        rw.transfer_selected[i] = false;
                    }
                }
            }
            ACT_RW_TRANSFER_LEFT => {
                for i in 0..6 {
                    if rw.transfer_in_target[i] && rw.transfer_selected[i] {
                        rw.transfer_in_target[i] = false;
                        rw.transfer_selected[i] = false;
                    }
                }
            }
            ACT_RW_TRANSFER_ALL_RIGHT => {
                rw.transfer_in_target = [true; 6];
                rw.transfer_selected = [false; 6];
            }
            ACT_RW_TRANSFER_ALL_LEFT => {
                rw.transfer_in_target = [false; 6];
                rw.transfer_selected = [false; 6];
            }
            ACT_RW_TRANSFER_ALL_SRC => {
                let all_sel = (0..6)
                    .filter(|&i| !rw.transfer_in_target[i])
                    .all(|i| rw.transfer_selected[i]);
                for i in 0..6 {
                    if !rw.transfer_in_target[i] {
                        rw.transfer_selected[i] = !all_sel;
                    }
                }
            }
            ACT_RW_TRANSFER_ALL_DST => {
                let all_sel = (0..6)
                    .filter(|&i| rw.transfer_in_target[i])
                    .all(|i| rw.transfer_selected[i]);
                for i in 0..6 {
                    if rw.transfer_in_target[i] {
                        rw.transfer_selected[i] = !all_sel;
                    }
                }
            }
            ACT_RW_TRANSFER_RESET => {
                rw.transfer_in_target = [true, false, false, false, true, false];
                rw.transfer_selected = [false, true, false, false, false, false];
            }

            // FilterBar
            id if (ACT_RW_FILTER_TOGGLE_BASE..ACT_RW_FILTER_TOGGLE_BASE + 8).contains(&id) => {
                let idx = (id - ACT_RW_FILTER_TOGGLE_BASE) as usize;
                if let Some(f) = rw.filters.get_mut(idx) {
                    f.3 = !f.3;
                    rw.filter_preset = None;
                }
            }
            id if (ACT_RW_FILTER_REMOVE_BASE..ACT_RW_FILTER_REMOVE_BASE + 8).contains(&id) => {
                let idx = (id - ACT_RW_FILTER_REMOVE_BASE) as usize;
                if idx < rw.filters.len() {
                    rw.filters.remove(idx);
                    rw.filter_preset = None;
                }
            }
            id if (ACT_RW_FILTER_PRESET_BASE..ACT_RW_FILTER_PRESET_BASE + 3).contains(&id) => {
                let p = (id - ACT_RW_FILTER_PRESET_BASE) as usize;
                rw.filter_preset = Some(p);
                rw.filters = match p {
                    0 => vec![
                        ("env".into(), "is".into(), "production".into(), true),
                        ("status".into(), "!=".into(), "archived".into(), true),
                        ("owner".into(), "is".into(), "core-gpu".into(), true),
                    ],
                    1 => vec![
                        ("latency".into(), ">=".into(), "120ms".into(), true),
                        ("region".into(), "is".into(), "ap-southeast".into(), true),
                    ],
                    _ => vec![
                        ("health".into(), "is".into(), "99.9%".into(), true),
                        ("errors".into(), "=".into(), "0".into(), true),
                    ],
                };
            }
            ACT_RW_FILTER_ADD => {
                if rw.filters.len() < 7 {
                    let (f, op, v) = EXTRA_FILTERS[rw.filter_add_cursor % EXTRA_FILTERS.len()];
                    rw.filter_add_cursor = rw.filter_add_cursor.wrapping_add(1);
                    rw.filters.push((f.into(), op.into(), v.into(), true));
                    rw.filter_preset = None;
                }
            }
            ACT_RW_FILTER_CLEAR => {
                rw.filters.clear();
                rw.filter_preset = None;
            }

            // RotaryKnob
            ACT_RW_KNOB_GAIN_CLICK => {
                rw.knob_gain = if rw.knob_gain >= 95.0 {
                    15.0
                } else {
                    (rw.knob_gain + 10.0).min(100.0)
                };
            }
            ACT_RW_KNOB_FREQ_CLICK => {
                rw.knob_freq = if rw.knob_freq >= 1800.0 {
                    220.0
                } else {
                    (rw.knob_freq + 200.0).min(2000.0)
                };
            }
            ACT_RW_KNOB_MIX_CLICK => {
                rw.knob_mix = if rw.knob_mix >= 95.0 {
                    0.0
                } else {
                    (rw.knob_mix + 15.0).min(100.0)
                };
            }
            ACT_RW_KNOB_RESET => {
                rw.knob_gain = 72.0;
                rw.knob_freq = 640.0;
                rw.knob_mix = 45.0;
            }

            // Sparkline
            id if (ACT_RW_SPARK_VARIANT_BASE..ACT_RW_SPARK_VARIANT_BASE + 3).contains(&id) => {
                rw.spark_variant = match id - ACT_RW_SPARK_VARIANT_BASE {
                    1 => SparklineVariant::Line,
                    2 => SparklineVariant::Bars,
                    _ => SparklineVariant::Area,
                };
            }
            id if (ACT_RW_SPARK_TONE_BASE..ACT_RW_SPARK_TONE_BASE + 4).contains(&id) => {
                rw.spark_tone = match id - ACT_RW_SPARK_TONE_BASE {
                    1 => SparklineTone::Success,
                    2 => SparklineTone::Warning,
                    3 => SparklineTone::Danger,
                    _ => SparklineTone::Accent,
                };
            }
            ACT_RW_SPARK_BASELINE => {
                rw.spark_baseline = !rw.spark_baseline;
            }
            ACT_RW_SPARK_MINMAX => {
                rw.spark_minmax = !rw.spark_minmax;
            }
            id if (ACT_RW_SPARK_POINT_BASE..ACT_RW_SPARK_POINT_BASE + 12).contains(&id) => {
                rw.spark_selected = Some((id - ACT_RW_SPARK_POINT_BASE) as usize);
            }

            // ShortcutInput
            ACT_RW_SHORTCUT_RECORD => {
                rw.shortcut_recording = !rw.shortcut_recording;
            }
            ACT_RW_SHORTCUT_CLEAR => {
                rw.shortcut_keys.clear();
                rw.shortcut_recording = false;
            }
            ACT_RW_SHORTCUT_RESET => {
                rw.shortcut_keys = vec!["⌘".into(), "Shift".into(), "P".into()];
                rw.shortcut_recording = false;
            }
            id if (ACT_RW_SHORTCUT_PRESET_BASE..ACT_RW_SHORTCUT_PRESET_BASE + 4).contains(&id) => {
                rw.shortcut_recording = false;
                rw.shortcut_keys = match id - ACT_RW_SHORTCUT_PRESET_BASE {
                    0 => vec!["⌘".into(), "Shift".into(), "P".into()],
                    1 => vec!["⌘".into(), "K".into()],
                    2 => vec!["Ctrl".into(), "Alt".into(), "R".into()],
                    _ => vec!["Shift".into(), "Space".into()],
                };
            }

            // SpotlightTour
            ACT_RW_TOUR_PREV => {
                rw.tour_step = rw.tour_step.saturating_sub(1);
                rw.tour_completed = false;
            }
            ACT_RW_TOUR_NEXT => {
                if rw.tour_step + 1 >= 4 {
                    rw.tour_completed = true;
                } else {
                    rw.tour_step += 1;
                }
            }
            ACT_RW_TOUR_SKIP => {
                rw.tour_completed = true;
            }
            ACT_RW_TOUR_RESTART => {
                rw.tour_step = 0;
                rw.tour_completed = false;
            }
            id if (ACT_RW_TOUR_STEP_BASE..ACT_RW_TOUR_STEP_BASE + 4).contains(&id) => {
                rw.tour_step = (id - ACT_RW_TOUR_STEP_BASE) as usize;
                rw.tour_completed = false;
            }

            _ => return false,
        }
        true
    }

    /// Handles continuous drag scrubbing for the `RotaryKnob` live preview dials.
    pub(crate) fn handle_rich_widgets_drag(
        &mut self,
        action_id: ActionId,
        ratio_x: f32,
        ratio_y: f32,
    ) -> bool {
        let rw = &mut self.preview.rich_widgets;
        match action_id {
            ACT_RW_KNOB_GAIN_DRAG => {
                rw.knob_gain = rotary_value_from_drag(ratio_x, ratio_y, 0.0, 100.0, Some(1.0));
                true
            }
            ACT_RW_KNOB_FREQ_DRAG => {
                rw.knob_freq = rotary_value_from_drag(ratio_x, ratio_y, 20.0, 2000.0, Some(10.0));
                true
            }
            ACT_RW_KNOB_MIX_DRAG => {
                rw.knob_mix = rotary_value_from_drag(ratio_x, ratio_y, 0.0, 100.0, Some(1.0));
                true
            }
            _ => false,
        }
    }

    /// Captures a typed character into `ShortcutInput` when recording mode is active.
    pub(crate) fn handle_rich_widgets_text_input(&mut self, text_str: &str) -> bool {
        let rw = &mut self.preview.rich_widgets;
        if !rw.shortcut_recording {
            return false;
        }
        if let Some(ch) = text_str.chars().find(|c| !c.is_control()) {
            let key = if ch == ' ' {
                "Space".to_string()
            } else {
                ch.to_uppercase().to_string()
            };
            rw.shortcut_keys = vec!["⌘".into(), "Shift".into(), key];
            rw.shortcut_recording = false;
            return true;
        }
        false
    }
}
