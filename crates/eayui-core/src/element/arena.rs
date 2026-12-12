use super::{
    ActionId, ImageRegistry, NodeId, PointerTracker, Rect, ScrollId, UiNode, div, step_spring,
};
use std::collections::HashMap;

/// Flat per-frame arena storing all [`UiNode`]s, z-sorted paint order, and persistent scroll state.
pub struct UiArena {
    /// Allocated UI nodes for the current frame.
    pub nodes: Vec<UiNode>,
    /// Z-sorted node indices populated by [`crate::layout::compute_layout`].
    pub paint_order: Vec<NodeId>,
    /// Currently hovered [`ActionId`], if any.
    pub hovered_action: Option<ActionId>,
    /// Currently hovered [`NodeId`], if any (ensures only the exact node under the cursor highlights).
    pub hovered_node: Option<NodeId>,
    /// Currently pointer-pressed [`ActionId`], if any (tactile active state).
    pub active_action: Option<ActionId>,
    /// Currently pointer-pressed [`NodeId`], if any.
    pub active_node: Option<NodeId>,
    /// Smooth hover animation progress (`0.0..=1.0`) per [`ActionId`].
    pub hover_progress: HashMap<ActionId, f32>,
    /// Smooth hover animation progress (`0.0..=1.0`) per [`NodeId`].
    pub node_hover_progress: HashMap<NodeId, f32>,
    /// Smoothly interpolated scalar values keyed by an application/component ID.
    pub animated_values: HashMap<u64, (f32, f32)>,
    /// Critically-damped spring state `(current, velocity, target)` keyed by an ID.
    pub spring_values: HashMap<u64, (f32, f32, f32)>,
    /// Measured natural content heights (logical px) keyed by `measure_key`.
    pub measured_heights: HashMap<u64, f32>,
    /// Measured unscrolled Y offsets (logical px) inside the nearest scroll container, keyed by `anchor_key`.
    pub anchor_positions: HashMap<u64, f32>,
    /// Start timestamps (in `elapsed_secs`) for timed entrance/stagger animations.
    pub stagger_starts: HashMap<u64, f32>,
    /// Elapsed animation clock in seconds (used for shimmer / pulse effects).
    pub elapsed_secs: f32,
    /// Set by components that request continuous ambient animation (e.g. `Skeleton` shimmer).
    pub wants_continuous_frame: bool,
    /// Current logical viewport width in pixels (populated each frame before `view`).
    pub viewport_width: f32,
    /// Current logical viewport height in pixels (populated each frame before `view`).
    pub viewport_height: f32,
    /// Persistent target vertical scroll offsets keyed by [`ScrollId`].
    pub scroll_offsets: HashMap<ScrollId, f32>,
    /// Smoothly damped visual scroll offsets keyed by [`ScrollId`].
    pub visual_scroll_offsets: HashMap<ScrollId, f32>,
    /// Currently hovered vertical scrollbar [`ScrollId`], if any.
    pub hovered_scrollbar: Option<ScrollId>,
    /// Currently dragged vertical scrollbar [`ScrollId`], if any.
    pub active_scrollbar: Option<ScrollId>,
    /// Continuous pointer coordinates and tracked hover regions (used by interactive charts).
    pub pointer: PointerTracker,
    /// Global toggle controlling whether interactive chart hover tooltips are enabled.
    pub chart_tooltips_enabled: bool,
    /// Persistent GPU-synced image registry for [`crate::DecorationImage`] textures.
    pub images: ImageRegistry,
}

impl Default for UiArena {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            paint_order: Vec::new(),
            hovered_action: None,
            hovered_node: None,
            active_action: None,
            active_node: None,
            hover_progress: HashMap::new(),
            node_hover_progress: HashMap::new(),
            animated_values: HashMap::new(),
            spring_values: HashMap::new(),
            measured_heights: HashMap::new(),
            anchor_positions: HashMap::new(),
            stagger_starts: HashMap::new(),
            elapsed_secs: 0.0,
            wants_continuous_frame: false,
            viewport_width: 1280.0,
            viewport_height: 800.0,
            scroll_offsets: HashMap::new(),
            visual_scroll_offsets: HashMap::new(),
            hovered_scrollbar: None,
            active_scrollbar: None,
            pointer: PointerTracker::default(),
            chart_tooltips_enabled: true,
            images: ImageRegistry::default(),
        }
    }
}

