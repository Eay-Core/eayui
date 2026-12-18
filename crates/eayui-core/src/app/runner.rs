use super::EayApp;
#[cfg(target_arch = "wasm32")]
use super::UserEvent;
use super::gpu::GpuContext;
use crate::element::{ActionId, CursorStyle, Rect, ScrollId, UiArena};
use crate::error::EayError;
use crate::layout::compute_layout;
use crate::motion::Easing;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::text::TextEngine;
use crate::theme::EayTheme;
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
#[cfg(target_arch = "wasm32")]
use winit::event_loop::EventLoopProxy;
use winit::keyboard::{Key, ModifiersState};
use winit::window::Window;
#[cfg(not(target_arch = "wasm32"))]
use winit::window::WindowId;

pub(super) struct EayWindowRunner<A: EayApp> {
    pub(super) app: A,
    pub(super) window: Option<Arc<Window>>,
    pub(super) gpu: Option<GpuContext>,
    #[cfg(target_arch = "wasm32")]
    pub(super) proxy: Option<EventLoopProxy<UserEvent>>,
    pub(super) arena: UiArena,
    pub(super) text_engine: TextEngine,
    pub(super) draw_list: FrameDrawList,
    pub(super) cursor_pos: (f32, f32),
    pub(super) scale_factor: f32,
    pub(super) modifiers: ModifiersState,
    pub(super) drag_target: Option<(ActionId, Rect)>,
    /// Auto text field being drag-selected with the pointer.
    pub(super) auto_field_drag: Option<u64>,
    pub(super) scrollbar_drag: Option<(ScrollId, Rect, f32, f32, f32)>, // (scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)
    pub(super) touch_scroll: Option<(u64, f32)>,
    pub(super) last_cursor: CursorStyle,
    pub(super) clipboard_text: String,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) last_frame: std::time::Instant,
    #[cfg(target_arch = "wasm32")]
    pub(super) last_frame_ms: Option<f64>,
    pub(super) theme_from: Option<EayTheme>,
    pub(super) theme_target: Option<EayTheme>,
    pub(super) theme_visual: Option<EayTheme>,
    pub(super) theme_gen: u64,
    pub(super) startup_error: Option<EayError>,
}

/// Minimum spacing of redraws requested only by [`UiArena::wants_continuous_frame`] (~30 fps).
#[cfg(not(target_arch = "wasm32"))]
const AMBIENT_FRAME_INTERVAL: std::time::Duration = std::time::Duration::from_millis(33);

/// Converts a physical cursor position to logical UI coordinates.
#[inline]
pub(crate) fn physical_to_logical(x: f64, y: f64, scale_factor: f32) -> (f32, f32) {
    let scale = scale_factor.max(0.1);
    (x as f32 / scale, y as f32 / scale)
}

/// Converts physical framebuffer dimensions to logical viewport dimensions.
#[inline]
pub(crate) fn logical_viewport_size(width: u32, height: u32, scale_factor: f32) -> (f32, f32) {
    let scale = scale_factor.max(0.1);
    (width as f32 / scale, height as f32 / scale)
}

