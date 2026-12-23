//! Headless UI test harness that drives an [`EayApp`] without a window or GPU (#192).
//!
//! ```ignore
//! use eayui_core::{AccessRole, TestHarness};
//!
//! let mut harness = TestHarness::new(MyApp::default());
//! assert!(harness.click("Save"));
//! assert!(harness.find_by_role_and_label(AccessRole::Status, "Saved").is_some());
//! ```

use super::input_state::{
    InputEvent, PointerButton, TouchPhaseKind, WindowInput, process_input_event,
};
use super::window_state::WindowKey;
use super::{DroppedFile, EayApp};
use crate::element::{AccessRole, NodeId, NodeKind, Rect, UiArena};
use crate::layout::compute_layout;
use crate::text::TextEngine;
use winit::keyboard::{ModifiersState, NamedKey};

/// Drives an [`EayApp`] headlessly in plain `cargo test` with real layout,
/// hit-testing, focus order, touch gestures, shortcuts, and multi-window state.
pub struct TestHarness<A: EayApp> {
    app: A,
    windows: Vec<WindowInput>,
    text_engine: TextEngine,
    modifiers: ModifiersState,
    width: f32,
    height: f32,
    next_window_id: u64,
}

impl<A: EayApp> TestHarness<A> {
    /// Creates a harness with a `1280×800` logical viewport and renders the first frame.
    pub fn new(app: A) -> Self {
        Self::with_size(app, 1280.0, 800.0)
    }

    /// Creates a harness with a custom logical viewport size and renders the first frame.
    pub fn with_size(app: A, width: f32, height: f32) -> Self {
        let mut text_engine = TextEngine::new();
        let _ = app.register_fonts(&mut crate::text::FontRegistry::new(&mut text_engine));
        let arena = UiArena {
            viewport_width: width,
            viewport_height: height,
            ..UiArena::default()
        };
        let main = WindowInput::new(WindowKey::MAIN, arena);
        let mut harness = Self {
            app,
            windows: vec![main],
            text_engine,
            modifiers: ModifiersState::empty(),
            width,
            height,
            next_window_id: 1,
        };
        harness.render();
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

    /// Primary window's [`UiArena`].
    #[must_use]
    pub fn arena(&self) -> &UiArena {
        &self.windows[0].arena
    }

    /// Mutable reference to the primary window's [`UiArena`].
    pub fn arena_mut(&mut self) -> &mut UiArena {
        &mut self.windows[0].arena
    }

    /// Opens a secondary window, renders it once, and returns its [`WindowKey`].
    pub fn open_window(&mut self) -> WindowKey {
        let id = self.next_window_id;
        self.next_window_id += 1;
        let key = WindowKey::from_raw(id);
        let arena = UiArena {
            viewport_width: self.width,
            viewport_height: self.height,
            ..UiArena::default()
        };
        self.windows.push(WindowInput::new(key, arena));
        self.render_window(key);
        key
    }

    /// Closes a secondary window and notifies [`EayApp::on_window_closed`].
    pub fn close_window(&mut self, key: WindowKey) {
        if key.is_main() {
            return;
        }
        if let Some(pos) = self.windows.iter().position(|w| w.key == key) {
            self.windows.remove(pos);
            self.app.on_window_closed(key);
        }
    }

    /// Returns `true` if window `key` has been marked dirty since its last render.
    #[must_use]
    pub fn window_dirty(&self, key: WindowKey) -> bool {
        self.windows
            .iter()
            .find(|w| w.key == key)
            .is_some_and(|w| w.dirty)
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
        let theme = *self.app.theme();
        let win = &mut self.windows[idx];
        win.arena.clear();
        win.arena.viewport_width = self.width;
        win.arena.viewport_height = self.height;
        win.arena.motion = theme.motion;
        win.arena.solid_surface = theme.colors.elevated;
        self.app.on_frame(&mut win.arena, &theme);
        let root = if key.is_main() {
            self.app.view(&mut win.arena, &theme)
        } else {
            self.app.view_for_window(key, &mut win.arena, &theme)
        };
        let _ = compute_layout(
            &mut win.arena,
            root,
            self.width,
            self.height,
            &mut self.text_engine,
        );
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
        if out.dirty {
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
        self.click_at(
            bounds.x + bounds.width * 0.5,
            bounds.y + bounds.height * 0.5,
        );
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

    /// Advances the animation clock by `dt_secs` (in ≤ 50 ms steps) and re-renders.
    pub fn advance(&mut self, mut dt_secs: f32) {
        while dt_secs > 0.0 {
            let step = dt_secs.min(0.05);
            self.windows[0].arena.step_animations(step);
            dt_secs -= step;
        }
        self.render();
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

    /// Returns the simulated clipboard contents of the primary window (e.g. after `Cmd/Ctrl+C`).
    #[must_use]
    pub fn clipboard(&self) -> &str {
        self.windows.first().map_or("", |w| w.clipboard.as_str())
    }
}
