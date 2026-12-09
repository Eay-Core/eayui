use crate::theme::Rgba;
use std::collections::HashMap;

/// Advances a critically/under-damped spring `(value, velocity)` toward `target` over `dt` seconds.
#[must_use]
pub fn step_spring(
    value: f32,
    velocity: f32,
    target: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> (f32, f32) {
    let dt = dt.clamp(0.001, 0.05);
    let force = (target - value) * stiffness;
    let accel = force - velocity * damping;
    let next_vel = velocity + accel * dt;
    let next_val = value + next_vel * dt;
    if (target - next_val).abs() < 0.002 && next_vel.abs() < 0.005 {
        (target, 0.0)
    } else {
        (next_val, next_vel)
    }
}

/// Index of a node inside [`UiArena::nodes`].
pub type NodeId = usize;
/// Application-defined action identifier dispatched on pointer click.
pub type ActionId = u64;
/// Stable identifier for persisting scroll offsets across frames.
pub type ScrollId = u64;

/// Flexbox main-axis layout direction for a container node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDir {
    /// Lay out children horizontally from left to right.
    Row,
    /// Lay out children vertically from top to bottom.
    Column,
}

/// Cross-axis alignment (`align-items`) for children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Align children to the start of the cross axis.
    Start,
    /// Center children along the cross axis.
    Center,
    /// Align children to the end of the cross axis.
    End,
    /// Stretch children to fill the cross axis.
    Stretch,
}

/// Main-axis distribution (`justify-content`) for children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    /// Pack children toward the start of the main axis.
    Start,
    /// Center children along the main axis.
    Center,
    /// Pack children toward the end of the main axis.
    End,
    /// Distribute remaining space evenly between children.
    SpaceBetween,
}

/// Visual and Flexbox layout properties for a [`UiNode`].
#[derive(Debug, Clone)]
pub struct BoxStyle {
    /// Main-axis flex direction.
    pub direction: FlexDir,
    /// Spacing between adjacent children in logical pixels.
    pub gap: f32,
    /// Left and right inner padding in logical pixels.
    pub padding_x: f32,
    /// Top and bottom inner padding in logical pixels.
    pub padding_y: f32,
    /// Optional fixed width in logical pixels.
    pub width: Option<f32>,
    /// Optional fixed height in logical pixels.
    pub height: Option<f32>,
    /// Optional maximum width in logical pixels.
    pub max_width: Option<f32>,
    /// Optional minimum width in logical pixels.
    pub min_width: Option<f32>,
    /// Optional maximum height in logical pixels.
    pub max_height: Option<f32>,
    /// Optional minimum height in logical pixels.
    pub min_height: Option<f32>,
    /// Optional persistent key for recording this container's natural content height.
    pub measure_key: Option<u64>,
    /// Optional anchor key recorded relative to its nearest scroll container for TOC scroll-spy.
    pub anchor_key: Option<u64>,
    /// When `true`, stretches width to `100%` of parent (`percent(1.0)`).
    pub width_full: bool,
    /// When `true`, stretches height to `100%` of parent (`percent(1.0)`).
    pub height_full: bool,
    /// Optional cross-axis alignment (`align-items`).
    pub align_items: Option<Align>,
    /// Optional main-axis distribution (`justify-content`).
    pub justify_content: Option<Justify>,
    /// Flex-grow factor when inside a parent container.
    pub flex_grow: f32,
    /// Optional explicit flex-shrink factor (`Some(0.0)` prevents shrinking fixed rails/sidebars).
    pub flex_shrink: Option<f32>,
    /// Optional background fill colour.
    pub bg: Option<Rgba>,
    /// Optional background fill colour applied while hovered.
    pub hover_bg: Option<Rgba>,
    /// Optional border stroke colour.
    pub border_color: Option<Rgba>,
    /// Border stroke thickness in logical pixels.
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Optional soft drop-shadow blur radius in logical pixels.
    pub shadow_blur: f32,
    /// Vertical offset of the soft drop-shadow in logical pixels.
    pub shadow_offset_y: f32,
    /// Optional soft drop-shadow colour.
    pub shadow_color: Option<Rgba>,
    /// Whether descendants are scissored to this container's bounds.
    pub clip: bool,
    /// Optional vertical scroll identifier for retaining scroll position.
    pub scroll_id: Option<ScrollId>,
    /// Stacking order relative to siblings/overlays.
    pub z_index: i32,
    /// Whether this node is positioned absolutely within its parent.
    pub position_absolute: bool,
    /// Edge offsets `[top, right, bottom, left]` for absolute positioning.
    pub inset: [Option<f32>; 4], // [top, right, bottom, left]
    /// Multiplicative opacity (`0.0..=1.0`, inherited by descendants).
    pub opacity: f32,
    /// Horizontal visual translation offset in logical pixels (inherited by descendants).
    pub translate_x: f32,
    /// Vertical visual translation offset in logical pixels (inherited by descendants).
    pub translate_y: f32,
}

