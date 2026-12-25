//! Measures the stages of a frame for [`super::FrameStats`].

use super::{FrameStats, InspectSnapshot};
use crate::element::UiArena;
use crate::renderer::FrameDrawList;
use crate::text::TextEngine;
use std::collections::VecDeque;

/// Frame gaps the rate is averaged over.
const FPS_WINDOW: usize = 60;
/// A longer gap means the app was idle, not slow.
const IDLE_GAP_SECS: f32 = 0.25;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn now_ms() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(std::time::Instant::now);
    start.elapsed().as_secs_f64() * 1000.0
}

#[cfg(target_arch = "wasm32")]
pub(super) fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// Per-window stopwatch. The runner calls the methods in the order they are declared.
#[derive(Default)]
pub(crate) struct FrameRecorder {
    mark: f64,
    gaps: VecDeque<f32>,
    stats: FrameStats,
}

impl FrameRecorder {
    fn lap(&mut self) -> f32 {
        let now = now_ms();
        (now - std::mem::replace(&mut self.mark, now)) as f32
    }

    /// Starts a frame drawn `elapsed` seconds after the last one.
    pub(crate) fn begin(&mut self, elapsed: f32) {
        self.record_gap(elapsed);
        self.stats.view_ms = 0.0;
        self.mark = now_ms();
    }

    pub(super) fn record_gap(&mut self, elapsed: f32) {
        if elapsed > IDLE_GAP_SECS {
            self.gaps.clear();
        } else if elapsed > 0.0 {
            if self.gaps.len() == FPS_WINDOW {
                self.gaps.pop_front();
            }
            self.gaps.push_back(elapsed);
        }
        let total: f32 = self.gaps.iter().sum();
        self.stats.fps = if total > 0.0 {
            self.gaps.len() as f32 / total
        } else {
            0.0
        };
    }

    /// `view` returned. Not called when the frame reuses the last tree.
    pub(crate) fn view_done(&mut self) {
        self.stats.view_ms = self.lap();
    }

    /// Node positions are known.
    pub(crate) fn layout_done(&mut self, reused: bool) {
        self.stats.reused_layout = reused;
        self.stats.layout_ms = self.lap();
    }

    /// The draw list is complete: stores the snapshot on `arena`. The time this takes is not
    /// part of the frame's numbers.
    pub(crate) fn emit_done(
        &mut self,
        arena: &mut UiArena,
        list: &FrameDrawList,
        text: &TextEngine,
    ) {
        self.stats.emit_ms = self.lap();
        self.stats.nodes = arena.nodes.len();
        self.stats.rects = list.rects.len();
        self.stats.glyphs = list.glyphs.len();
        self.stats.images = list.images.len();
        self.stats.commands = list.commands.len();
        self.stats.scissor_batches = list.rect_batches.len() + list.glyph_batches.len();
        (self.stats.shape_hits, self.stats.shape_misses) = text.shape_lookups;
        self.sum();
        arena.log_focus();
        let mut snapshot = InspectSnapshot::capture(arena);
        snapshot.stats = self.stats;
        arena.inspect = Some(Box::new(snapshot));
        self.mark = now_ms();
    }

    /// Leaves out the time since [`Self::emit_done`], spent on the developer overlay.
    pub(crate) fn skip_overlay(&mut self) {
        self.mark = now_ms();
    }

    /// The GPU has the frame.
    pub(crate) fn submitted(&mut self, arena: &mut UiArena) {
        self.stats.gpu_submit_ms = self.lap();
        self.sum();
        if let Some(snapshot) = arena.inspect.as_mut() {
            snapshot.stats = self.stats;
        }
    }

    fn sum(&mut self) {
        let s = &mut self.stats;
        s.total_ms = s.view_ms + s.layout_ms + s.emit_ms + s.gpu_submit_ms;
    }
}
