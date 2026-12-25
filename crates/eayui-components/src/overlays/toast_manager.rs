use eayui_core::{AccessRole, Accessible, Action, EayTheme, Message, NodeId, UiArena, div};

use super::{Toast, ToastTone};
use std::time::Duration;

/// Z-index of the toast layer. Sits above modal dialogs (`MODAL_DIALOG_Z_INDEX`).
pub const TOAST_Z_INDEX: i32 = 320;

/// Default number of toasts shown at once; the rest wait in the queue.
pub const TOAST_DEFAULT_VISIBLE: usize = 3;

/// Default auto-dismiss time in seconds.
pub const TOAST_DEFAULT_DURATION_SECS: f32 = 5.0;

/// Width of every managed toast, in logical pixels.
pub const TOAST_WIDTH: f32 = 360.0;

/// Seconds the exit spring has to play before a dismissed toast is removed.
const TOAST_EXIT_SECS: f32 = 0.22;

/// Distance from the viewport edge to the toast stack.
const TOAST_EDGE: f32 = 16.0;

/// Vertical gap between stacked toasts.
const TOAST_GAP: f32 = 8.0;

/// A frame that comes this much later than asked for means that nobody saw the toasts meanwhile,
/// for example in a minimised window. That time does not count.
const LATE_SECS: f32 = 1.0;

/// Stable identifier of a toast within one [`ToastManager`].
pub type ToastId = u64;

/// Where the toast stack is anchored in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPosition {
    /// Top edge, left aligned.
    TopLeft,
    /// Top edge, centred.
    TopCenter,
    /// Top edge, right aligned.
    TopRight,
    /// Bottom edge, left aligned.
    BottomLeft,
    /// Bottom edge, centred.
    BottomCenter,
    /// Bottom edge, right aligned.
    #[default]
    BottomRight,
}

impl ToastPosition {
    fn is_bottom(self) -> bool {
        matches!(
            self,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight
        )
    }
}

/// Content and lifetime of one toast, owned by the app's [`ToastManager`].
#[derive(Debug, Clone, PartialEq)]
pub struct ToastSpec {
    title: String,
    message: String,
    tone: ToastTone,
    duration: Option<f32>,
}

impl ToastSpec {
    /// Creates an informational toast with a title and the default timeout.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: String::new(),
            tone: ToastTone::Info,
            duration: Some(TOAST_DEFAULT_DURATION_SECS),
        }
    }

    /// Sets the supporting message line.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    /// Sets the semantic [`ToastTone`].
    #[must_use]
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets the auto-dismiss time in seconds, counted only while the toast is visible.
    #[must_use]
    pub fn duration(mut self, secs: f32) -> Self {
        self.duration = Some(secs.max(0.1));
        self
    }

    /// Keeps the toast open until the app dismisses it (for example, while loading).
    #[must_use]
    pub fn persistent(mut self) -> Self {
        self.duration = None;
        self
    }
}

#[derive(Debug, Clone)]
struct Entry {
    id: ToastId,
    spec: ToastSpec,
    /// Seconds left before auto-dismiss, `None` for a persistent toast.
    remaining: Option<f32>,
    /// Whether the timer runs: the toast is visible and nothing pauses it.
    running: bool,
}

#[derive(Debug, Clone)]
struct Leaving {
    id: ToastId,
    spec: ToastSpec,
    remaining: f32,
}

/// Owns a queue of toasts for one window: position, visible limit, timeouts, and exit animation.
///
/// Keep one manager in the app state. Push from `update` (or from background work via
/// `eayui_core::AppHandle`), call [`Self::advance`] from `on_frame`, and render with [`Self::view`]
/// as the last child of the root so it paints above dialogs.
#[derive(Debug, Clone)]
pub struct ToastManager {
    position: ToastPosition,
    max_visible: usize,
    next_id: ToastId,
    entries: Vec<Entry>,
    leaving: Vec<Leaving>,
    last_clock: Option<Duration>,
    /// Seconds until the frame asked for last.
    next_step: f32,
}

