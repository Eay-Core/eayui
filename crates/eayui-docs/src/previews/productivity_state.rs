//! Interactive state for the productivity-pack doc pages.

/// Values edited by the live previews (`RangeSlider`, `NumberInput`, `TimePicker`, …).
#[derive(Debug, Clone)]
pub struct ProductivityDemoState {
    /// Range slider low thumb.
    pub range_low: f32,
    /// Range slider high thumb.
    pub range_high: f32,
    /// `Some(true)` while the high thumb is the one being dragged.
    pub range_high_thumb: Option<bool>,
    /// `NumberInput` value.
    pub amount: f64,
    /// `TimePicker` hour (`0..24`).
    pub hour: u8,
    /// `TimePicker` minute (`0..60`).
    pub minute: u8,
    /// `CircularProgress` value (`0.0..=1.0`).
    pub progress: f32,
    /// `Image` phase: `0` ready, `1` loading, `2` error.
    pub image_phase: u8,
    /// Whether the `SplitButton` menu is open.
    pub split_open: bool,
    /// Selected split-menu index.
    pub split_choice: u8,
    /// `CopyButton` check state.
    pub copied: bool,
    /// `LogViewer` filter: `0` all, `1` info, `2` warn, `3` error.
    pub log_filter: u8,
    /// `NotificationCenter` first row has been read.
    pub notice_read: bool,
    /// `StatusBar` trailing status index.
    pub status_idx: u8,
}

impl Default for ProductivityDemoState {
    fn default() -> Self {
        Self {
            range_low: 20.0,
            range_high: 80.0,
            range_high_thumb: None,
            amount: 1250.0,
            hour: 15,
            minute: 30,
            progress: 0.64,
            image_phase: 0,
            split_open: false,
            split_choice: 0,
            copied: false,
            log_filter: 0,
            notice_read: false,
            status_idx: 0,
        }
    }
}