impl Default for BoxStyle {
    fn default() -> Self {
        Self {
            direction: FlexDir::Column,
            gap: 0.0,
            padding_x: 0.0,
            padding_y: 0.0,
            width: None,
            height: None,
            max_width: None,
            min_width: None,
            max_height: None,
            min_height: None,
            measure_key: None,
            anchor_key: None,
            width_full: false,
            height_full: false,
            align_items: None,
            justify_content: None,
            flex_grow: 0.0,
            flex_shrink: None,
            bg: None,
            hover_bg: None,
            border_color: None,
            border_width: 0.0,
            radius: 0.0,
            shadow_blur: 0.0,
            shadow_offset_y: 0.0,
            shadow_color: None,
            clip: false,
            scroll_id: None,
            z_index: 0,
            position_absolute: false,
            inset: [None; 4],
            opacity: 1.0,
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }
}

/// Font family tier for shaped text nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontFamily {
    /// Proportional UI sans-serif (`Inter`).
    #[default]
    Sans,
    /// Fixed-width code monospace (`JetBrains Mono`).
    Mono,
}

/// Font weight tier for shaped text nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontWeight {
    /// Regular weight (400).
    #[default]
    Regular,
    /// Medium weight (500).
    Medium,
    /// Semi-bold weight (600).
    SemiBold,
    /// Bold weight (700).
    Bold,
}

/// Discriminates container nodes from text leaf nodes.
#[derive(Debug, Clone)]
pub enum NodeKind {
    /// Flexbox container box.
    Container,
    /// Shaped text leaf node.
    Text {
        /// UTF-8 text string.
        content: String,
        /// Text foreground colour.
        color: Rgba,
        /// Font size in logical pixels.
        font_size: f32,
        /// Font weight tier (`Regular`, `Medium`, `SemiBold`, `Bold`).
        weight: FontWeight,
        /// Font family (`Sans` or `Mono`).
        family: FontFamily,
    },
}

/// Arena-allocated UI node storing style, children, and computed layout bounds.
#[derive(Debug, Clone)]
pub struct UiNode {
    /// Container or text payload.
    pub kind: NodeKind,
    /// Layout and paint properties.
    pub style: BoxStyle,
    /// Child node indices.
    pub children: Vec<NodeId>,
    /// Optional click action dispatched on pointer release.
    pub on_click: Option<ActionId>,
    /// Optional drag action dispatched on pointer press and move with normalized `(x, y)` ratios.
    pub on_drag: Option<ActionId>,
    /// Computed logical bounds populated by [`crate::layout::compute_layout`].
    pub computed_bounds: Rect,
    /// Intersected logical scissor bounds inherited from clipping ancestors.
    pub clip_rect: Option<Rect>,
    /// Effective stacking layer inherited/accumulated during layout.
    pub effective_z: i32,
    /// Effective opacity (`0.0..=1.0`) inherited/accumulated during layout.
    pub effective_opacity: f32,
    /// Current vertical scroll offset in logical pixels.
    pub scroll_offset_y: f32,
    /// Maximum vertical scroll extent in logical pixels.
    pub max_scroll_y: f32,
}