impl<A: EayApp> EayWindowRunner<A> {
    fn hit_test(&self, x: f32, y: f32) -> Option<ActionId> {
        self.arena.hit_test(x, y)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> ApplicationHandler for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes()
                .with_title(self.app.title())
                .with_inner_size(winit::dpi::LogicalSize::new(1120.0, 740.0));
            match event_loop.create_window(attrs) {
                Ok(win) => {
                    let window = Arc::new(win);
                    match GpuContext::new(window.clone()) {
                        Ok(gpu) => {
                            self.scale_factor = gpu.scale_factor;
                            if let Some(t) = window.theme() {
                                self.app.on_system_theme(t == winit::window::Theme::Dark);
                            }
                            self.window = Some(window);
                            self.gpu = Some(gpu);
                        }
                        Err(err) => {
                            self.startup_error = Some(err);
                            event_loop.exit();
                        }
                    }
                }
                Err(err) => {
                    self.startup_error = Some(EayError::WindowCreation(err));
                    event_loop.exit();
                }
            }
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
        if let winit::event::StartCause::ResumeTimeReached { .. } = cause {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
            if let Some(win) = &self.window {
                win.request_redraw();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, event);
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    pub(super) fn handle_window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        self.handle_window_event_inner(event_loop, event);
        // Clicks, keys and paste can all change built-in field focus / text.
        self.flush_auto_field_events();
    }

    fn handle_window_event_inner(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ThemeChanged(t) => {
                self.app.on_system_theme(t == winit::window::Theme::Dark);
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let scale = (scale_factor as f32).max(0.1);
                self.scale_factor = scale;
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_scale_factor(scale);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(win) = &self.window {
                    let scale = (win.scale_factor() as f32).max(0.1);
                    self.scale_factor = scale;
                    if let Some(gpu) = &mut self.gpu {
                        gpu.set_scale_factor(scale);
                        gpu.resize(size.width, size.height);
                    }
                    win.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = physical_to_logical(position.x, position.y, self.scale_factor);
                let (cx, cy) = self.cursor_pos;
                self.arena.pointer.pos = Some((cx, cy));
                if let Some(key) = self.auto_field_drag {
                    let index = self.auto_field_index_at(key, cx, cy);
                    self.arena.auto_field_drag(key, index);
                    self.reveal_auto_field_caret();
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)) =
                    self.scrollbar_drag
                {
                    let travel = (track.height - thumb_h).max(1.0);
                    let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
                    let next_offset = ratio * max_scroll_y;
                    self.arena.set_scroll_offset(scroll_id, next_offset);
                    self.arena
                        .visual_scroll_offsets
                        .insert(scroll_id, next_offset);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((action_id, bounds)) = self.drag_target {
                    self.arena.update_drag(cx, cy);
                    let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                    let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                    if !self.arena.auto_state_drag(action_id, rx) {
                        self.app.on_drag(action_id, rx, ry);
                    }
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                let hit_sb = self.arena.hit_test_scrollbar(cx, cy).map(|(sid, ..)| sid);
                let hit = self.arena.hit_test_node(cx, cy);
                let hit_node = hit.map(|(n, _)| n);
                let hit_action = hit.and_then(|(_, a)| a);
                let in_tracked = self.arena.pointer.contains_any(cx, cy);
                let tracked_changed = in_tracked || self.arena.pointer.was_in_tracked;
                self.arena.pointer.was_in_tracked = in_tracked;
                if hit_sb != self.arena.hovered_scrollbar
                    || hit_node != self.arena.hovered_node
                    || hit_action != self.arena.hovered_action
                    || tracked_changed
                {
                    self.arena.hovered_scrollbar = hit_sb;
                    self.arena.hovered_node = hit_node;
                    self.arena.hovered_action = hit_action;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
                self.sync_cursor();
            }
            WindowEvent::CursorLeft { .. } => {
                let had_hover = self.arena.pointer.pos.is_some()
                    || self.arena.hovered_node.is_some()
                    || self.arena.hovered_action.is_some()
                    || self.arena.pointer.was_in_tracked;
                self.arena.pointer.pos = None;
                self.arena.pointer.was_in_tracked = false;
                self.arena.hovered_scrollbar = None;
                self.arena.hovered_node = None;
                self.arena.hovered_action = None;
                if had_hover && let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (cx, cy) = self.cursor_pos;
                if let Some((scroll_id, track, thumb, max_scroll_y)) =
                    self.arena.hit_test_scrollbar(cx, cy)
                {
                    let grab_offset_y = if cy >= thumb.y && cy <= thumb.y + thumb.height {
                        cy - thumb.y
                    } else {
                        thumb.height * 0.5
                    };
                    let travel = (track.height - thumb.height).max(1.0);
                    let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
                    let next_offset = ratio * max_scroll_y;
                    self.arena.set_scroll_offset(scroll_id, next_offset);
                    self.arena
                        .visual_scroll_offsets
                        .insert(scroll_id, next_offset);
                    self.arena.active_scrollbar = Some(scroll_id);
                    self.scrollbar_drag =
                        Some((scroll_id, track, thumb.height, max_scroll_y, grab_offset_y));
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((node_id, action_id, bounds)) = self.arena.hit_test_drag(cx, cy) {
                    self.arena.active_node = Some(node_id);
                    self.arena.active_action = Some(action_id);
                    self.drag_target = Some((action_id, bounds));
                    self.arena.drag = Some(crate::DragSession {
                        source: action_id,
                        source_bounds: bounds,
                        start: (cx, cy),
                        pos: (cx, cy),
                        target: None,
                        target_bounds: None,
                    });
                    let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                    let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                    if !self.arena.auto_state_drag(action_id, rx) {
                        self.app.on_drag(action_id, rx, ry);
                    }
                    self.sync_cursor();
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                let hit = self.arena.hit_test_node(cx, cy);
                if let Some(key) = hit.and_then(|(_, a)| a).and_then(crate::auto_field_of) {
                    let index = self.auto_field_index_at(key, cx, cy);
                    let shift = self.modifiers.shift_key();
                    self.arena.auto_field_press(key, index, shift);
                    self.auto_field_drag = Some(key);
                }
                self.arena.active_node = hit.map(|(n, _)| n);
                self.arena.active_action = hit.and_then(|(_, a)| a);
                if self.arena.active_node.is_some()
                    && let Some(win) = &self.window
                {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if self.auto_field_drag.take().is_some() {
                    // Selection drag ends wherever the pointer is; never a click elsewhere.
                    self.arena.active_node = None;
                    self.arena.active_action = None;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if self.scrollbar_drag.take().is_some() {
                    self.arena.active_scrollbar = None;
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                if let Some((action_id, _)) = self.drag_target.take() {
                    self.arena.active_node = None;
                    self.arena.active_action = None;
                    let (cx, cy) = self.cursor_pos;
                    if let Some(drop) = self.arena.update_drag(cx, cy) {
                        self.arena.last_drop = Some(drop);
                        self.app.on_drop(drop);
                    }
                    self.arena.drag = None;
                    self.app.on_drag_end(action_id);
                    self.sync_cursor();
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                    return;
                }
                self.arena.active_node = None;
                self.arena.active_action = None;
                let hit = self.hit_test(self.cursor_pos.0, self.cursor_pos.1);
                if self.arena.auto_field_click(hit) {
                    // An uncontrolled text field took focus; the app never sees it.
                } else if let Some(action) = hit {
                    self.arena.set_pointer_focus_action(Some(action));
                    self.dispatch_action(action);
                } else {
                    self.arena.set_keyboard_focus_visible(false);
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Right,
                ..
            } => {
                if let Some(action) = self
                    .arena
                    .hit_test_context_menu(self.cursor_pos.0, self.cursor_pos.1)
                {
                    self.app.on_action(action);
                    if let Some(win) = &self.window {
                        win.request_redraw();
                    }
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if self.handle_wheel(delta)
                    && let Some(win) = &self.window
                {
                    win.request_redraw();
                }
            }
            WindowEvent::Touch(touch) => {
                let (lx, ly) =
                    physical_to_logical(touch.location.x, touch.location.y, self.scale_factor);
                self.cursor_pos = (lx, ly);
                match touch.phase {
                    TouchPhase::Started => {
                        self.touch_scroll = Some((touch.id, ly));
                    }
                    TouchPhase::Moved => {
                        if let Some((tid, last_y)) = self.touch_scroll
                            && tid == touch.id
                        {
                            let dy = ly - last_y;
                            self.touch_scroll = Some((tid, ly));
                            if self.arena.scroll_by(lx, ly, dy)
                                && let Some(win) = &self.window
                            {
                                win.request_redraw();
                            }
                        }
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.touch_scroll = None;
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key,
                        state: ElementState::Pressed,
                        text,
                        ..
                    },
                ..
            } => {
                match logical_key {
                    Key::Named(named) => self.handle_named_key(named),
                    Key::Character(ref ch) => {
                        if self.modifiers.super_key() || self.modifiers.control_key() {
                            self.handle_shortcut(ch);
                        } else if let Some(txt) = text
                            && !self.arena.auto_field_insert(txt.as_str())
                        {
                            self.app.on_text_input(txt.as_str());
                        }
                    }
                    _ => {}
                }
                self.flush_auto_field_events();
                self.reveal_auto_field_caret();
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(key) = self.auto_field_drag {
                    // Drag-select past the box edge keeps scrolling (via the pending
                    // scroll redraw) until the caret reaches the text end.
                    let index = self.auto_field_index_at(key, self.cursor_pos.0, self.cursor_pos.1);
                    self.arena.auto_field_drag(key, index);
                    self.reveal_auto_field_caret();
                }
                if let (Some(win), Some(gpu)) = (&self.window, &mut self.gpu) {
                    let size = win.inner_size();
                    if size.width == 0 || size.height == 0 {
                        return;
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let dt = {
                        let now = std::time::Instant::now();
                        let elapsed = now.duration_since(self.last_frame).as_secs_f32();
                        self.last_frame = now;
                        if !elapsed.is_finite() || elapsed <= 0.0 || elapsed > 0.12 {
                            1.0 / 60.0
                        } else {
                            elapsed.clamp(0.001, 0.05)
                        }
                    };
                    #[cfg(target_arch = "wasm32")]
                    let dt = {
                        let now_ms = web_sys::window()
                            .and_then(|w| w.performance())
                            .map(|p| p.now());
                        match (now_ms, self.last_frame_ms) {
                            (Some(now), Some(prev)) => {
                                self.last_frame_ms = Some(now);
                                let elapsed = ((now - prev) / 1000.0) as f32;
                                if !elapsed.is_finite() || elapsed <= 0.0 || elapsed > 0.12 {
                                    1.0 / 60.0
                                } else {
                                    elapsed.clamp(0.001, 0.05)
                                }
                            }
                            (Some(now), None) => {
                                self.last_frame_ms = Some(now);
                                1.0 / 60.0
                            }
                            _ => 1.0 / 60.0,
                        }
                    };
                    let animating = self.arena.step_animations(dt);
                    self.arena.clear();
                    self.draw_list.clear();
                    self.text_engine.prepare_frame();

                    let (logical_w, logical_h) =
                        logical_viewport_size(size.width, size.height, self.scale_factor);
                    self.arena.viewport_width = logical_w;
                    self.arena.viewport_height = logical_h;

                    let target_theme = *self.app.theme();
                    let theme = match (self.theme_from, self.theme_target) {
                        (Some(mut from), Some(prev_target)) => {
                            if prev_target != target_theme {
                                from = self.theme_visual.unwrap_or(prev_target);
                                self.theme_from = Some(from);
                                self.theme_target = Some(target_theme);
                                self.theme_gen = self.theme_gen.wrapping_add(1);
                            }
                            let dur = self.app.theme_transition_secs();
                            let blend = if self.theme_gen == 0 || dur <= 0.001 {
                                1.0
                            } else {
                                self.arena.animate_tween_from(
                                    0x7468_656D_6500_0000 ^ self.theme_gen,
                                    0.0,
                                    1.0,
                                    dur,
                                    Easing::EaseOut,
                                )
                            };
                            from.lerp(&target_theme, blend)
                        }
                        _ => {
                            self.theme_from = Some(target_theme);
                            self.theme_target = Some(target_theme);
                            target_theme
                        }
                    };
                    self.theme_visual = Some(theme);
                    self.text_engine.apply_font_tokens(&theme.font);
                    self.arena.motion = theme.motion;
                    self.app.on_frame(&mut self.arena, &theme);
                    let root = self.app.view(&mut self.arena, &theme);
                    if let Err(err) = compute_layout(
                        &mut self.arena,
                        root,
                        logical_w,
                        logical_h,
                        &mut self.text_engine,
                    ) {
                        self.startup_error = Some(err);
                        event_loop.exit();
                        return;
                    }
                    self.arena
                        .apply_keyboard_focus_ring(theme.colors.focus_ring);
                    collect_instances(
                        &self.arena,
                        root,
                        self.scale_factor,
                        &mut self.text_engine,
                        &mut self.draw_list,
                    );

                    gpu.render_frame(
                        theme.colors.canvas.to_wgpu_color(),
                        &self.draw_list,
                        &mut self.text_engine.atlas,
                        &self.arena.images,
                    );
                    let has_pending_anim = self
                        .arena
                        .animated_values
                        .values()
                        .any(|(cur, tgt)| (*tgt - *cur).abs() > 0.004);
                    let has_pending_spring =
                        self.arena.spring_values.values().any(|(cur, vel, tgt)| {
                            (*tgt - *cur).abs() > 0.003 || vel.abs() > 0.012
                        });
                    let has_pending_scroll =
                        self.arena.scroll_offsets.iter().any(|(id, tgt)| {
                            let cur = self.arena.visual_scroll_offset(*id);
                            (*tgt - cur).abs() > 0.35
                        }) || self.arena.scroll_offsets_x.iter().any(|(id, tgt)| {
                            let cur = self.arena.visual_scroll_offset_x(*id);
                            (*tgt - cur).abs() > 0.35
                        });
                    if animating
                        || self.arena.has_active_tweens()
                        || has_pending_anim
                        || has_pending_spring
                        || has_pending_scroll
                        || self.text_engine.atlas_overflowed
                    {
                        win.request_redraw();
                    } else if self.arena.wants_continuous_frame {
                        // Ambient-only motion (spinners, shimmer) does not need the display's
                        // full refresh rate; rebuilding the UI at 120 Hz pins a core.
                        #[cfg(not(target_arch = "wasm32"))]
                        event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                            self.last_frame + AMBIENT_FRAME_INTERVAL,
                        ));
                        #[cfg(target_arch = "wasm32")]
                        win.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }
}
