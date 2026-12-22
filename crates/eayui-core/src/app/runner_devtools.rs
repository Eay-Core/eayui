//! Connects the developer overlay to window events and frames (#249).

use super::EayApp;
use super::runner::{EayWindowRunner, physical_to_logical};
use super::runner_input::cursor_style_to_winit;
use super::window_state::WindowState;
use crate::element::CursorStyle;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::keyboard::{Key, NamedKey};

impl<A: EayApp> EayWindowRunner<A> {
    /// Stores the frame's snapshot, then draws the overlay on top of it.
    pub(super) fn emit_devtools(&mut self, win: &mut WindowState) {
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
        win.recorder.skip_overlay();
    }

    /// Gives the overlay a pointer or touch event. Returns `true` when the app must not see it.
    pub(super) fn devtools_event(&mut self, win: &mut WindowState, event: &WindowEvent) -> bool {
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
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 42.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / win.scale_factor.max(0.1),
                };
                win.overlay.wheel(x, y, dy)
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
