//! Headless UI test harness that drives an [`EayApp`] without a window or GPU (#192).
//!
//! ```ignore
//! use eayui_core::{AccessRole, TestHarness};
//!
//! let mut harness = TestHarness::new(MyApp::default());
//! assert!(harness.click("Save"));
//! assert!(harness.find_by_role_and_label(AccessRole::Status, "Saved").is_some());
//! ```

use super::clipboard::{ClipboardContent, ClipboardData};
use super::input_state::{
    InputEvent, PointerButton, TouchPhaseKind, WindowInput, process_input_event,
};
use super::test_host::TestHost;
use super::window_state::WindowKey;
use super::{AppHandle, DroppedFile, EayApp};
use crate::element::{AccessRole, NodeId, NodeKind, Rect, UiArena};
use crate::layout::compute_layout;
use crate::text::TextEngine;
use std::sync::Arc;
use std::time::Duration;
use winit::keyboard::{ModifiersState, NamedKey};

/// Drives an [`EayApp`] headlessly in plain `cargo test` with real layout,
/// hit-testing, focus order, touch gestures, shortcuts, and multi-window state.
pub struct TestHarness<A: EayApp> {
    pub(super) app: A,
    pub(super) windows: Vec<WindowInput>,
    pub(super) text_engine: TextEngine,
    pub(super) modifiers: ModifiersState,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) next_window_id: u64,
    pub(super) exited: bool,
    pub(super) host: Arc<TestHost>,
}

impl<A: EayApp> TestHarness<A> {
    /// Creates a harness with a `1280×800` logical viewport and renders the first frame.
    pub fn new(app: A) -> Self {
        Self::with_size(app, 1280.0, 800.0)
    }

    /// Creates a harness with a custom logical viewport size and renders the first frame.
    pub fn with_size(app: A, width: f32, height: f32) -> Self {
        Self::start(app, width, height, "")
    }

    pub(super) fn start(app: A, width: f32, height: f32, kept: &str) -> Self {
        let mut text_engine = TextEngine::new();
        let _ = app.register_fonts(&mut crate::text::FontRegistry::new(&mut text_engine));
        let mut arena = UiArena {
            viewport_width: width,
            viewport_height: height,
            ..UiArena::default()
        };
        arena.restore_lines(kept);
        let main = WindowInput::new(WindowKey::MAIN, arena);
        let mut harness = Self {
            app,
            windows: vec![main],
            text_engine,
            modifiers: ModifiersState::empty(),
            width,
            height,
            next_window_id: 1,
            exited: false,
            host: Arc::default(),
        };
        harness.draw(0);
        harness
    }

    /// Shared reference to the application state.
    #[must_use]
    pub fn app(&self) -> &A {
        &self.app
    }

    /// Mutable reference to the application state.
    pub fn app_mut(&mut self) -> &mut A {
        &mut self.app
    }

    /// An [`AppHandle`] for the app under test, with a clipboard in memory. Give it to
    /// [`EayApp::on_start`], which the harness does not call. Messages sent through it arrive with
    /// the next input, or with [`Self::deliver_messages`], and windows close then too. So do those
    /// of [`UiArena::on_appear`] from the first frame; later ones arrive with their frame. New windows,
    /// fonts and file dialogs asked for through it are ignored.
    ///
    /// ```ignore
    /// let handle = harness.handle();
    /// harness.app_mut().on_start(handle);
    /// ```
    #[must_use]
    pub fn handle(&self) -> AppHandle {
        AppHandle::for_test(self.host.clone())
    }

    /// Puts `content` on the simulated clipboard as another app would, or clears it with `None`,
    /// and delivers the messages that this causes.
    pub fn set_clipboard(&mut self, content: Option<ClipboardContent>) {
        self.host.set(content);
        self.deliver_messages();
    }

    /// What is on the simulated clipboard.
    #[must_use]
    pub fn clipboard_content(&self) -> Option<ClipboardContent> {
        self.host.content()
    }