/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// Left edge X coordinate.
    pub x: f32,
    /// Top edge Y coordinate.
    pub y: f32,
    /// Rectangle width.
    pub width: f32,
    /// Rectangle height.
    pub height: f32,
}

impl Rect {
    /// Returns `true` if `(px, py)` lies inside or on the boundary of `self`.
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }

    /// Returns the overlapping region between `self` and `other`.
    pub fn intersect(&self, other: &Rect) -> Rect {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);
        Rect {
            x: x1,
            y: y1,
            width: (x2 - x1).max(0.0),
            height: (y2 - y1).max(0.0),
        }
    }

    /// Converts this logical rect into a clamped physical `[x, y, width, height]` scissor rect.
    pub fn to_physical_scissor(
        &self,
        scale_factor: f32,
        fb_width: u32,
        fb_height: u32,
    ) -> [u32; 4] {
        let scale = scale_factor.max(0.1);
        let x0 = (self.x * scale).floor().max(0.0) as u32;
        let y0 = (self.y * scale).floor().max(0.0) as u32;
        let x1 = ((self.x + self.width) * scale).ceil().max(0.0) as u32;
        let y1 = ((self.y + self.height) * scale).ceil().max(0.0) as u32;

        let clamped_x0 = x0.min(fb_width);
        let clamped_y0 = y0.min(fb_height);
        let clamped_x1 = x1.min(fb_width).max(clamped_x0);
        let clamped_y1 = y1.min(fb_height).max(clamped_y0);

        [
            clamped_x0,
            clamped_y0,
            clamped_x1 - clamped_x0,
            clamped_y1 - clamped_y0,
        ]
    }
}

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
        }
    }
}

