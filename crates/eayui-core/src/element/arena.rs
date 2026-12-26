#[cfg(not(target_arch = "wasm32"))]
#[path = "drawn.rs"]
mod drawn;
#[path = "file_zones.rs"]
mod file_zones;

use super::{ActionId, ImageRegistry, NodeId, PointerTracker, Rect, ScrollId, UiNode};
use crate::motion::{Spring, Tween};
use std::collections::HashMap;
use std::time::Duration;

/// Flat per-frame UI node arena, paint order, and persistent state.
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
    /// Per-key [`Spring`] physics overrides (absent keys use [`Spring::DEFAULT`]).
    pub spring_configs: HashMap<u64, Spring>,
    /// Time-based eased transitions keyed by an ID (see [`Self::animate_tween`]).
    pub tweens: HashMap<u64, Tween>,
    /// Last content key seen per keyed transition (used by `AnimatedSwitcher`).
    pub transition_keys: HashMap<u64, u64>,
    /// Measured natural content heights (logical px) keyed by `measure_key`.
    pub measured_heights: HashMap<u64, f32>,
    /// Measured unscrolled Y offsets (logical px) inside the nearest scroll container, keyed by `anchor_key`.
    pub anchor_positions: HashMap<u64, f32>,
    /// Start timestamps (in `elapsed_secs`) for timed entrance/stagger animations.
    pub stagger_starts: HashMap<u64, f32>,
    /// Animation clock in seconds, for motion such as a shimmer or a pulse. It advances only while
    /// frames are drawn, by an ordinary frame after a pause, so motion never jumps. It follows
    /// [`Self::motion_time_scale`]. Use [`Self::now`] to measure time.
    pub elapsed_secs: f32,
    /// Real time since the app started, for example for a countdown or a timeout. It goes on while
    /// nothing is drawn, and stays the same within a frame. It may stand still while the computer
    /// sleeps: compare `std::time::SystemTime` for a date or a time of day.
    ///
    /// Nothing is drawn only because it advances, see [`Self::redraw_after`].
    pub now: Duration,
    /// When the view wants its next frame, see [`Self::redraw_after`].
    pub(crate) redraw_at: Option<Duration>,
    /// Set by components that request continuous ambient animation (e.g. `Skeleton` shimmer).
    pub wants_continuous_frame: bool,
    /// Set while a timed transition (entrance, keyframes) is mid-flight, so the
    /// runner redraws at the display's full refresh rate instead of the ambient rate.
    pub wants_smooth_frame: bool,
    /// `true` while files dragged from the OS hover over the window. Read it in `view`
    /// to highlight drop areas such as `Dropzone`, see also [`Self::files_over`].
    pub files_hovering: bool,
    /// Where those files are, in logical pixels, if the platform says so.
    pub files_hover_pos: Option<(f32, f32)>,
    pub(crate) file_zones: file_zones::FileZones,
    /// Nodes that can be dragged out of the window (#273).
    pub(crate) drag_sources: super::drag_out::DragSources,
    /// Current logical viewport width in pixels (populated each frame before `view`).
    pub viewport_width: f32,
    /// Current logical viewport height in pixels (populated each frame before `view`).
    pub viewport_height: f32,
    /// The window this arena draws, for example to skip the others in [`crate::EayApp::on_frame`].
    pub window: crate::WindowKey,
    /// Draws scrollbars as a thin line until the pointer is on them. Set it in
    /// [`crate::EayApp::on_frame`]; `false` by default.
    pub thin_scrollbars: bool,
    /// Whether this window has the keyboard focus, for example to dim a title bar. On the web,
    /// whether the page has it. `true` without a window.
    pub window_focused: bool,
    /// Space at each edge covered by a notch, the home indicator or the soft keyboard, in
    /// logical pixels (populated each frame before `view`; zero on desktop and the web).
    /// `AppShell` keeps its content out of it.
    pub safe_area: super::EdgeInsets,
    /// Current display scale factor (`1.0` on standard DPI, `2.0` on Retina/HiDPI).
    pub scale_factor: f32,
    /// Persistent target vertical scroll offsets keyed by [`ScrollId`].
    pub scroll_offsets: HashMap<ScrollId, f32>,
    /// Smoothly damped visual scroll offsets keyed by [`ScrollId`].
    pub visual_scroll_offsets: HashMap<ScrollId, f32>,
    /// Persistent target horizontal scroll offsets keyed by [`ScrollId`].
    pub scroll_offsets_x: HashMap<ScrollId, f32>,
    /// Smoothly damped visual horizontal scroll offsets keyed by [`ScrollId`].
    pub visual_scroll_offsets_x: HashMap<ScrollId, f32>,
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
    pub(crate) path_cache: super::canvas::path_raster::PathRasterCache,
    pub(crate) retained_layout: crate::layout_retain::RetainedLayout,
    pub(crate) retained_anim: super::retained_anim::RetainedAnimState,
    /// Keyboard focus keyed by click [`ActionId`] (survives per-frame `clear`).
    pub keyboard_focus_action: Option<ActionId>,
    /// Whether the global keyboard focus ring should be rendered (`:focus-visible`).
    ///
    /// Enabled by keyboard navigation (`Tab` / `Shift+Tab`) and cleared on pointer clicks.
    pub keyboard_focus_visible: bool,
    /// Root [`NodeId`] of the current frame (populated by [`crate::layout::compute_layout`]).
    pub root_node: Option<NodeId>,
    /// Clickable [`NodeId`]s for the current frame (rebuilt by [`Self::rebuild_focus_order`]).
    pub focus_order: Vec<NodeId>,
    /// When set, Tab cycles only among clickable descendants of this root (modal focus trap).
    pub focus_trap_root: Option<NodeId>,
    /// Stack of saved `(action, visible)` focus states for nested focus traps (#201).
    pub(crate) focus_trap_stack: Vec<Option<(ActionId, bool)>>,
    /// Focus traps registered this frame as `(root, optional_dismiss_action)`.
    pub(crate) frame_focus_traps: Vec<(NodeId, Option<ActionId>)>,
    /// Escape dismisses this action while a modal (or similar) is open.
    pub modal_dismiss_action: Option<ActionId>,
    /// True while any tooltip rendered open this frame so `Escape` can dismiss it without moving focus.
    pub has_open_tooltip: bool,
    /// Monotonic counter incremented when `Escape` dismisses open tooltips (#209).
    pub tooltip_escape_gen: u64,
    /// Per-frame monotonic counter for generating unique default widget scope IDs (#207).
    pub(crate) auto_id_seq: u64,
    /// Logical `(x, y)` of the latest right-click that opened a context menu (#199).
    pub context_menu_anchor: Option<(f32, f32)>,
    /// This frame's typed messages by id (see [`Self::message`]).
    pub(crate) messages: super::message::MessageTable,
    pub(crate) expected_message: Option<super::message::ExpectedMessage>,
    /// When `true`, Space is reserved for text entry instead of activating focus.
    pub text_capture: bool,
    pub(crate) auto_fields: HashMap<u64, super::auto_field::AutoField>,
    pub(crate) auto_field_seen: HashMap<u64, u32>,
    pub(crate) auto_field_focus: Option<u64>,
    /// Field to focus once it is built, and whether a frame has already started since.
    pub(crate) auto_field_pending_focus: Option<(u64, bool)>,
    /// IME composition in progress for an auto field (see `auto_field_ime.rs`).
    pub(crate) auto_field_preedit: Option<super::auto_field_ime::Preedit>,
    pub(crate) auto_field_nodes: HashMap<u64, NodeId>,
    /// Scroll container showing each uncontrolled field this frame (kept caret-visible).
    pub(crate) auto_field_scrolls: HashMap<u64, NodeId>,
    /// This frame's formatting buttons: `(field key, before, after)` by action index.
    pub(crate) auto_field_wraps: Vec<(u64, &'static str, &'static str)>,
    pub(crate) auto_field_reported_focus: Option<u64>,
    pub(crate) auto_field_blink: (u64, usize, usize, f32),
    pub(crate) auto_field_last_press: super::auto_field::LastPress,
    pub(crate) shortcuts: Vec<(super::Shortcut, ActionId)>,
    /// This frame's keyboard / assistive-tech adjustable controls (`UiArena::bind_adjust`).
    pub(crate) adjusts: std::collections::HashMap<ActionId, super::adjust::AdjustSpec>,
    /// This frame's controls that turn ([`UiArena::bind_turn`]), and the one held now.
    pub(crate) turns: std::collections::HashMap<ActionId, (super::turn::TurnSpec, (f32, f32))>,
    pub(crate) turning: Option<super::turn::Turning>,
    /// The pointer has not left the place where the current drag began.
    pub(crate) drag_still: bool,
    /// The current drag began with a resting finger, so it shows before it moves.
    pub(crate) drag_lifted: bool,
    /// The drag that starts at this time if the finger still rests by then.
    pub(crate) touch_hold: Option<(ActionId, Duration)>,
    /// This frame's spin buttons: published action -> `(decrement, increment)` actions.
    pub(crate) spins: std::collections::HashMap<ActionId, super::adjust::SpinBinding>,
    pub(crate) repeat_actions: std::collections::HashSet<ActionId>,
    pub(crate) repeat_hold: (Option<ActionId>, f32, u32),
    pub(crate) focus_grids: std::collections::HashMap<NodeId, super::arena_focus::FocusGridSpec>,
    /// Per-focused-action key bindings (e.g. Right/Left submenu, Backspace chip removal).
    pub(crate) focus_key_bindings: super::arena_focus::KeyBindings,
    pub(crate) auto_bools: HashMap<u64, bool>,
    /// See [`Self::close_on_action`]; filled again by every view.
    pub(crate) auto_closers: Vec<(super::ActionId, u64)>,
    /// See [`Self::copy_on_action`]; filled again by every view.
    pub(crate) auto_copies: Vec<(super::ActionId, String)>,
    pub(crate) auto_ints: HashMap<u64, (i64, i64, i64)>,
    pub(crate) auto_ratios: HashMap<u64, f32>,
    pub(crate) auto_floats: HashMap<u64, f32>,
    /// Keyed-scope path and idle clock for uncontrolled state (see `state_scope.rs`).
    pub(crate) scoped: super::state_scope::ScopedState,
    /// Active theme motion tokens; runners copy `theme.motion` here every frame.
    pub motion: crate::theme::MotionScale,
    /// Live pointer drag maintained by the runner (survives per-frame `clear`).
    pub drag: Option<super::DragSession>,
    /// Drag released since the last layout (see [`Self::released_drag`]).
    pub last_drop: Option<super::DragSession>,
    pub(crate) layout_anims: HashMap<u64, super::layout_anim::LayoutAnim>,
    pub(crate) layout_seeds: HashMap<u64, (f32, f32)>,
    pub(crate) node_press_progress: HashMap<NodeId, f32>,
    pub(crate) press: super::press::PressTracker,
    pub(crate) backdrop_sides: super::liquid_glass::BackdropSides,
    /// App-wide locale (strings, date/number format, RTL).
    pub locale: crate::Locale,
    /// Skip non-essential motion (starts as [`Self::prefers_reduced_motion`]).
    pub reduced_motion: bool,
    /// The platform's reduce-motion preference (read at startup, and on native again when
    /// the window gets focus).
    pub prefers_reduced_motion: bool,
    /// What the operating system can draw for [`super::SystemGlass`] in this window.
    pub(crate) native_glass: super::NativeGlass,
    /// Draw frosted and glass surfaces opaque (starts as [`Self::prefers_reduced_transparency`]).
    pub reduced_transparency: bool,
    /// The platform's preference (read at startup, and on native again when the window gets
    /// focus). Always `false` on Linux and Android, which have no such setting.
    pub prefers_reduced_transparency: bool,
    /// Fill used by [`Self::reduced_transparency`]; runners copy `theme.colors.elevated` here.
    pub solid_surface: crate::theme::Rgba,
    /// Global time multiplier for motion (`1.0` = normal, `0.25` = slow motion).
    pub motion_time_scale: f32,
    #[cfg(feature = "devtools")]
    pub(crate) inspect: Option<Box<crate::devtools::InspectSnapshot>>,
    /// Events for [`crate::devtools::InspectSnapshot::events`].
    #[cfg(feature = "devtools")]
    pub(crate) events: std::cell::RefCell<crate::devtools::EventLog>,
}

