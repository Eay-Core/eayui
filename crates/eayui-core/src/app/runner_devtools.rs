//! Connects the developer overlay and the window of its panel to events and frames (#249, #251).

use super::EayApp;
use super::runner::{EayWindowRunner, physical_to_logical};
use super::runner_input::cursor_style_to_winit;
use super::window_state::WindowState;
#[cfg(not(target_arch = "wasm32"))]
use super::{WindowConfig, WindowKey, window_state::close};
use crate::element::CursorStyle;
#[cfg(not(target_arch = "wasm32"))]
use crate::element::NodeId;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::keyboard::{Key, NamedKey};
#[cfg(not(target_arch = "wasm32"))]
use winit::{event_loop::ActiveEventLoop, window::WindowId};

fn wheel_pixels(delta: MouseScrollDelta, scale_factor: f32) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y * 42.0,
        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / scale_factor.max(0.1),
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Stores the frame's snapshot, then draws the overlay on top of it.
    pub(super) fn emit_devtools(&mut self, win: &mut WindowState) {
        #[cfg(not(target_arch = "wasm32"))]
        if win.inspects.is_some() {
            return;
        }
        win.recorder
            .emit_done(&mut win.arena, &win.draw_list, &self.text_engine);
        if let Some(frame) = win.arena.inspect_snapshot()
            && let Err(err) = win.overlay.emit(
                frame,
                win.scale_factor,
                &mut self.text_engine,
                &mut win.draw_list,
            )
        {
            // A broken overlay must not take the app down with it.
            debug_assert!(false, "devtools overlay layout failed: {err}");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if win.overlay.is_detached() {
            for panel in self
                .windows
                .values()
                .filter(|w| w.inspects == Some(win.key))
            {
                panel.request_redraw();
            }
        }
        win.recorder.skip_overlay();
    }

    /// Gives the overlay a pointer or touch event. Returns `true` when the app must not see it.
    pub(super) fn devtools_event(&mut self, win: &mut WindowState, event: &WindowEvent) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(inspected) = win.inspects {
            return self.panel_window_event(win, inspected, event);
        }
        let consumed = match event {
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = physical_to_logical(position.x, position.y, win.scale_factor);
                if win
                    .overlay
                    .pointer_moved(win.arena.inspect_snapshot(), x, y)
                {
                    win.request_redraw();
                }
                if !win.overlay.owns_pointer(x) {
                    return false;
                }
                win.cursor_pos = (x, y);
                // The app sees the pointer leave, so nothing under the overlay stays hovered.
                win.arena.pointer.pos = None;
                win.arena.hovered_action = None;
                if win.arena.hovered_node.take().is_some() {
                    win.request_redraw();
                }
                let cursor = if win.overlay.on_grip(x) {
                    CursorStyle::ColResize
                } else {
                    CursorStyle::Default
                };
                if win.last_cursor != cursor {
                    win.last_cursor = cursor;
                    win.window.set_cursor(cursor_style_to_winit(cursor));
                }
                return true;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = win.cursor_pos;
                win.overlay
                    .wheel(x, y, wheel_pixels(*delta, win.scale_factor))
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && win.overlay.wants_text()
                    && !crate::is_primary_modifier(self.modifiers) =>
            {
                match (&event.logical_key, &event.text) {
                    (Key::Character(_) | Key::Named(NamedKey::Space), Some(text)) => {
                        win.overlay.typed(text)
                    }
                    _ => false,
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (x, y) = win.cursor_pos;
                win.overlay.pressed(win.arena.inspect_snapshot(), x, y)
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => win.overlay.released(),
            WindowEvent::Touch(touch) => match touch.phase {
                TouchPhase::Started => {
                    let (x, y) =
                        physical_to_logical(touch.location.x, touch.location.y, win.scale_factor);
                    win.overlay.pressed(win.arena.inspect_snapshot(), x, y)
                }
                TouchPhase::Moved => {
                    let (x, y) =
                        physical_to_logical(touch.location.x, touch.location.y, win.scale_factor);
                    let held = win.overlay.holds_press();
                    if held {
                        win.overlay
                            .pointer_moved(win.arena.inspect_snapshot(), x, y);
                    }
                    held
                }
                TouchPhase::Ended | TouchPhase::Cancelled => win.overlay.released(),
            },
            _ => false,
        };
        if consumed {
            win.request_redraw();
        }
        consumed
    }
}

/// The panel in a window of its own. The app never hears of that window: it has a
/// [`WindowState`] like any other, but shows the panel of the window it inspects.
#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> EayWindowRunner<A> {
    /// Opens a window for every panel that wants one, and closes those no longer wanted.
    pub(super) fn sync_panel_windows(&mut self, event_loop: &ActiveEventLoop) {
        let wanted: Vec<WindowKey> = self
            .windows
            .values()
            .filter(|w| w.overlay.is_detached())
            .map(|w| w.key)
            .collect();
        let stale: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, w)| w.inspects.is_some_and(|key| !wanted.contains(&key)))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            if let Some(panel) = self.windows.remove(&id) {
                close(panel);
            }
        }
        for inspected in wanted {
            if self.windows.values().any(|w| w.inspects == Some(inspected)) {
                continue;
            }
            let key = WindowKey::next();
            let config = WindowConfig {
                title: Some(format!("DevTools: {}", self.app.title())),
                width: 420.0,
                height: 760.0,
                min_size: Some((260.0, 300.0)),
                ..Default::default()
            };
            self.open_secondary_window(event_loop, key, config);
            if let Some(panel) = self.window_mut(key) {
                panel.inspects = Some(inspected);
            } else if let Some(app) = self.window_mut(inspected) {
                // It could not open: do not try again on every event.
                app.overlay.close_panel();
            }
        }
    }

    fn window_mut(&mut self, key: WindowKey) -> Option<&mut WindowState> {
        self.windows.values_mut().find(|w| w.key == key)
    }

    /// The close button of a panel's window. Returns `false` for the app's windows.
    pub(super) fn close_panel_of(&mut self, id: WindowId) -> bool {
        let Some(inspected) = self.windows.get(&id).and_then(|w| w.inspects) else {
            return false;
        };
        if let Some(app) = self.window_mut(inspected) {
            app.overlay.close_panel();
            app.request_redraw();
        }
        true
    }

    pub(super) fn panel_window_view(
        &mut self,
        win: &mut WindowState,
        inspected: WindowKey,
    ) -> NodeId {
        let viewport = (win.arena.viewport_width, win.arena.viewport_height);
        if let Some(app) = self.window_mut(inspected)
            && let Some(frame) = app.arena.inspect.as_deref()
        {
            return app
                .overlay
                .draw_panel_window(&mut win.arena, frame, viewport);
        }
        crate::element::div().build(&mut win.arena)
    }

    /// Gives the panel an event of its window. Returns `false` for those every window handles
    /// the same way.
    fn panel_window_event(
        &mut self,
        win: &mut WindowState,
        inspected: WindowKey,
        event: &WindowEvent,
    ) -> bool {
        if matches!(
            event,
            WindowEvent::RedrawRequested
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleFactorChanged { .. }
                | WindowEvent::ModifiersChanged(_)
        ) {
            return false;
        }
        let shortcut = crate::is_primary_modifier(self.modifiers);
        let Some(app) = self.window_mut(inspected) else {
            return true;
        };
        let Some(panel) = app.overlay.panel_window() else {
            return true;
        };
        let changed = match event {
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = physical_to_logical(position.x, position.y, win.scale_factor);
                win.cursor_pos = (x, y);
                panel.pointer_moved(x, y)
            }
            WindowEvent::CursorLeft { .. } => panel.pointer_moved(-1.0, -1.0),
            WindowEvent::MouseWheel { delta, .. } => {
                panel.wheel(win.cursor_pos.1, wheel_pixels(*delta, win.scale_factor));
                true
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                app.overlay.press_panel(win.cursor_pos.0, win.cursor_pos.1);
                true
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match (&event.logical_key, &event.text) {
                    (Key::Character(_) | Key::Named(NamedKey::Space), Some(text))
                        if panel.wants_text() && !shortcut =>
                    {
                        panel.typed(text);
                        true
                    }
                    (Key::Named(key), _) => app.overlay.key(*key, true),
                    _ => false,
                }
            }
            _ => false,
        };
        if changed {
            // The app's window outlines the row that is selected or under the pointer, and its
            // frame redraws this window.
            app.request_redraw();
        }
        true
    }
}
