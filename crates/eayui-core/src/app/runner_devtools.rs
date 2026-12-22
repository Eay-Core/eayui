//! Connects the developer overlay to window events and frames (#249).

use super::EayApp;
use super::runner::{EayWindowRunner, physical_to_logical};
use super::window_state::WindowState;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};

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
            WindowEvent::CursorMoved { position, .. } if win.overlay.picking() => {
                win.cursor_pos = physical_to_logical(position.x, position.y, win.scale_factor);
                let (x, y) = win.cursor_pos;
                if win
                    .overlay
                    .pointer_moved(win.arena.inspect_snapshot(), x, y)
                {
                    win.request_redraw();
                }
                return true;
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
                TouchPhase::Moved => win.overlay.holds_press(),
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