impl UiArena {
    /// Clears per-frame nodes and paint order while preserving `scroll_offsets`.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.paint_order.clear();
        self.wants_continuous_frame = false;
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
        if max_scroll_y <= 0.5 || bounds.height < 20.0 || bounds.width < 16.0 {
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
        let total_content = bounds.height + max_scroll_y;
        let thumb_h = ((bounds.height / total_content) * track_h).clamp(28.0, track_h);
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
            if let Some((track, thumb)) =
                Self::scrollbar_rects(node.computed_bounds, node.scroll_offset_y, node.max_scroll_y)
            {
                let hit_rect = Rect {
                    x: track.x - 6.0,
                    y: track.y,
                    width: track.width + 9.0,
                    height: track.height,
                };
                if hit_rect.contains(x, y)
                    && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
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
            let is_interactive =
                node.on_click.is_some() || node.on_drag.is_some() || node.style.hover_bg.is_some();
            if is_interactive
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some((id, node.on_click.or(node.on_drag)));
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
}

/// Fluent builder for constructing a Flexbox [`UiNode`] container.
pub struct DivBuilder {
    style: BoxStyle,
    children: Vec<NodeId>,
    on_click: Option<ActionId>,
    on_drag: Option<ActionId>,
}

/// Starts building a new Flexbox container [`DivBuilder`].
pub fn div() -> DivBuilder {
    DivBuilder {
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
        on_drag: None,
    }
}

impl DivBuilder {
    /// Sets the flex direction to horizontal [`FlexDir::Row`].
    pub fn row(mut self) -> Self {
        self.style.direction = FlexDir::Row;
        self
    }

    /// Sets the flex direction to vertical [`FlexDir::Column`].
    pub fn col(mut self) -> Self {
        self.style.direction = FlexDir::Column;
        self
    }

    /// Sets the gap between adjacent children in logical pixels.
    pub fn gap(mut self, gap: f32) -> Self {
        self.style.gap = gap;
        self
    }

    /// Sets uniform horizontal and vertical inner padding in logical pixels.
    pub fn p(mut self, padding: f32) -> Self {
        self.style.padding_x = padding;
        self.style.padding_y = padding;
        self
    }

    /// Sets horizontal inner padding in logical pixels.
    pub fn px(mut self, padding_x: f32) -> Self {
        self.style.padding_x = padding_x;
        self
    }

    /// Sets vertical inner padding in logical pixels.
    pub fn py(mut self, padding_y: f32) -> Self {
        self.style.padding_y = padding_y;
        self
    }

    /// Sets a fixed width in logical pixels.
    pub fn w(mut self, width: f32) -> Self {
        self.style.width = Some(width);
        self
    }

    /// Sets a fixed height in logical pixels.
    pub fn h(mut self, height: f32) -> Self {
        self.style.height = Some(height);
        self
    }

    /// Sets a maximum width in logical pixels.
    pub fn max_w(mut self, max_width: f32) -> Self {
        self.style.max_width = Some(max_width);
        self
    }

    /// Sets a minimum width in logical pixels.
    pub fn min_w(mut self, min_width: f32) -> Self {
        self.style.min_width = Some(min_width);
        self
    }

    /// Sets a maximum height in logical pixels.
    pub fn max_h(mut self, max_height: f32) -> Self {
        self.style.max_height = Some(max_height);
        self
    }

    /// Sets a minimum height in logical pixels.
    pub fn min_h(mut self, min_height: f32) -> Self {
        self.style.min_height = Some(min_height);
        self
    }

    /// Records this container's natural content height in `UiArena::measured_heights` under `key`.
    pub fn measure_height(mut self, key: u64) -> Self {
        self.style.measure_key = Some(key);
        self
    }

    /// Tags this container with an anchor key recorded in `UiArena::anchor_positions`.
    pub fn anchor(mut self, key: u64) -> Self {
        self.style.anchor_key = Some(key);
        self
    }

    /// Stretches width to `100%` of the parent container.
    pub fn w_full(mut self) -> Self {
        self.style.width_full = true;
        self
    }

    /// Stretches height to `100%` of the parent container.
    pub fn h_full(mut self) -> Self {
        self.style.height_full = true;
        self
    }

    /// Centers children along the cross axis (`align-items: center`).
    pub fn items_center(mut self) -> Self {
        self.style.align_items = Some(Align::Center);
        self
    }

    /// Aligns children to the start of the cross axis (`align-items: flex-start`).
    pub fn items_start(mut self) -> Self {
        self.style.align_items = Some(Align::Start);
        self
    }

    /// Aligns children to the end of the cross axis (`align-items: flex-end`).
    pub fn items_end(mut self) -> Self {
        self.style.align_items = Some(Align::End);
        self
    }

    /// Stretches children along the cross axis (`align-items: stretch`).
    pub fn items_stretch(mut self) -> Self {
        self.style.align_items = Some(Align::Stretch);
        self
    }

    /// Centers children along the main axis (`justify-content: center`).
    pub fn justify_center(mut self) -> Self {
        self.style.justify_content = Some(Justify::Center);
        self
    }

    /// Packs children at the start of the main axis (`justify-content: flex-start`).
    pub fn justify_start(mut self) -> Self {
        self.style.justify_content = Some(Justify::Start);
        self
    }

    /// Packs children at the end of the main axis (`justify-content: flex-end`).
    pub fn justify_end(mut self) -> Self {
        self.style.justify_content = Some(Justify::End);
        self
    }

    /// Distributes space evenly between children (`justify-content: space-between`).
    pub fn justify_between(mut self) -> Self {
        self.style.justify_content = Some(Justify::SpaceBetween);
        self
    }

    /// Sets the Flexbox `flex-grow` factor.
    pub fn grow(mut self, factor: f32) -> Self {
        self.style.flex_grow = factor;
        self
    }

    /// Sets an explicit Flexbox `flex-shrink` factor.
    pub fn shrink(mut self, factor: f32) -> Self {
        self.style.flex_shrink = Some(factor.max(0.0));
        self
    }

    /// Prevents this flex item from shrinking below its width/height (`flex-shrink: 0`).
    pub fn shrink_0(mut self) -> Self {
        self.style.flex_shrink = Some(0.0);
        self
    }

    /// Sets the background fill colour.
    pub fn bg(mut self, color: Rgba) -> Self {
        self.style.bg = Some(color);
        self
    }

    /// Sets the background fill colour used when hovered.
    pub fn hover_bg(mut self, color: Rgba) -> Self {
        self.style.hover_bg = Some(color);
        self
    }

    /// Sets the border stroke width and colour.
    pub fn border(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_width = width;
        self.style.border_color = Some(color);
        self
    }

    /// Sets the corner radius in logical pixels.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.style.radius = radius;
        self
    }

    /// Adds a soft SDF drop-shadow behind this container.
    pub fn shadow(mut self, blur: f32, offset_y: f32, color: Rgba) -> Self {
        self.style.shadow_blur = blur.max(0.0);
        self.style.shadow_offset_y = offset_y;
        self.style.shadow_color = Some(color);
        self
    }

    /// Adds a medium elevation shadow suited for popovers, menus, and tooltips.
    pub fn shadow_md(self) -> Self {
        self.shadow(16.0, 6.0, Rgba::rgba8(0, 0, 0, 115))
    }

    /// Adds a deep elevation shadow suited for modals, dialogs, and command palettes.
    pub fn shadow_lg(self) -> Self {
        self.shadow(28.0, 12.0, Rgba::rgba8(0, 0, 0, 155))
    }

    /// Clips descendant rendering and hit-testing to this container's bounds.
    pub fn clip(mut self) -> Self {
        self.style.clip = true;
        self
    }

    /// Enables vertical scrolling with persistent state keyed by `scroll_id`.
    pub fn scroll_y(mut self, scroll_id: ScrollId) -> Self {
        self.style.clip = true;
        self.style.scroll_id = Some(scroll_id);
        self
    }

    /// Sets the relative stacking `z_index` for this container and its descendants.
    pub fn z_index(mut self, z: i32) -> Self {
        self.style.z_index = z;
        self
    }

    /// Positions this container absolutely within its parent.
    pub fn absolute(mut self) -> Self {
        self.style.position_absolute = true;
        self
    }

    /// Sets optional `[top, right, bottom, left]` inset offsets for absolute positioning.
    pub fn inset(
        mut self,
        top: Option<f32>,
        right: Option<f32>,
        bottom: Option<f32>,
        left: Option<f32>,
    ) -> Self {
        self.style.inset = [top, right, bottom, left];
        self
    }

    /// Sets all four inset offsets to `value`.
    pub fn inset_all(self, value: f32) -> Self {
        self.inset(Some(value), Some(value), Some(value), Some(value))
    }

    /// Attaches an [`ActionId`] dispatched when this container is clicked.
    pub fn on_click(mut self, action_id: ActionId) -> Self {
        self.on_click = Some(action_id);
        self
    }

    /// Attaches an [`ActionId`] dispatched on pointer press and drag with normalized `(x, y)` ratios.
    pub fn on_drag(mut self, action_id: ActionId) -> Self {
        self.on_drag = Some(action_id);
        self
    }

    /// Appends a single child [`NodeId`].
    pub fn child(mut self, child_id: NodeId) -> Self {
        self.children.push(child_id);
        self
    }

    /// Appends multiple child [`NodeId`]s.
    pub fn children(mut self, child_ids: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(child_ids);
        self
    }

    /// Sets multiplicative opacity (`0.0..=1.0`), inherited by descendants.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.style.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Sets visual `(x, y)` translation offset in logical pixels, inherited by descendants.
    pub fn translate(mut self, x: f32, y: f32) -> Self {
        self.style.translate_x = x;
        self.style.translate_y = y;
        self
    }

    /// Allocates the configured container node inside `arena` and returns its [`NodeId`].
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        arena.alloc(UiNode {
            kind: NodeKind::Container,
            style: self.style,
            children: self.children,
            on_click: self.on_click,
            on_drag: self.on_drag,
            computed_bounds: Rect::default(),
            clip_rect: None,
            effective_z: 0,
            effective_opacity: 1.0,
            scroll_offset_y: 0.0,
            max_scroll_y: 0.0,
        })
    }
}