    /// Does the work of [`AppHandle::run`] and [`AppHandle::run_async`], delivers the messages
    /// sent through [`Self::handle`], for example from another thread, and draws the primary
    /// window again if there were any.
    pub fn deliver_messages(&mut self) {
        let mut any = false;
        loop {
            self.host.run_work();
            if !self.run_messages() {
                break;
            }
            any = true;
        }
        if any {
            self.render();
        }
    }

    /// Gives waiting messages to the app until none is left. Returns whether there were any.
    pub(super) fn run_messages(&mut self) -> bool {
        let mut any = self.run_part_messages();
        loop {
            let messages = self.host.take_messages();
            if messages.is_empty() {
                break;
            }
            any = true;
            for message in messages {
                let message = message
                    .downcast::<A::Msg>()
                    .expect("the app sent a message that is not its `EayApp::Msg`");
                self.app.update(*message);
            }
        }
        for key in self.host.take_closing() {
            any = true;
            self.close_window(key);
        }
        for win in &mut self.windows {
            win.dirty |= any;
        }
        self.sync_clipboard();
        any
    }

    /// Tells the app which parts of the view came and left. Returns whether there were any.
    fn run_part_messages(&mut self) -> bool {
        let mut any = false;
        for win in &mut self.windows {
            any |= super::deliver::parts(&mut self.app, win.arena.take_part_messages());
        }
        any
    }

    /// Gives the windows what a paste needs.
    fn sync_clipboard(&mut self) {
        let (text, files) = match self.host.content().map(|content| content.data) {
            Some(ClipboardData::Text(text)) => (text, None),
            files => (String::new(), files),
        };
        for win in &mut self.windows {
            win.clipboard.clone_from(&text);
            win.clipboard_files.clone_from(&files);
        }
    }

    /// Primary window's [`UiArena`].
    #[must_use]
    pub fn arena(&self) -> &UiArena {
        &self.windows[0].arena
    }

    /// Mutable reference to the primary window's [`UiArena`].
    pub fn arena_mut(&mut self) -> &mut UiArena {
        &mut self.windows[0].arena
    }

    /// Rebuilds the primary window's view, runs Flexbox layout, and updates focus order.
    pub fn render(&mut self) {
        self.render_window(WindowKey::MAIN);
    }

    /// Rebuilds and lays out the specified window.
    pub fn render_window(&mut self, key: WindowKey) {
        let Some(idx) = self.windows.iter().position(|w| w.key == key) else {
            return;
        };
        for _ in 0..100 {
            self.draw(idx);
            if !self.run_part_messages() {
                return;
            }
            for win in &mut self.windows {
                win.dirty = true;
            }
        }
        panic!("the messages of `on_appear` and `on_disappear` change the view without an end");
    }

    fn draw(&mut self, idx: usize) {
        let win = &mut self.windows[idx];
        let key = win.key;
        win.arena.now = self.host.now();
        let (arena, target) = (&mut win.arena, &mut win.drag_target);
        super::runner_touch::start_held_drag(&mut self.app, arena, &mut win.touch, target);
        let theme = *self.app.theme();
        win.arena.clear();
        let (width, height) = (win.arena.viewport_width, win.arena.viewport_height);
        win.arena.motion = theme.motion;
        win.arena.solid_surface = theme.colors.elevated;
        self.app.on_frame(&mut win.arena, &theme);
        let root = if key.is_main() {
            self.app.view(&mut win.arena, &theme)
        } else {
            self.app.view_for_window(key, &mut win.arena, &theme)
        };
        // Nothing appears any more in an app that has ended.
        if !self.exited {
            win.arena.end_parts();
        }
        let _ = compute_layout(&mut win.arena, root, width, height, &mut self.text_engine);
        win.arena.rebuild_focus_order();
        win.dirty = false;
    }

    /// Sends a plain [`InputEvent`] to the primary window and re-renders if dirty.
    pub fn send(&mut self, event: InputEvent) {
        self.send_to(WindowKey::MAIN, event);
    }