impl UiArena {
    /// Clears per-frame nodes and paint order while preserving `scroll_offsets`.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.paint_order.clear();
        self.wants_continuous_frame = false;
        self.pointer.begin_frame();
    }

    /// Allocates `node` in the arena and returns its [`NodeId`].
    pub fn alloc(&mut self, node: UiNode) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        id
    }

    /// Returns `true` if `action_id` is currently hovered by the pointer.
    pub fn is_hovered(&self, action_id: ActionId) -> bool {
        self.hovered_action == Some(action_id)
    }

    /// Returns the smoothed hover factor (`0.0..=1.0`) for `node_id`.
    pub fn node_hover_factor(&self, node_id: NodeId) -> f32 {
        if let Some(&t) = self.node_hover_progress.get(&node_id) {
            t.clamp(0.0, 1.0)
        } else if self.hovered_node == Some(node_id) {
            1.0
        } else {
            0.0
        }
    }

    /// Returns the smoothed hover factor (`0.0..=1.0`) for `action_id`.
    pub fn hover_factor(&self, action_id: ActionId) -> f32 {
        if let Some(&t) = self.hover_progress.get(&action_id) {
            t.clamp(0.0, 1.0)
        } else if self.hovered_action == Some(action_id) {
            1.0
        } else {
            0.0
        }
    }

    /// Registers or updates a smoothly animated scalar value keyed by `key`.
    ///
    /// Returns the current interpolated value; on the first call for `key` it
    /// initializes immediately to `target` without a startup jump.
    pub fn animate_value(&mut self, key: u64, target: f32) -> f32 {
        let entry = self.animated_values.entry(key).or_insert((target, target));
        entry.1 = target;
        entry.0
    }

    /// Registers or updates a spawn-animated scalar value keyed by `key`.
    ///
    /// Unlike [`Self::animate_value`], the first call for `key` starts at
    /// `initial` and smoothly animates toward `target` (ideal for chart/card
    /// spawn entrance transitions).
    pub fn animate_from(&mut self, key: u64, initial: f32, target: f32) -> f32 {
        let entry = self.animated_values.entry(key).or_insert((initial, target));
        entry.1 = target;
        entry.0
    }

    /// Registers or updates a critically-damped spring scalar value keyed by `key`.
    ///
    /// Returns the current spring position; on the first call for `key` it
    /// initializes immediately to `target` with zero velocity to avoid a startup jump.
    pub fn animate_spring(&mut self, key: u64, target: f32) -> f32 {
        let entry = self
            .spring_values
            .entry(key)
            .or_insert((target, 0.0, target));
        entry.2 = target;
        entry.0
    }

    /// Wraps `build_content` inside a smoothly spring-animated collapsible container.
    ///
    /// Returns `None` when fully collapsed (`!open` and settled near `0.0`) so no
    /// hidden nodes are allocated. While expanding or collapsing, animates
    /// container height (measured automatically by layout), opacity, and a gentle
    /// vertical reveal slide.
    pub fn collapsible_box(
        &mut self,
        key: u64,
        open: bool,
        build_content: impl FnOnce(&mut UiArena) -> NodeId,
    ) -> Option<NodeId> {
        let progress = self.animate_spring(key, if open { 1.0 } else { 0.0 });
        if !open && progress <= 0.005 {
            return None;
        }
        let content = build_content(self);
        if open && progress >= 0.995 {
            return Some(
                div()
                    .col()
                    .w_full()
                    .measure_height(key)
                    .child(content)
                    .build(self),
            );
        }
        let measured = self.measured_heights.get(&key).copied();
        let max_h = measured.map(|h| (h * progress).max(0.0)).unwrap_or(0.0);
        let alpha = if measured.is_some() {
            progress.clamp(0.0, 1.0).powf(0.75)
        } else {
            0.0
        };
        let slide_y = (1.0 - progress.clamp(0.0, 1.0)) * -6.0;
        Some(
            div()
                .col()
                .w_full()
                .clip()
                .max_h(max_h)
                .measure_height(key)
                .opacity(alpha)
                .translate(0.0, slide_y)
                .child(content)
                .build(self),
        )
    }

    /// Registers or updates a timed cubic-ease-out entrance animation keyed by `key`.
    ///
    /// On the first call for `key`, records the current `elapsed_secs` as the start
    /// timestamp, waits `delay_secs`, then eases smoothly from `0.0 -> 1.0` over
    /// `duration_secs` while requesting continuous frames.
    pub fn animate_stagger(&mut self, key: u64, delay_secs: f32, duration_secs: f32) -> f32 {
        let start = *self.stagger_starts.entry(key).or_insert(self.elapsed_secs);
        let elapsed = (self.elapsed_secs - start - delay_secs.max(0.0)).max(0.0);
        let dur = duration_secs.max(0.01);
        let linear = (elapsed / dur).clamp(0.0, 1.0);
        if linear < 1.0 {
            self.wants_continuous_frame = true;
        }
        // Smooth cubic ease-out curve.
        1.0 - (1.0 - linear).powi(3)
    }

    /// Resets any timed stagger animation whose key matches `predicate` so it replays.
    pub fn reset_stagger_animations(&mut self, mut predicate: impl FnMut(u64) -> bool) {
        self.stagger_starts.retain(|&k, _| !predicate(k));
    }

    /// Advances smooth hover, spring scalar, and inertial scroll transitions over `dt` seconds.
    ///
    /// Returns `true` while any transition is still animating so the
    /// window loop can schedule another frame.
    pub fn step_animations(&mut self, dt_secs: f32) -> bool {
        let dt = dt_secs.clamp(0.001, 0.05);
        let hover_step = (dt * 9.5).clamp(0.04, 1.0);
        let smooth_alpha = 1.0 - (-18.0 * dt).exp();
        self.elapsed_secs += dt;
        if let Some(hovered) = self.hovered_action {
            self.hover_progress.entry(hovered).or_insert(0.0);
        }
        if let Some(hovered_n) = self.hovered_node {
            self.node_hover_progress.entry(hovered_n).or_insert(0.0);
        }
        let mut animating = false;
        self.hover_progress.retain(|&action, progress| {
            let target = if self.hovered_action == Some(action) {
                1.0
            } else {
                0.0
            };
            let diff = target - *progress;
            if diff.abs() <= hover_step {
                *progress = target;
            } else {
                *progress += diff.signum() * hover_step;
                animating = true;
            }
            *progress > 0.0 || self.hovered_action == Some(action)
        });
        self.node_hover_progress.retain(|&nid, progress| {
            let target = if self.hovered_node == Some(nid) {
                1.0
            } else {
                0.0
            };
            let diff = target - *progress;
            if diff.abs() <= hover_step {
                *progress = target;
            } else {
                *progress += diff.signum() * hover_step;
                animating = true;
            }
            *progress > 0.0 || self.hovered_node == Some(nid)
        });
        for (current, target) in self.animated_values.values_mut() {
            let diff = *target - *current;
            if diff.abs() <= 0.004 {
                *current = *target;
            } else {
                *current += diff * smooth_alpha;
                animating = true;
            }
        }
        let spring_substeps = if dt > 0.012 { 2 } else { 1 };
        let sub_dt = dt / spring_substeps as f32;
        for (current, velocity, target) in self.spring_values.values_mut() {
            if (*target - *current).abs() <= 0.0015 && velocity.abs() <= 0.005 {
                *current = *target;
                *velocity = 0.0;
                continue;
            }
            for _ in 0..spring_substeps {
                let (next_val, next_vel) =
                    step_spring(*current, *velocity, *target, 210.0, 29.0, sub_dt);
                *current = next_val;
                *velocity = next_vel;
            }
            if (*target - *current).abs() <= 0.0015 && velocity.abs() <= 0.005 {
                *current = *target;
                *velocity = 0.0;
            } else {
                animating = true;
            }
        }
        for (&scroll_id, &target) in &self.scroll_offsets {
            let current = self
                .visual_scroll_offsets
                .entry(scroll_id)
                .or_insert(target);
            let diff = target - *current;
            if diff.abs() <= 0.35 {
                *current = target;
            } else {
                *current += diff * smooth_alpha;
                animating = true;
            }
        }
        animating
    }

    /// Returns the smoothly damped visual vertical scroll offset for `scroll_id`.
    pub fn visual_scroll_offset(&self, scroll_id: ScrollId) -> f32 {
        self.visual_scroll_offsets
            .get(&scroll_id)
            .copied()
            .unwrap_or_else(|| self.scroll_offset(scroll_id))
    }

    /// Returns the stored vertical scroll offset for `scroll_id` (default `0.0`).
    pub fn scroll_offset(&self, scroll_id: ScrollId) -> f32 {
        self.scroll_offsets.get(&scroll_id).copied().unwrap_or(0.0)
    }

    /// Sets the vertical scroll offset for `scroll_id`, clamped to `>= 0.0`.
    pub fn set_scroll_offset(&mut self, scroll_id: ScrollId, offset: f32) {
        self.scroll_offsets.insert(scroll_id, offset.max(0.0));
    }

    /// Smoothly scrolls `scroll_id` so the section tagged with `anchor_key` sits near the top.
    pub fn scroll_to_anchor(&mut self, scroll_id: ScrollId, anchor_key: u64) -> bool {
        if let Some(&y) = self.anchor_positions.get(&anchor_key) {
            self.set_scroll_offset(scroll_id, (y - 20.0).max(0.0));
            true
        } else {
            false
        }
    }

    /// Returns the index in `anchor_keys` of the currently active section based on `scroll_id`.
    #[must_use]
    pub fn active_anchor(&self, scroll_id: ScrollId, anchor_keys: &[u64]) -> usize {
        if anchor_keys.is_empty() {
            return 0;
        }
        let scroll_y = self.visual_scroll_offset(scroll_id);
        let threshold = scroll_y + 72.0;
        let mut active = 0;
        for (idx, key) in anchor_keys.iter().enumerate() {
            if let Some(&y) = self.anchor_positions.get(key)
                && y <= threshold
            {
                active = idx;
            }
        }
        active
    }

    /// Computes the `(track, thumb)` logical rectangles for a vertical scrollbar inside `bounds`.
    ///
    /// Returns `None` when the container does not overflow vertically (`max_scroll_y <= 0.5`).
    #[must_use]
    pub fn scrollbar_rects(
        bounds: Rect,
        scroll_offset_y: f32,
        max_scroll_y: f32,
    ) -> Option<(Rect, Rect)> {
        if !max_scroll_y.is_finite()
            || !bounds.height.is_finite()
            || !bounds.width.is_finite()
            || max_scroll_y <= 0.5
            || bounds.height < 20.0
            || bounds.width < 16.0
        {
            return None;
        }
        let pad_y = 4.0_f32;
        let track_w = 5.0_f32;
        let track_h = (bounds.height - pad_y * 2.0).max(12.0);
        let track = Rect {
            x: bounds.x + bounds.width - track_w - 3.0,
            y: bounds.y + pad_y,
            width: track_w,
            height: track_h,
        };
        let total_content = (bounds.height + max_scroll_y).max(1.0);
        let min_thumb = track_h.min(28.0);
        let thumb_h = ((bounds.height / total_content) * track_h).clamp(min_thumb, track_h);
        let travel = (track_h - thumb_h).max(0.0);
        let ratio = (scroll_offset_y / max_scroll_y).clamp(0.0, 1.0);
        let thumb = Rect {
            x: track.x,
            y: track.y + ratio * travel,
            width: track_w,
            height: thumb_h,
        };
        Some((track, thumb))
    }

    /// Hit-tests visible vertical scrollbars under logical coordinates `(x, y)`.
    ///
    /// Returns `(scroll_id, track_rect, thumb_rect, max_scroll_y)` for the topmost match.
    pub fn hit_test_scrollbar(&self, x: f32, y: f32) -> Option<(ScrollId, Rect, Rect, f32)> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            let Some(scroll_id) = node.style.scroll_id else {
                continue;
            };
            if let Some((track, thumb)) = Self::scrollbar_rects(
                node.computed_bounds,
                node.scroll_offset_y,
                node.max_scroll_y,
            ) {
                let hit_rect = Rect {
                    x: track.x - 6.0,
                    y: track.y,
                    width: track.width + 9.0,
                    height: track.height,
                };
                if hit_rect.contains(x, y) && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
                {
                    return Some((scroll_id, track, thumb, node.max_scroll_y));
                }
            }
        }
        None
    }

    /// Applies a vertical scroll `delta_y` to the topmost scrollable container under `(x, y)`
    /// that can still scroll in that direction (chaining to outer scrollers when at bounds).
    pub fn scroll_by(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(scroll_id) = node.style.scroll_id {
                let in_bounds = node.computed_bounds.contains(x, y)
                    && node.clip_rect.is_none_or(|clip| clip.contains(x, y));
                if in_bounds && node.max_scroll_y > 0.5 {
                    let current = self.scroll_offset(scroll_id);
                    let next = (current - delta_y).clamp(0.0, node.max_scroll_y);
                    if (next - current).abs() > f32::EPSILON {
                        self.scroll_offsets.insert(scroll_id, next);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Scrolls the container under `(x, y)` or falls back to the largest scrollable container.
    pub fn scroll_page(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        if self.scroll_by(x, y, delta_y) {
            return true;
        }
        let mut best: Option<(ScrollId, f32, f32)> = None;
        for node in &self.nodes {
            if let Some(sid) = node.style.scroll_id
                && node.max_scroll_y > 0.5
            {
                let area = node.computed_bounds.width * node.computed_bounds.height;
                if best.is_none_or(|(_, _, prev_area)| area > prev_area) {
                    best = Some((sid, node.max_scroll_y, area));
                }
            }
        }
        if let Some((scroll_id, max_scroll_y, _)) = best {
            let current = self.scroll_offset(scroll_id);
            let next = (current - delta_y).clamp(0.0, max_scroll_y);
            if (next - current).abs() > f32::EPSILON {
                self.scroll_offsets.insert(scroll_id, next);
                return true;
            }
        }
        false
    }

    /// Returns the topmost draggable `(NodeId, ActionId, Rect)` under logical coordinates `(x, y)`.
    pub fn hit_test_drag(&self, x: f32, y: f32) -> Option<(NodeId, ActionId, Rect)> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(action) = node.on_drag
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some((id, action, node.computed_bounds));
            }
        }
        None
    }

    /// Returns the topmost interactive `(NodeId, Option<ActionId>)` under logical coordinates `(x, y)`.
    pub fn hit_test_node(&self, x: f32, y: f32) -> Option<(NodeId, Option<ActionId>)> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            let is_interactive = node.on_click.is_some()
                || node.on_context_menu.is_some()
                || node.on_drag.is_some()
                || node.style.hover_bg.is_some();
            if is_interactive
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some((id, node.on_click.or(node.on_drag).or(node.on_context_menu)));
            }
        }
        None
    }

    /// Returns the topmost clickable [`ActionId`] under logical coordinates `(x, y)`.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<ActionId> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(action) = node.on_click
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some(action);
            }
        }
        None
    }

    /// Returns the topmost right-clickable (`on_context_menu`) [`ActionId`] under `(x, y)`.
    pub fn hit_test_context_menu(&self, x: f32, y: f32) -> Option<ActionId> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(action) = node.on_context_menu
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some(action);
            }
        }
        None
    }
}
