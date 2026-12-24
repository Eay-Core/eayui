//! Plain-event input processor decoupled from `winit` and the GPU (#192).
//!
//! Both [`super::TestHarness`] and headless unit tests drive [`process_input_event`]
//! with [`InputEvent`] values, exercising the same hit-testing, press/release
//! matching (#172), touch gesture slop (#170), shortcut routing (#174), and
//! uncontrolled text-field editing as the live window runner.

use super::EayApp;
use super::input_state_keys::{handle_named_key, handle_shortcut, handle_touch};
use super::runner_touch::{TouchState, should_activate_release};
use super::window_state::WindowKey;
use crate::element::{ActionId, DragOutcome, Rect, ScrollId, UiArena};
use crate::text::TextEngine;
use winit::keyboard::{ModifiersState, NamedKey};

/// Mouse button for [`InputEvent::PointerDown`] and [`InputEvent::PointerUp`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    /// Primary (left) mouse button.
    Left,
    /// Secondary (right) mouse button.
    Right,
}

/// Phase of a single-finger touch gesture in [`InputEvent::Touch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchPhaseKind {
    /// Finger touched the surface.
    Started,
    /// Finger moved while touching.
    Moved,
    /// Finger lifted cleanly.
    Ended,
    /// OS cancelled the gesture (e.g. palm rejection or system gesture).
    Cancelled,
}

/// Plain UI input event independent of `winit::event::WindowEvent` and GPU state.
#[derive(Debug, Clone, PartialEq)]
pub enum InputEvent {
    /// Logical pointer position moved to `(x, y)`.
    PointerMove {
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Pointer left the window surface.
    PointerLeave,
    /// Mouse button pressed at the current pointer position.
    PointerDown {
        /// Button that was pressed.
        button: PointerButton,
    },
    /// Mouse button released at the current pointer position.
    PointerUp {
        /// Button that was released.
        button: PointerButton,
    },
    /// Mouse wheel or trackpad scroll in logical pixels.
    Wheel {
        /// Horizontal scroll delta (positive = scroll left / content right).
        dx: f32,
        /// Vertical scroll delta (positive = scroll up / content down).
        dy: f32,
    },
    /// Single-finger touch event in logical coordinates.
    Touch {
        /// Finger identifier.
        id: u64,
        /// Gesture phase.
        phase: TouchPhaseKind,
        /// Logical X coordinate.
        x: f32,
        /// Logical Y coordinate.
        y: f32,
    },
    /// Named key pressed (e.g. `Enter`, `Tab`, `Escape`, `Backspace`, arrows).
    KeyNamed {
        /// Named key.
        key: NamedKey,
        /// Active keyboard modifiers.
        modifiers: ModifiersState,
    },
    /// Character key pressed, optionally with modifiers (shortcuts) or typed text.
    KeyChar {
        /// Logical key character (e.g. `"k"`, `"s"`, `"a"`).
        ch: String,
        /// Text produced by the key press, if any.
        text: Option<String>,
        /// Active keyboard modifiers.
        modifiers: ModifiersState,
    },
    /// Plain UTF-8 text typed directly (e.g. from IME or test helper).
    Text(String),
}

/// Result of processing one [`InputEvent`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputOutcome {
    /// `true` when the window needs a redraw / view rebuild.
    pub dirty: bool,
    /// `true` when an `&mut self` callback ran on the app (sibling windows should redraw).
    pub app_mutated: bool,
}

/// Per-window input state decoupled from OS window and GPU handles.
pub(crate) struct WindowInput {
    pub(crate) key: WindowKey,
    pub(crate) arena: UiArena,
    pub(crate) cursor_pos: (f32, f32),
    pub(crate) drag_target: Option<(ActionId, Rect)>,
    /// Source of a drag out of the window.
    pub(crate) drag_out: Option<ActionId>,
    pub(crate) auto_field_drag: Option<u64>,
    pub(crate) scrollbar_drag: Option<(ScrollId, Rect, f32, f32, f32)>,
    pub(crate) touch: Option<TouchState>,
    pub(crate) right_press_action: Option<ActionId>,
    pub(crate) dirty: bool,
    pub(crate) clipboard: String,
    /// Whether this event copied text to `clipboard`.
    pub(crate) copied: bool,
}

impl WindowInput {
    pub(crate) fn new(key: WindowKey, arena: UiArena) -> Self {
        Self {
            key,
            arena,
            cursor_pos: (0.0, 0.0),
            drag_target: None,
            drag_out: None,
            auto_field_drag: None,
            scrollbar_drag: None,
            touch: None,
            right_press_action: None,
            dirty: true,
            clipboard: String::new(),
            copied: false,
        }
    }