/// Allocates a shaped text leaf node inside `arena` using [`FontWeight::Regular`].
pub fn text(arena: &mut UiArena, content: impl Into<String>, color: Rgba, size: f32) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Regular)
}

/// Allocates a shaped text leaf node with an explicit [`FontWeight`].
pub fn text_weighted(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
    weight: FontWeight,
) -> NodeId {
    text_with_family(arena, content, color, size, weight, FontFamily::Sans)
}

/// Allocates a monospace (`JetBrains Mono`) shaped text leaf node inside `arena`.
pub fn text_mono(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_with_family(
        arena,
        content,
        color,
        size,
        FontWeight::Regular,
        FontFamily::Mono,
    )
}

/// Allocates a shaped text leaf node with explicit [`FontWeight`] and [`FontFamily`].
pub fn text_with_family(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
    weight: FontWeight,
    family: FontFamily,
) -> NodeId {
    arena.alloc(UiNode {
        kind: NodeKind::Text {
            content: content.into(),
            color,
            font_size: size,
            weight,
            family,
        },
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
        on_drag: None,
        computed_bounds: Rect::default(),
        clip_rect: None,
        effective_z: 0,
        effective_opacity: 1.0,
        scroll_offset_y: 0.0,
        max_scroll_y: 0.0,
    })
}