    /// Sends a plain [`InputEvent`] to window `key`.
    ///
    /// When the event mutates app state, every other open window is marked dirty
    /// (matching the multi-window redraw rule from #180). Only `key` is re-rendered
    /// immediately so callers can inspect `window_dirty(other)`.
    pub fn send_to(&mut self, key: WindowKey, event: InputEvent) {
        let Some(idx) = self.windows.iter().position(|w| w.key == key) else {
            return;
        };
        self.sync_clipboard();
        let out = process_input_event(
            &mut self.app,
            &mut self.windows[idx],
            &mut self.text_engine,
            &mut self.modifiers,
            event,
        );
        if out.app_mutated {
            for (i, w) in self.windows.iter_mut().enumerate() {
                if i != idx {
                    w.dirty = true;
                }
            }
        }
        if std::mem::take(&mut self.windows[idx].copied) {
            let data = ClipboardData::Text(self.windows[idx].clipboard.clone());
            let secret = false;
            self.host.set(Some(ClipboardContent { data, secret }));
        }
        if self.run_messages() || out.dirty {
            self.render_window(key);
        }
    }

    /// Moves the pointer to `(x, y)`, presses the left button, and releases it.
    pub fn click_at(&mut self, x: f32, y: f32) {
        self.send(InputEvent::PointerMove { x, y });
        self.send(InputEvent::PointerDown {
            button: PointerButton::Left,
        });
        self.send(InputEvent::PointerUp {
            button: PointerButton::Left,
        });
    }

    /// Right-clicks at logical coordinates `(x, y)`.
    pub fn right_click_at(&mut self, x: f32, y: f32) {
        self.send(InputEvent::PointerMove { x, y });
        self.send(InputEvent::PointerDown {
            button: PointerButton::Right,
        });
        self.send(InputEvent::PointerUp {
            button: PointerButton::Right,
        });
    }

    /// Finds a node by accessible label or text content and clicks its center.
    /// Returns `false` if no matching node exists.
    pub fn click(&mut self, label: &str) -> bool {
        let Some(id) = self.find_by_label(label) else {
            return false;
        };
        let Some(bounds) = self.node_bounds(id) else {
            return false;
        };
        let (x, y) = crate::element::transform::transform_point(
            self.arena().nodes[id].effective_transform,
            bounds.x + bounds.width * 0.5,
            bounds.y + bounds.height * 0.5,
        );
        self.click_at(x, y);
        true
    }

    /// Drags files from the OS to `(x, y)` without dropping them. Call it again to move them.
    pub fn hover_files(&mut self, x: f32, y: f32) {
        self.arena_mut().set_files_hover(Some((x, y)));
        self.render();
        // Like a real window, which keeps looking what is under the files.
        if self.arena_mut().set_files_hover(Some((x, y))) {
            self.render();
        }
    }

    /// Drags files out of the window again.
    pub fn leave_files(&mut self) {
        self.arena_mut().clear_files_hover();
        self.render();
    }

    /// Drops `file` at `(x, y)`.
    pub fn drop_file(&mut self, file: DroppedFile, x: f32, y: f32) {
        let zone = self.arena().file_zone_at((x, y));
        self.arena_mut().clear_files_hover();
        self.app.on_file_drop_in(zone, file, (x, y));
        for win in &mut self.windows[1..] {
            win.dirty = true;
        }
        self.run_messages();
        self.render();
    }

    /// Types UTF-8 text into the currently focused field or [`EayApp::on_text_input`].
    pub fn type_text(&mut self, text: &str) {
        self.send(InputEvent::Text(text.to_string()));
    }

    /// Presses a named key with no modifiers.
    pub fn press_key(&mut self, key: NamedKey) {
        self.press_key_with(key, ModifiersState::empty());
    }

    /// Presses a named key with explicit modifiers.
    pub fn press_key_with(&mut self, key: NamedKey, modifiers: ModifiersState) {
        self.send(InputEvent::KeyNamed { key, modifiers });
    }

    /// Presses a character shortcut with modifiers (e.g. `Cmd+K` or `Ctrl+S`).
    pub fn press_shortcut(&mut self, ch: &str, modifiers: ModifiersState) {
        self.send(InputEvent::KeyChar {
            ch: ch.to_string(),
            text: None,
            modifiers,
        });
    }

    /// Scrolls at `(x, y)` by logical pixel delta `(dx, dy)`.
    pub fn scroll(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        self.send(InputEvent::PointerMove { x, y });
        self.send(InputEvent::Wheel { dx, dy });
    }