    pub(super) fn copy(&mut self, text: String) {
        self.clipboard = text;
        self.copied = true;
    }
}

/// Processes a single plain [`InputEvent`] against `app` and `win`.
pub(crate) fn process_input_event<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    text_engine: &mut TextEngine,
    modifiers: &mut ModifiersState,
    event: InputEvent,
) -> InputOutcome {
    let mut out = InputOutcome::default();
    match event {
        InputEvent::PointerMove { x, y } => {
            handle_pointer_move(app, win, text_engine, x, y, &mut out);
        }
        InputEvent::PointerLeave => {
            let had_hover = win.arena.pointer.pos.is_some()
                || win.arena.hovered_node.is_some()
                || win.arena.hovered_action.is_some()
                || win.arena.pointer.was_in_tracked;
            win.arena.pointer.pos = None;
            win.arena.pointer.was_in_tracked = false;
            win.arena.hovered_scrollbar = None;
            win.arena.hovered_node = None;
            win.arena.hovered_action = None;
            if had_hover {
                out.dirty = true;
            }
        }
        InputEvent::PointerDown {
            button: PointerButton::Left,
        } => {
            handle_left_down(app, win, text_engine, *modifiers, &mut out);
        }
        InputEvent::PointerUp {
            button: PointerButton::Left,
        } => {
            handle_left_up(app, win, text_engine, *modifiers, &mut out);
        }
        InputEvent::PointerDown {
            button: PointerButton::Right,
        } => {
            win.right_press_action = win
                .arena
                .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
        }
        InputEvent::PointerUp {
            button: PointerButton::Right,
        } => {
            let pressed = win.right_press_action.take();
            let hit = win
                .arena
                .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
            if let Some(action) = should_activate_release(pressed, hit) {
                win.arena.context_menu_anchor = Some(win.cursor_pos);
                dispatch_action(app, win, *modifiers, action, &mut out);
                out.dirty = true;
            }
        }
        InputEvent::Wheel { mut dx, mut dy } => {
            if modifiers.shift_key() && dx.abs() < 0.1 && dy.abs() > 0.01 {
                dx = dy;
                dy = 0.0;
            }
            let mut changed = false;
            if dx.abs() > 0.01 {
                changed |= win
                    .arena
                    .scroll_by_x(win.cursor_pos.0, win.cursor_pos.1, dx);
            }
            if dy.abs() > 0.01 {
                changed |= win
                    .arena
                    .scroll_page(win.cursor_pos.0, win.cursor_pos.1, dy);
            }
            if changed {
                out.dirty = true;
            }
        }
        InputEvent::Touch { id, phase, x, y } => {
            handle_touch(app, win, text_engine, *modifiers, id, phase, x, y, &mut out);
        }
        InputEvent::KeyNamed { key, modifiers: m } => {
            *modifiers = m;
            handle_named_key(app, win, m, key, &mut out);
            out.dirty = true;
        }
        InputEvent::KeyChar {
            ch,
            text,
            modifiers: m,
        } => {
            *modifiers = m;
            if m.super_key() || m.control_key() {
                handle_shortcut(app, win, m, &ch, &mut out);
            } else if let Some(txt) = text
                && !win.arena.auto_field_insert(&txt)
            {
                app.on_text_input(&txt);
                out.app_mutated = true;
            }
            out.dirty = true;
        }
        InputEvent::Text(txt) => {
            if !win.arena.auto_field_insert(&txt) {
                app.on_text_input(&txt);
                out.app_mutated = true;
            }
            out.dirty = true;
        }
    }
    flush_auto_field_events(app, win, &mut out);
    if out.dirty {
        win.dirty = true;
    }
    out
}

pub(super) fn auto_field_index_at(
    win: &WindowInput,
    text_engine: &mut TextEngine,
    key: u64,
    x: f32,
    y: f32,
) -> usize {
    let Some(node) = win
        .arena
        .auto_field_text_node(key)
        .and_then(|n| win.arena.nodes.get(n))
    else {
        return usize::MAX;
    };
    let b = node.computed_bounds;
    let stops = text_engine.node_caret_stops(node);
    if stops.is_empty() {
        return usize::MAX;
    }
    crate::text::caret_index_at(&stops, x - b.x, y - b.y)
}