/// Allocates a medium-weight (500) shaped text leaf node inside `arena`.
pub fn text_medium(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Medium)
}

/// Allocates a semi-bold (600) shaped text leaf node inside `arena`.
pub fn text_semibold(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::SemiBold)
}

/// Allocates a bold (700) shaped text leaf node inside `arena`.
pub fn text_bold(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Bold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_contains_should_accept_points_inside_bounds() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        };
        assert!(rect.contains(10.0, 20.0));
        assert!(rect.contains(60.0, 45.0));
        assert!(rect.contains(110.0, 70.0));
    }

    #[test]
    fn rect_contains_should_reject_points_outside_bounds() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        };
        assert!(!rect.contains(9.9, 25.0));
        assert!(!rect.contains(110.1, 25.0));
        assert!(!rect.contains(50.0, 19.9));
        assert!(!rect.contains(50.0, 70.1));
    }

    #[test]
    fn arena_should_allocate_sequential_ids_and_clear() {
        let mut arena = UiArena::default();
        let first = div().build(&mut arena);
        let second = div().build(&mut arena);
        assert_eq!(first, 0);
        assert_eq!(second, 1);
        assert_eq!(arena.nodes.len(), 2);

        arena.clear();
        assert!(arena.nodes.is_empty());
    }

    #[test]
    fn arena_is_hovered_should_match_hovered_action() {
        let mut arena = UiArena::default();
        assert!(!arena.is_hovered(42));
        arena.hovered_action = Some(42);
        assert!(arena.is_hovered(42));
        assert!(!arena.is_hovered(7));
    }

    #[test]
    fn rect_intersect_should_compute_overlapping_region() {
        let a = Rect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 80.0,
        };
        let b = Rect {
            x: 50.0,
            y: 40.0,
            width: 100.0,
            height: 80.0,
        };
        assert_eq!(
            a.intersect(&b),
            Rect {
                x: 50.0,
                y: 40.0,
                width: 60.0,
                height: 50.0,
            }
        );
    }

    #[test]
    fn rect_to_physical_scissor_should_scale_and_clamp_to_framebuffer() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 200.0,
            height: 150.0,
        };
        assert_eq!(rect.to_physical_scissor(2.0, 300, 300), [20, 40, 280, 260]);
    }

    #[test]
    fn arena_scroll_by_should_clamp_within_max_scroll_y() {
        let mut arena = UiArena::default();
        let node_id = div().scroll_y(9).build(&mut arena);
        arena.nodes[node_id].computed_bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        };
        arena.nodes[node_id].max_scroll_y = 120.0;

        assert!(arena.scroll_by(50.0, 50.0, -40.0));
        assert_eq!(arena.scroll_offset(9), 40.0);

        assert!(arena.scroll_by(50.0, 50.0, -200.0));
        assert_eq!(arena.scroll_offset(9), 120.0);

        assert!(!arena.scroll_by(250.0, 50.0, -20.0));
    }
}
