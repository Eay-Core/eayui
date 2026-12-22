//! Native AccessKit bridge: per-window adapters, OS requests, and tree publishing.
//!
//! Adapters are created while each window is still hidden, as AccessKit requires.
//! Publishing is lazy: [`publish`] builds a tree only while an assistive technology
//! is listening, so an app without one pays nothing beyond the adapter.

use super::EayApp;
use super::access_tree::{action_of, build_tree};
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::UiArena;
use accesskit::{Action as AkAction, ActionRequest};
use accesskit_winit::{Adapter, Event, WindowEvent as AccessEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

/// Creates the AccessKit adapter for a window that is still hidden.
pub(super) fn attach<A: EayApp>(
    runner: &EayWindowRunner<A>,
    event_loop: &ActiveEventLoop,
    window: &Window,
) -> Adapter {
    Adapter::with_event_loop_proxy(event_loop, window, runner.access_proxy.clone())
}

/// Publishes the current arena as the window's accessibility tree, if one is listening.
pub(super) fn publish(access: &mut Option<Adapter>, arena: &UiArena, window: &Window) {
    if let Some(adapter) = access {
        adapter.update_if_active(|| build_tree(arena, &window.title()));
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Routes an AccessKit event from the event loop to its window.
    pub(super) fn handle_access_event(&mut self, event: Event) {
        let id = event.window_id;
        match event.window_event {
            AccessEvent::InitialTreeRequested => {
                self.with_window(id, |_, win| {
                    publish(&mut win.access, &win.arena, &win.window);
                });
            }
            AccessEvent::ActionRequested(request) => {
                self.with_window(id, |s, win| s.handle_access_request(win, request));
            }
            AccessEvent::AccessibilityDeactivated => {}
        }
    }

    /// Applies an assistive-technology request to the same paths as pointer and keyboard input.
    fn handle_access_request(&mut self, win: &mut WindowState, request: ActionRequest) {
        let Some(action) = action_of(request.target_node) else {
            return;
        };
        let mapped = match (&request.action, &request.data) {
            (AkAction::Focus, _) => Some(crate::AccessRequest::Focus),
            (AkAction::Click, _) => Some(crate::AccessRequest::Click),
            (AkAction::SetValue, Some(accesskit::ActionData::Value(v))) => {
                Some(crate::AccessRequest::SetValue(v.to_string()))
            }
            (AkAction::Increment, _) => Some(crate::AccessRequest::Step(true)),
            (AkAction::Decrement, _) => Some(crate::AccessRequest::Step(false)),
            _ => None,
        };
        if let Some(req) = mapped
            && self.apply_access_request(win, action, &req)
        {
            win.request_redraw();
            return;
        }
        match request.action {
            AkAction::Focus => {
                win.arena.keyboard_focus_action = Some(action);
                win.arena.keyboard_focus_visible = true;
                win.arena.reveal_focused_node();
            }
            AkAction::Click => self.dispatch_action(win, action),
            _ => return,
        }
        win.request_redraw();
    }
}