pub(super) fn dispatch_action<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    modifiers: ModifiersState,
    action: ActionId,
    out: &mut InputOutcome,
) {
    let action = win.arena.shift_alternate(action, modifiers.shift_key());
    if win.arena.auto_field_wrap_apply(action) || win.arena.auto_field_clear_apply(action) {
        flush_auto_field_events(app, win, out);
    } else if !win.arena.auto_state_action(action)
        && super::deliver::action(app, &win.arena, action)
    {
        out.app_mutated = true;
    }
}

fn flush_auto_field_events<A: EayApp>(app: &mut A, win: &mut WindowInput, out: &mut InputOutcome) {
    if let Some((blurred, focused, action)) = win.arena.take_auto_field_focus_change() {
        if let Some(field) = blurred {
            app.on_field_focus(field, false);
            out.app_mutated = true;
        }
        if let Some(field) = focused {
            if let Some(action) = action
                && super::deliver::action(app, &win.arena, action)
            {
                out.app_mutated = true;
            }
            app.on_field_focus(field, true);
            out.app_mutated = true;
        }
    }
    for (field, text) in win.arena.take_auto_field_changes() {
        app.on_field_change(field, &text);
        out.app_mutated = true;
    }
    if let Some((field, action)) = win.arena.take_auto_field_submit() {
        app.on_field_submit(field);
        out.app_mutated = true;
        if let Some(action) = action
            && super::deliver::action(app, &win.arena, action)
        {
            out.app_mutated = true;
        }
    }
}

fn handle_pointer_move<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    text_engine: &mut TextEngine,
    cx: f32,
    cy: f32,
    out: &mut InputOutcome,
) {
    win.cursor_pos = (cx, cy);
    win.arena.pointer.pos = Some((cx, cy));
    if let Some(key) = win.auto_field_drag {
        let index = auto_field_index_at(win, text_engine, key, cx, cy);
        win.arena.auto_field_drag(key, index);
        out.dirty = true;
        return;
    }
    if let Some((scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)) = win.scrollbar_drag {
        let travel = (track.height - thumb_h).max(1.0);
        let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
        let next_offset = ratio * max_scroll_y;
        win.arena.set_scroll_offset(scroll_id, next_offset);
        win.arena
            .visual_scroll_offsets
            .insert(scroll_id, next_offset);
        out.dirty = true;
        return;
    }
    if let Some((action_id, bounds)) = win.drag_target {
        win.arena.update_drag(cx, cy);
        let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
        let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
        if !win.arena.auto_state_drag(action_id, rx)
            && super::deliver::drag(app, &win.arena, action_id, rx, ry)
        {
            out.app_mutated = true;
        }
        out.dirty = true;
        return;
    }
    if let Some(held) = win.arena.take_drag_out((cx, cy)) {
        win.drag_out = Some(held.source);
        out.dirty = true;
        return;
    }
    let hit_sb = win.arena.hit_test_scrollbar(cx, cy).map(|(sid, ..)| sid);
    let hit = win.arena.hit_test_node(cx, cy);
    let hit_node = hit.map(|(n, _)| n);
    let hit_action = hit.and_then(|(_, a)| a);
    let in_tracked = win.arena.pointer.contains_any(cx, cy);
    let tracked_changed = in_tracked || win.arena.pointer.was_in_tracked;
    win.arena.pointer.was_in_tracked = in_tracked;
    if hit_sb != win.arena.hovered_scrollbar
        || hit_node != win.arena.hovered_node
        || hit_action != win.arena.hovered_action
        || tracked_changed
    {
        win.arena.hovered_scrollbar = hit_sb;
        win.arena.hovered_node = hit_node;
        win.arena.hovered_action = hit_action;
        out.dirty = true;
    }
}

