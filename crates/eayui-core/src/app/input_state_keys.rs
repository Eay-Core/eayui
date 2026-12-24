//! Touch gesture, named-key, and shortcut handlers for [`super::input_state`].

use super::EayApp;
use super::input_state::{
    InputOutcome, TouchPhaseKind, WindowInput, auto_field_index_at, dispatch_action,
};
use super::runner_touch::{TOUCH_SLOP, TouchState};
use crate::element::is_primary_modifier;
use crate::text::TextEngine;
use winit::keyboard::{ModifiersState, NamedKey};

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_touch<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    text_engine: &mut TextEngine,
    modifiers: ModifiersState,
    id: u64,
    phase: TouchPhaseKind,
    lx: f32,
    ly: f32,
    out: &mut InputOutcome,
) {
    win.cursor_pos = (lx, ly);
    match phase {
        TouchPhaseKind::Started => {
            if win.touch.is_some() {
                return;
            }
            if let Some((node_id, action_id, bounds)) = win.arena.hit_test_drag(lx, ly) {
                win.arena.active_node = Some(node_id);
                win.arena.active_action = Some(action_id);
                win.drag_target = Some((action_id, bounds));
                win.arena.drag = Some(crate::DragSession {
                    source: action_id,
                    source_bounds: bounds,
                    start: (lx, ly),
                    pos: (lx, ly),
                    target: None,
                    target_bounds: None,
                });
                let rx = ((lx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                let ry = ((ly - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                if !win.arena.auto_state_drag(action_id, rx)
                    && super::deliver::drag(app, &win.arena, action_id, rx, ry)
                {
                    out.app_mutated = true;
                }
                win.touch = Some(TouchState {
                    id,
                    start: (lx, ly),
                    last: (lx, ly),
                    scrolling: false,
                    pressed_action: Some(action_id),
                });
                out.dirty = true;
                return;
            }
            let hit = win.arena.hit_test_node(lx, ly);
            let pressed_action = hit.and_then(|(_, a)| a);
            if let Some(key) = pressed_action.and_then(crate::auto_field_of) {
                let index = auto_field_index_at(win, text_engine, key, lx, ly);
                win.arena.auto_field_press(key, index, false);
            }
            win.arena.active_node = hit.map(|(n, _)| n);
            win.arena.active_action = pressed_action;
            win.arena.begin_press((lx, ly));
            win.touch = Some(TouchState {
                id,
                start: (lx, ly),
                last: (lx, ly),
                scrolling: false,
                pressed_action,
            });
            out.dirty = true;
        }
        TouchPhaseKind::Moved => {
            let Some(mut ts) = win.touch else { return };
            if ts.id != id {
                return;
            }
            if let Some((action_id, bounds)) = win.drag_target {
                let rx = ((lx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                let ry = ((ly - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                let _ = win.arena.update_drag(lx, ly);
                if !win.arena.auto_state_drag(action_id, rx)
                    && super::deliver::drag(app, &win.arena, action_id, rx, ry)
                {
                    out.app_mutated = true;
                }
                ts.last = (lx, ly);
                win.touch = Some(ts);
                out.dirty = true;
                return;
            }
            if !ts.scrolling && win.arena.finger_slides((lx, ly)) {
                out.dirty = true;
            } else if !ts.scrolling && (lx - ts.start.0).hypot(ly - ts.start.1) > TOUCH_SLOP {
                ts.scrolling = true;
                ts.pressed_action = None;
                win.arena.active_node = None;
                win.arena.active_action = None;
                out.dirty = true;
            }
            if ts.scrolling {
                let dx = lx - ts.last.0;
                let dy = ly - ts.last.1;
                if win.arena.scroll_by(lx, ly, dy) || win.arena.scroll_by_x(lx, ly, dx) {
                    out.dirty = true;
                }
            }
            ts.last = (lx, ly);
            win.touch = Some(ts);
        }
        TouchPhaseKind::Ended => {
            let Some(ts) = win.touch.take() else { return };
            if ts.id != id {
                win.touch = Some(ts);
                return;
            }
            win.arena.active_node = None;
            win.arena.active_action = None;
            if let Some((action_id, _)) = win.drag_target.take() {
                let drop = win.arena.update_drag(lx, ly);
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
            if !ts.scrolling {
                let hit = win.arena.hit_test(lx, ly);
                if let Some(action) = win.arena.released_action(ts.pressed_action, hit) {
                    if !win.arena.auto_field_click(Some(action)) {
                        win.arena.set_pointer_focus_action(Some(action));
                        dispatch_action(app, win, modifiers, action, out);
                    }
                } else if hit.is_none() {
                    win.arena.auto_field_click(None);
                    win.arena.set_keyboard_focus_visible(false);
                }
            }
            out.dirty = true;
        }
        TouchPhaseKind::Cancelled => {
            let Some(ts) = win.touch.take() else { return };
            if ts.id != id {
                win.touch = Some(ts);
                return;
            }
            win.drag_target = None;
            win.arena.drag = None;
            win.arena.active_node = None;
            win.arena.active_action = None;
            out.dirty = true;
        }
    }
}

pub(super) fn handle_named_key<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    m: ModifiersState,
    named: NamedKey,
    out: &mut InputOutcome,
) {
    let word = m.alt_key() || m.control_key();
    let mut consumed = win
        .arena
        .auto_field_key_named(named, m.shift_key(), word, m.super_key());
    match named {
        _ if consumed => {}
        NamedKey::PageDown => {
            let step = (win.arena.viewport_height * 0.7).max(240.0);
            let _ = win
                .arena
                .scroll_page(win.cursor_pos.0, win.cursor_pos.1, -step);
        }
        NamedKey::PageUp => {
            let step = (win.arena.viewport_height * 0.7).max(240.0);
            let _ = win
                .arena
                .scroll_page(win.cursor_pos.0, win.cursor_pos.1, step);
        }
        NamedKey::Tab => {
            if m.shift_key() {
                win.arena.focus_prev();
            } else {
                win.arena.focus_next();
            }
            consumed = true;
        }
        NamedKey::Enter => {
            if !win.arena.text_capture
                && win.arena.is_keyboard_focus_visible()
                && let Some(action) = win.arena.focused_action()
            {
                dispatch_action(app, win, m, action, out);
                consumed = true;
            }
        }
        NamedKey::Space => {
            if win.arena.text_capture {
                app.on_text_input(" ");
                out.app_mutated = true;
                consumed = true;
            } else if win.arena.is_keyboard_focus_visible()
                && let Some(action) = win.arena.focused_action()
            {
                dispatch_action(app, win, m, action, out);
                consumed = true;
            }
        }
        NamedKey::Escape => {
            if let Some(action) = win.arena.modal_dismiss_action {
                dispatch_action(app, win, m, action, out);
                consumed = true;
            } else if win.arena.has_open_tooltip {
                win.arena.dismiss_tooltips();
                consumed = true;
            }
        }
        _ => {}
    }
    if !consumed {
        app.on_key_named(named, m);
        out.app_mutated = true;
    }
}

pub(super) fn handle_shortcut<A: EayApp>(
    app: &mut A,
    win: &mut WindowInput,
    m: ModifiersState,
    ch: &str,
    out: &mut InputOutcome,
) {
    let key = ch.chars().next().map(|c| c.to_ascii_lowercase());
    let primary = is_primary_modifier(m);
    if primary && let Some(k) = key {
        if k == 'a' && win.arena.auto_field_select_all() {
            return;
        }
        if (k == 'c' || k == 'x') && win.arena.focused_auto_field().is_some() {
            if let Some(text) = win.arena.auto_field_copy(k == 'x')
                && !text.is_empty()
            {
                win.copy(text);
            }
            return;
        }
        if k == 'v' && win.arena.focused_auto_field().is_some() {
            let clip = win.clipboard.clone();
            if !clip.is_empty() {
                win.arena.auto_field_insert(&clip);
            }
            return;
        }
        if (k == 'z' || k == 'y') && win.arena.auto_field_undo(k == 'y' || m.shift_key()) {
            return;
        }
    }
    if let Some(k) = key
        && let Some(action) = win.arena.match_shortcut(k, m)
    {
        dispatch_action(app, win, m, action, out);
        return;
    }
    if primary && let Some(k) = key {
        match k {
            'a' => {
                app.on_select_all();
                out.app_mutated = true;
                return;
            }
            'c' => {
                if let Some(copied) = app.on_copy() {
                    win.copy(copied);
                }
                out.app_mutated = true;
                return;
            }
            'x' => {
                if let Some(cut) = app.on_cut() {
                    win.copy(cut);
                }
                out.app_mutated = true;
                return;
            }
            'v' => {
                if !win.clipboard.is_empty() {
                    app.on_paste(&win.clipboard);
                    out.app_mutated = true;
                }
                return;
            }
            'z' | 'y' => {
                app.on_undo(k == 'y' || m.shift_key());
                out.app_mutated = true;
                return;
            }
            _ => {}
        }
    }
    app.on_key_char(ch, m);
    out.app_mutated = true;
}