    /// Performs a single-finger tap at `(x, y)`.
    pub fn touch_tap(&mut self, x: f32, y: f32) {
        self.send(InputEvent::Touch {
            id: 1,
            phase: TouchPhaseKind::Started,
            x,
            y,
        });
        self.send(InputEvent::Touch {
            id: 1,
            phase: TouchPhaseKind::Ended,
            x,
            y,
        });
    }

    /// Performs a single-finger touch drag from `from` to `to`.
    pub fn touch_drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.send(InputEvent::Touch {
            id: 1,
            phase: TouchPhaseKind::Started,
            x: from.0,
            y: from.1,
        });
        self.send(InputEvent::Touch {
            id: 1,
            phase: TouchPhaseKind::Moved,
            x: to.0,
            y: to.1,
        });
        self.send(InputEvent::Touch {
            id: 1,
            phase: TouchPhaseKind::Ended,
            x: to.0,
            y: to.1,
        });
    }

    /// Lets `dt_secs` pass without waiting: advances [`UiArena::now`] and the animation clock (in
    /// ≤ 50 ms steps) and re-renders. On the way it delivers the messages of
    /// [`AppHandle::dispatch_after`] and [`AppHandle::dispatch_every`] and draws the frames of
    /// [`UiArena::redraw_after`], each at its time.
    pub fn advance(&mut self, dt_secs: f32) {
        let mut left = dt_secs.max(0.0);
        let end = self.host.now() + Duration::from_secs_f32(left);
        loop {
            self.host.run_work();
            let due = self
                .host
                .next_alarm()
                .into_iter()
                .chain(self.arena().redraw_at);
            let due = due.min().filter(|&at| at <= end);
            let at = due.unwrap_or(end).max(self.host.now());
            let mut step = due.map_or(left, |_| (at - self.host.now()).as_secs_f32().min(left));
            left -= step;
            while step > 0.0 {
                self.windows[0].arena.step_animations(step.min(0.05));
                step -= step.min(0.05);
            }
            self.host.set_now(at);
            self.run_messages();
            self.render();
            if due.is_none() {
                break;
            }
        }
    }

    /// Returns all nodes in the primary window carrying accessible `role`.
    #[must_use]
    pub fn find_by_role(&self, role: AccessRole) -> Vec<NodeId> {
        self.arena()
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(id, n)| n.accessible.as_ref().filter(|a| a.role == role).map(|_| id))
            .collect()
    }

    /// Finds the first node whose accessible label or text content equals `label`.
    #[must_use]
    pub fn find_by_label(&self, label: &str) -> Option<NodeId> {
        self.arena().nodes.iter().enumerate().find_map(|(id, n)| {
            if n.accessible.as_ref().is_some_and(|a| a.label == label) {
                return Some(id);
            }
            if let NodeKind::Text { content, .. } = &n.kind
                && content == label
            {
                return Some(id);
            }
            None
        })
    }

    /// Finds the first node matching both accessible `role` and `label`.
    #[must_use]
    pub fn find_by_role_and_label(&self, role: AccessRole, label: &str) -> Option<NodeId> {
        self.arena().nodes.iter().enumerate().find_map(|(id, n)| {
            n.accessible
                .as_ref()
                .filter(|a| a.role == role && a.label == label)
                .map(|_| id)
        })
    }

    /// Returns the laid-out logical bounds of `id`, if it exists.
    #[must_use]
    pub fn node_bounds(&self, id: NodeId) -> Option<Rect> {
        self.arena().nodes.get(id).map(|n| n.computed_bounds)
    }

    /// Returns all text leaf strings in the primary window in build order.
    #[must_use]
    pub fn texts(&self) -> Vec<String> {
        self.arena()
            .nodes
            .iter()
            .filter_map(|n| match &n.kind {
                NodeKind::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect()
    }

    /// The text on the simulated clipboard as of the last input, or `""` when it holds something
    /// else. See also [`Self::clipboard_content`].
    #[must_use]
    pub fn clipboard(&self) -> &str {
        self.windows.first().map_or("", |w| w.clipboard.as_str())
    }
}