impl Default for ToastManager {
    fn default() -> Self {
        Self::new(ToastPosition::default())
    }
}

impl ToastManager {
    /// Creates an empty manager anchored at `position`.
    #[must_use]
    pub fn new(position: ToastPosition) -> Self {
        Self {
            position,
            max_visible: TOAST_DEFAULT_VISIBLE,
            next_id: 1,
            entries: Vec::new(),
            leaving: Vec::new(),
            last_clock: None,
            next_step: 0.0,
        }
    }

    /// Sets the anchor position.
    #[must_use]
    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = position;
        self
    }

    /// Sets how many toasts are shown at once (minimum `1`). Extra toasts wait in the queue.
    #[must_use]
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible.max(1);
        self
    }

    /// Queues a toast and returns its id. Shown immediately when there is room.
    pub fn push(&mut self, spec: ToastSpec) -> ToastId {
        let id = self.next_id;
        self.next_id += 1;
        self.entries.push(Entry {
            id,
            remaining: spec.duration,
            spec,
            running: false,
        });
        id
    }

    /// Replaces a toast's content and restarts its timer, for example from loading to success.
    /// Returns `false` when `id` is unknown or already leaving.
    pub fn update(&mut self, id: ToastId, spec: ToastSpec) -> bool {
        let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) else {
            return false;
        };
        entry.remaining = spec.duration;
        entry.spec = spec;
        entry.running = false;
        true
    }

    /// Dismisses a toast. It plays its exit animation before it is removed.
    /// Returns `false` when `id` is unknown.
    pub fn dismiss(&mut self, id: ToastId) -> bool {
        let Some(pos) = self.entries.iter().position(|e| e.id == id) else {
            return false;
        };
        let entry = self.entries.remove(pos);
        self.leaving.push(Leaving {
            id,
            spec: entry.spec,
            remaining: TOAST_EXIT_SECS,
        });
        true
    }

    /// Dismisses every toast.
    pub fn clear(&mut self) {
        let ids: Vec<ToastId> = self.entries.iter().map(|e| e.id).collect();
        for id in ids {
            self.dismiss(id);
        }
    }

    /// Whether `id` is still queued or visible (not yet leaving).
    #[must_use]
    pub fn contains(&self, id: ToastId) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }

    /// Total toasts queued or visible (not counting ones animating out).
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no toast is queued or visible.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Toasts currently on screen (not counting ones animating out).
    #[must_use]
    pub fn visible_len(&self) -> usize {
        self.entries.len().min(self.max_visible)
    }

    /// Toasts waiting for a free slot.
    #[must_use]
    pub fn queued_len(&self) -> usize {
        self.entries.len().saturating_sub(self.max_visible)
    }

    /// Advances timers, pauses, and exits with [`UiArena::now`]. Call once per frame from
    /// `on_frame`.
    ///
    /// Timers pause while the pointer is over a visible toast or while keyboard focus is on its
    /// dismiss control. Returns `true` while timers or exit animations still run; the arena is then
    /// asked for a frame when the next one ends, so the app can sleep until then.
    pub fn advance<M: Message>(
        &mut self,
        arena: &mut UiArena,
        dismiss: impl Fn(ToastId) -> M,
    ) -> bool {
        let passed = arena.now - self.last_clock.unwrap_or(arena.now).min(arena.now);
        self.last_clock = Some(arena.now);
        let mut dt = passed.as_secs_f32();
        if dt > self.next_step + LATE_SECS {
            dt = 0.0;
        }
        // Age existing exit animations first so a toast dismissed this tick keeps its full exit time.
        for leaving in &mut self.leaving {
            leaving.remaining -= dt;
        }
        self.leaving.retain(|l| l.remaining > 0.0);
        let mut expired = Vec::new();
        for entry in self.entries.iter_mut().filter(|e| e.running) {
            if let Some(remaining) = entry.remaining.as_mut() {
                *remaining -= dt;
                if *remaining <= 0.0 {
                    expired.push(entry.id);
                }
            }
        }
        for id in expired {
            self.dismiss(id);
        }
        if arena.reduced_motion {
            self.leaving.clear();
        }

        for entry in self.entries.iter_mut().take(self.max_visible) {
            let id = entry.id;
            let focused = arena.keyboard_focus_action == Some(Action::from(dismiss(id)).id());
            entry.running = !focused && arena.pointer_in(track_key(id)).is_none();
        }
        let timers = self.entries.iter().filter(|e| e.running);
        let next = timers
            .filter_map(|e| e.remaining)
            .chain(self.leaving.iter().map(|l| l.remaining))
            .min_by(f32::total_cmp);
        self.next_step = next.unwrap_or(0.0);
        if let Some(next) = next {
            arena.redraw_after(Duration::from_secs_f32(next));
        }
        next.is_some()
    }

    /// Builds the toast layer, or `None` when nothing is shown.
    ///
    /// Returns a full-width strip at the top or bottom edge, so it never covers the rest of the
    /// window. Each toast is wrapped so reorders animate (FLIP) and hover can pause its timer.
    pub fn view<M: Message>(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        dismiss: impl Fn(ToastId) -> M,
    ) -> Option<NodeId> {
        if self.entries.is_empty() && self.leaving.is_empty() {
            return None;
        }
        let reduced = arena.reduced_motion;

        let mut items = Vec::with_capacity(self.visible_len() + self.leaving.len());
        for entry in self.entries.iter().take(self.max_visible) {
            let toast = Toast::new(entry.spec.title.clone(), entry.spec.message.clone())
                .tone(entry.spec.tone)
                .width(TOAST_WIDTH)
                .on_dismiss(dismiss(entry.id))
                .anim_id(entry.id)
                .animated(!reduced)
                .build(arena, theme);
            items.push(wrap(arena, entry.id, toast));
        }
        for leaving in &self.leaving {
            let node = Toast::new(leaving.spec.title.clone(), leaving.spec.message.clone())
                .tone(leaving.spec.tone)
                .width(TOAST_WIDTH)
                .anim_id(leaving.id)
                .build_animated(arena, theme, false, leaving.id);
            if let Some(node) = node {
                items.push(wrap(arena, leaving.id, node));
            }
        }
        if items.is_empty() {
            return None;
        }

        let stack = div().col().gap(TOAST_GAP).children(items);
        let stack = match self.position {
            ToastPosition::TopLeft | ToastPosition::BottomLeft => stack.items_start(),
            ToastPosition::TopCenter | ToastPosition::BottomCenter => stack.items_center(),
            ToastPosition::TopRight | ToastPosition::BottomRight => stack.items_end(),
        }
        .build(arena);

        let row = div().row().p(TOAST_EDGE).child(stack);
        let row = match self.position {
            ToastPosition::TopLeft | ToastPosition::BottomLeft => row.justify_start(),
            ToastPosition::TopCenter | ToastPosition::BottomCenter => row.justify_center(),
            ToastPosition::TopRight | ToastPosition::BottomRight => row.justify_end(),
        };
        let row = row.build(arena);

        let (top, bottom) = if self.position.is_bottom() {
            (None, Some(0.0))
        } else {
            (Some(0.0), None)
        };
        let layer = div()
            .col()
            .absolute()
            .inset(top, Some(0.0), bottom, Some(0.0))
            .z_index(TOAST_Z_INDEX)
            .accessible(Accessible::new(
                AccessRole::Region,
                arena.locale.strings.notifications.as_ref(),
            ))
            .child(row);
        Some(layer.build(arena))
    }
}

fn track_key(id: ToastId) -> u64 {
    0x544F_4154_0000_0000 ^ id
}

fn layout_key(id: ToastId) -> u64 {
    0x544F_4C59_0000_0000 ^ id
}

fn wrap(arena: &mut UiArena, id: ToastId, child: NodeId) -> NodeId {
    div()
        .col()
        .track_bounds(track_key(id))
        .layout_key(layout_key(id))
        .child(child)
        .build(arena)
}
