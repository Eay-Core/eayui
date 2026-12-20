//! Native IME integration: the OS input method is enabled only while a text field has
//! focus, its composing text goes to the focused field, and the candidate window is
//! placed at the caret.

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::Ime;

impl<A: EayApp> EayWindowRunner<A> {
    /// Feeds an IME event to the focused text field: composing text is shown at the
    /// caret, and committed text is applied to the field once.
    pub(super) fn handle_ime(&mut self, win: &mut WindowState, ime: Ime) {
        match ime {
            Ime::Preedit(text, cursor) => {
                if win.arena.auto_field_set_preedit(&text, cursor) {
                    win.request_redraw();
                }
            }
            Ime::Commit(text) => {
                if win.arena.auto_field_commit_preedit(&text) {
                    self.flush_auto_field_events(win);
                    win.request_redraw();
                }
            }
            Ime::Disabled => {
                if win.arena.auto_field_cancel_preedit() {
                    win.request_redraw();
                }
            }
            Ime::Enabled => {}
        }
    }

    /// Enables the input method while a text field has focus, and positions the
    /// candidate window next to the field's caret.
    pub(super) fn sync_ime(&mut self, win: &mut WindowState) {
        win.arena.auto_field_drop_stale_preedit();
        let focused = win.arena.focused_auto_field();
        let allowed = focused.is_some();
        if allowed != win.ime_allowed {
            win.window.set_ime_allowed(allowed);
            win.ime_allowed = allowed;
        }
        let Some(key) = focused else {
            return;
        };
        let Some(caret) = win.arena.auto_field_display_caret(key) else {
            return;
        };
        if let Some((stops, origin_x, origin_y)) = self.auto_field_stops(win, key) {
            let Some(stop) = stops.get(caret.min(stops.len().saturating_sub(1))) else {
                return;
            };
            win.window.set_ime_cursor_area(
                LogicalPosition::new(f64::from(origin_x + stop.x), f64::from(origin_y + stop.top)),
                LogicalSize::new(1.0, f64::from(stop.height)),
            );
        }
    }
}