fn handle_left_down<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    text_engine: &mut TextEngine,
    modifiers: ModifiersState,
    out: &mut InputOutcome,
) {
    let (cx, cy) = win.cursor_pos;
    if modifiers.control_key()
        && let Some(ctx_action) = win.arena.hit_test_context_menu(cx, cy)
    {
        win.right_press_action = Some(ctx_action);
        return;
    }
    if let Some((scroll_id, track, thumb, max_scroll_y)) = win.arena.hit_test_scrollbar(cx, cy) {
        let grab_offset_y = if cy >= thumb.y && cy <= thumb.y + thumb.height {
            cy - thumb.y
        } else {
            thumb.height * 0.5
        };
        let travel = (track.height - thumb.height).max(1.0);
        let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
        let next_offset = ratio * max_scroll_y;
        win.arena.set_scroll_offset(scroll_id, next_offset);
        win.arena
            .visual_scroll_offsets
            .insert(scroll_id, next_offset);
        win.arena.active_scrollbar = Some(scroll_id);
        win.scrollbar_drag = Some((scroll_id, track, thumb.height, max_scroll_y, grab_offset_y));
        out.dirty = true;
        return;
    }
    if let Some((node_id, action_id, bounds)) = win.arena.hit_test_drag(cx, cy) {
        win.arena.active_node = Some(node_id);
        win.arena.active_action = Some(action_id);
        win.drag_target = Some((action_id, bounds));
        win.arena.drag = Some(crate::DragSession {
            source: action_id,
            source_bounds: bounds,
            start: (cx, cy),
            pos: (cx, cy),
            target: None,
            target_bounds: None,
        });
        let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
        let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
        if !win.arena.auto_state_drag(action_id, rx)
            && super::deliver::drag(app, &win.arena, action_id, rx, ry)
        {
            out.app_mutated = true;
        }
        out.dirty = true;
        return;
    }
    let hit = win.arena.hit_test_node(cx, cy);
    if let Some(key) = hit.and_then(|(_, a)| a).and_then(crate::auto_field_of) {
        let index = auto_field_index_at(win, text_engine, key, cx, cy);
        win.arena
            .auto_field_press(key, index, modifiers.shift_key());
        win.auto_field_drag = Some(key);
    } else {
        win.arena.hold_drag_source((cx, cy));
    }
    win.arena.active_node = hit.map(|(n, _)| n);
    win.arena.active_action = hit
        .and_then(|(_, a)| a)
        .or_else(|| crate::text::rich::hit_test_rich_link(&win.arena, text_engine, cx, cy));
    if win.arena.active_node.is_some() || win.arena.active_action.is_some() {
        out.dirty = true;
    }
}

fn handle_left_up<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    text_engine: &mut TextEngine,
    modifiers: ModifiersState,
    out: &mut InputOutcome,
) {
    if let Some(pressed) = win.right_press_action.take() {
        let hit = win
            .arena
            .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
        if let Some(action) = should_activate_release(Some(pressed), hit) {
            win.arena.context_menu_anchor = Some(win.cursor_pos);
            dispatch_action(app, win, modifiers, action, out);
            out.dirty = true;
        }
        return;
    }
    if win.auto_field_drag.take().is_some() {
        win.arena.active_node = None;
        win.arena.active_action = None;
        out.dirty = true;
        return;
    }
    if win.scrollbar_drag.take().is_some() {
        win.arena.active_scrollbar = None;
        out.dirty = true;
        return;
    }
    if let Some((action_id, _)) = win.drag_target.take() {
        win.arena.active_node = None;
        win.arena.active_action = None;
        let (cx, cy) = win.cursor_pos;
        let drop = win.arena.update_drag(cx, cy);
        if drop.is_some() {
            win.arena.last_drop = drop;
        }
        win.arena.drag = None;
        if super::deliver::drag_end(app, &win.arena, action_id, drop) {
            out.app_mutated = true;
        }
        out.dirty = true;
        return;
    }
    win.arena.release_drag_source();
    if let Some(source) = win.drag_out.take() {
        // No system takes part in a test: another app is wherever the window is not.
        let outcome = if win.arena.in_viewport(win.cursor_pos) {
            DragOutcome::Cancelled
        } else {
            DragOutcome::Dropped
        };
        if let Some(msg) = win.arena.message_for(source) {
            app.on_drag_out(msg, outcome);
            out.app_mutated = true;
        }
        out.dirty = true;
        return;
    }
    let pressed = win.arena.active_action.take();
    let repeated = pressed.is_some_and(|a| win.arena.repeat_fired_for(a));
    win.arena.clear_repeat_hold();
    win.arena.active_node = None;
    let hit = win
        .arena
        .hit_test(win.cursor_pos.0, win.cursor_pos.1)
        .or_else(|| {
            crate::text::rich::hit_test_rich_link(
                &win.arena,
                text_engine,
                win.cursor_pos.0,
                win.cursor_pos.1,
            )
        });
    if let Some(action) = should_activate_release(pressed, hit) {
        if !repeated && !win.arena.auto_field_click(Some(action)) {
            win.arena.set_pointer_focus_action(Some(action));
            dispatch_action(app, win, modifiers, action, out);
        }
    } else if hit.is_none() {
        win.arena.auto_field_click(None);
        win.arena.set_keyboard_focus_visible(false);
    }
    out.dirty = true;
}