impl UiArena {
    /// Clears per-frame nodes and paint order while preserving `scroll_offsets`
    /// and [`Self::keyboard_focus_action`].
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.paint_order.clear();
        self.clear_file_zones();
        self.clear_drag_sources();
        self.root_node = None;
        self.focus_order.clear();
        self.focus_trap_root = None;
        self.frame_focus_traps.clear();
        self.modal_dismiss_action = None;
        self.has_open_tooltip = false;
        self.auto_id_seq = 0;
        self.messages.clear();
        self.shortcuts.clear();
        self.adjusts.clear();
        self.turns.clear();
        self.spins.clear();
        self.repeat_actions.clear();
        self.focus_grids.clear();
        self.focus_key_bindings.clear();
        super::message::clear_staged_messages();
        self.text_capture = false;
        self.auto_field_seen.clear();
        self.age_pending_field_focus();
        self.sweep_idle_state();
        self.begin_parts();
        self.auto_field_nodes.clear();
        self.auto_field_scrolls.clear();
        self.auto_field_wraps.clear();
        self.wants_continuous_frame = false;
        self.wants_smooth_frame = false;
        self.redraw_at = self.touch_hold.map(|(_, at)| at);
        self.retained_anim.clear();
        self.pointer.begin_frame();
        self.press.begin_frame();
        self.backdrop_sides.begin_frame();
        self.auto_closers.clear();
        self.auto_copies.clear();
    }

    /// Allocates `node` in the arena and returns its [`NodeId`].
    #[inline]
    pub fn alloc(&mut self, node: UiNode) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        self.own_node_state(id);
        id
    }

    /// Returns `true` if the node carrying `action` (a message or a plain id)
    /// is currently hovered by the pointer.
    pub fn is_hovered(&self, action: impl Into<super::Action>) -> bool {
        self.hovered_action == Some(action.into().id())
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

    /// Returns the smoothed hover factor (`0.0..=1.0`) for the node carrying
    /// `action` (a message or a plain id).
    pub fn hover_factor(&self, action: impl Into<super::Action>) -> f32 {
        let action_id = action.into().id();
        if let Some(&t) = self.hover_progress.get(&action_id) {
            t.clamp(0.0, 1.0)
        } else if self.hovered_action == Some(action_id) {
            1.0
        } else {
            0.0
        }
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
            let in_clip = node.clip_rect.is_none_or(|clip| clip.contains(x, y));
            if let Some(scroll_id) = node.style.scroll_id
                && let Some((track, thumb)) = Self::scrollbar_rects(
                    node.computed_bounds,
                    node.scroll_offset_y,
                    node.max_scroll_y,
                )
            {
                let hit_rect = Rect {
                    x: track.x - 6.0,
                    y: track.y,
                    width: track.width + 9.0,
                    height: track.height,
                };
                if hit_rect.contains(x, y) && in_clip {
                    return Some((scroll_id, track, thumb, node.max_scroll_y));
                }
            }
            if node.style.blocks_pointer && node.computed_bounds.contains(x, y) && in_clip {
                return None;
            }
        }
        None
    }

    fn scroll_by_outcome(&mut self, x: f32, y: f32, delta_y: f32) -> ScrollOutcome {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            let in_bounds = node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y));
            if !in_bounds {
                continue;
            }
            if let Some(scroll_id) = node.style.scroll_id
                && node.max_scroll_y > 0.5
            {
                let current = self.scroll_offset(scroll_id);
                let next = (current - delta_y).clamp(0.0, node.max_scroll_y);
                if (next - current).abs() > f32::EPSILON {
                    self.scroll_offsets.insert(scroll_id, next);
                    return ScrollOutcome::Scrolled;
                }
            }
            if node.style.blocks_pointer {
                return ScrollOutcome::Blocked;
            }
        }
        ScrollOutcome::PassThrough
    }

    /// Applies a vertical scroll `delta_y` to the topmost scrollable container under `(x, y)`.
    pub fn scroll_by(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        matches!(
            self.scroll_by_outcome(x, y, delta_y),
            ScrollOutcome::Scrolled
        )
    }

    /// Scrolls the container under `(x, y)` or falls back to the largest scrollable container
    /// when no `blocks_pointer` barrier intercepts the pointer.
    pub fn scroll_page(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        match self.scroll_by_outcome(x, y, delta_y) {
            ScrollOutcome::Scrolled => return true,
            ScrollOutcome::Blocked => return false,
            ScrollOutcome::PassThrough => {}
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
            if !node.contains_point(x, y) || !node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                continue;
            }
            if let Some(action) = node.on_drag {
                let rail = if node.style.drag_along_parent {
                    self.nodes.iter().find(|n| n.children.contains(&id))
                } else {
                    None
                };
                return Some((id, action, rail.unwrap_or(node).computed_bounds));
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }

    /// Returns the topmost interactive `(NodeId, Option<ActionId>)` under logical coordinates `(x, y)`.
    ///
    /// A node that only has a hover look passes the click on to what is below it.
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
            if !node.contains_point(x, y) || !node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                continue;
            }
            let is_interactive = node.on_click.is_some()
                || node.on_context_menu.is_some()
                || node.on_drag.is_some()
                || node.style.hover_bg.is_some();
            if is_interactive {
                let own = node.on_click.or(node.on_drag).or(node.on_context_menu);
                return Some((id, own.or_else(|| self.hit_test(x, y))));
            }
            if node.style.blocks_pointer {
                return None;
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
            if !node.contains_point(x, y) || !node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                continue;
            }
            if let Some(action) = node.on_click {
                return Some(action);
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollOutcome {
    Scrolled,
    Blocked,
    PassThrough,
}
