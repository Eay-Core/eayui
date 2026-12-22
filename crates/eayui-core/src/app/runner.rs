use super::EayApp;
use super::UserEvent;
#[cfg(not(target_arch = "wasm32"))]
use super::gpu::GpuContext;
#[cfg(not(target_arch = "wasm32"))]
use super::window_state::WindowKey;
use super::window_state::WindowState;
use crate::element::ActionId;
use crate::error::EayError;
use crate::layout::{compute_layout, reemit_retained_layout};
use crate::renderer::collect_instances;
use crate::text::TextEngine;
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::event_loop::EventLoopProxy;
use winit::keyboard::{Key, ModifiersState};
use winit::window::WindowId;

pub(super) struct EayWindowRunner<A: EayApp> {
    pub(super) app: A,
    #[cfg(target_arch = "wasm32")]
    pub(super) proxy: Option<EventLoopProxy<UserEvent>>,
    #[cfg(target_arch = "wasm32")]
    pub(super) web_ime: Option<super::web_ime::WebImeHelper>,
    /// Shared text shaping and glyph atlas for every window.
    /// Routes AccessKit requests from the OS back into the event loop.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) access_proxy: EventLoopProxy<UserEvent>,
    pub(super) text_engine: TextEngine,
    /// Per-window state, looked up by the id winit gives each event.
    pub(super) windows: HashMap<WindowId, WindowState>,
    pub(super) modifiers: ModifiersState,
    pub(super) clipboard_text: String,
    pub(super) startup_error: Option<EayError>,
}

/// Minimum spacing of redraws requested only by [`UiArena::wants_continuous_frame`]
/// (~60 fps). Kept just under one 60 Hz refresh so every refresh gets a frame.
#[cfg(not(target_arch = "wasm32"))]
const AMBIENT_FRAME_INTERVAL: std::time::Duration = std::time::Duration::from_millis(16);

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
    fn hit_test(&self, win: &WindowState, x: f32, y: f32) -> Option<ActionId> {
        win.arena.hit_test(x, y)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> ApplicationHandler<UserEvent> for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.windows.is_empty() {
            return;
        }
        // Hidden until the AccessKit adapter exists; AccessKit requires that ordering.
        let attrs = self
            .app
            .window()
            .to_winit_attributes(self.app.title())
            .with_visible(false);
        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.startup_error = Some(EayError::WindowCreation(err));
                event_loop.exit();
                return;
            }
        };
        let access = super::access_runner::attach(self, event_loop, &window);
        window.set_visible(true);
        match GpuContext::new(window.clone()) {
            Ok(gpu) => {
                if let Some(t) = window.theme() {
                    self.app.on_system_theme(t == winit::window::Theme::Dark);
                }
                let id = window.id();
                let scale = gpu.scale_factor;
                let arena = super::arena_for::<A>();
                let mut state = WindowState::new(WindowKey::MAIN, window, Some(gpu), scale, arena);
                state.access = Some(access);
                self.windows.insert(id, state);
            }
            Err(err) => {
                self.startup_error = Some(err);
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
        if let winit::event::StartCause::ResumeTimeReached { .. } = cause {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
            for win in self.windows.values_mut() {
                win.request_redraw();
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Redraw => {
                for win in self.windows.values_mut() {
                    win.request_redraw();
                }
            }
            UserEvent::Message(boxed) => {
                if self.deliver_dispatched_message(boxed) {
                    for win in self.windows.values_mut() {
                        win.request_redraw();
                    }
                }
            }
            UserEvent::OpenWindow { key, config } => {
                self.open_secondary_window(event_loop, key, config);
            }
            UserEvent::CloseWindow(key) => {
                self.close_window_by_key(event_loop, key);
            }
            UserEvent::Access(event) => self.handle_access_event(event),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, id, event);
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Runs `f` on the window `id`, keeping `self` borrowable. Unknown ids are ignored.
    pub(super) fn with_window(
        &mut self,
        id: WindowId,
        f: impl FnOnce(&mut Self, &mut WindowState),
    ) {
        if let Some(mut win) = self.windows.remove(&id) {
            f(self, &mut win);
            self.windows.insert(id, win);
        }
    }

    /// Runs `f` on the only window a web build has (its canvas), if it exists yet.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn with_primary(&mut self, f: impl FnOnce(&mut Self, &mut WindowState)) {
        if let Some(id) = self.windows.keys().next().copied() {
            self.with_window(id, f);
        }
    }

    /// Routes an event to its window. Events for a window this runner does not know are ignored.
    pub(super) fn handle_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        id: WindowId,
        event: WindowEvent,
    ) {
        if matches!(event, WindowEvent::CloseRequested) {
            self.handle_close_requested(event_loop, id);
            return;
        }
        self.with_window(id, |s, win| {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(access) = win.access.as_mut() {
                access.process_event(&win.window, &event);
            }
            s.handle_window_event_inner(win, event_loop, event);
            // Clicks, keys and paste can all change built-in field focus / text.
            s.flush_auto_field_events(win);
        });
    }

    fn handle_window_event_inner(
        &mut self,
        win: &mut WindowState,
        event_loop: &ActiveEventLoop,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::HoveredFile(_)
            | WindowEvent::HoveredFileCancelled
            | WindowEvent::DroppedFile(_) => self.handle_file_event(win, event),
            WindowEvent::ThemeChanged(t) => {
                self.app.on_system_theme(t == winit::window::Theme::Dark);
                win.request_redraw();
            }
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let scale = (scale_factor as f32).max(0.1);
                win.scale_factor = scale;
                if let Some(gpu) = &mut win.gpu {
                    gpu.set_scale_factor(scale);
                }
                win.request_redraw();
            }
            WindowEvent::Resized(size) => {
                let scale = (win.window.scale_factor() as f32).max(0.1);
                win.scale_factor = scale;
                if let Some(gpu) = &mut win.gpu {
                    gpu.set_scale_factor(scale);
                    gpu.resize(size.width, size.height);
                }
                win.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                win.cursor_pos = physical_to_logical(position.x, position.y, win.scale_factor);
                let (cx, cy) = win.cursor_pos;
                win.arena.pointer.pos = Some((cx, cy));
                if let Some(key) = win.auto_field_drag {
                    let index = self.auto_field_index_at(win, key, cx, cy);
                    win.arena.auto_field_drag(key, index);
                    self.reveal_auto_field_caret(win);
                    win.request_redraw();
                    return;
                }
                if let Some((scroll_id, track, thumb_h, max_scroll_y, grab_offset_y)) =
                    win.scrollbar_drag
                {
                    let travel = (track.height - thumb_h).max(1.0);
                    let ratio = ((cy - track.y - grab_offset_y) / travel).clamp(0.0, 1.0);
                    let next_offset = ratio * max_scroll_y;
                    win.arena.set_scroll_offset(scroll_id, next_offset);
                    win.arena
                        .visual_scroll_offsets
                        .insert(scroll_id, next_offset);
                    win.request_redraw();
                    return;
                }
                if let Some((action_id, bounds)) = win.drag_target {
                    win.arena.update_drag(cx, cy);
                    let rx = ((cx - bounds.x) / bounds.width.max(1.0)).clamp(0.0, 1.0);
                    let ry = ((cy - bounds.y) / bounds.height.max(1.0)).clamp(0.0, 1.0);
                    if !win.arena.auto_state_drag(action_id, rx) {
                        super::deliver::drag(&mut self.app, &win.arena, action_id, rx, ry);
                    }
                    win.request_redraw();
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
                    win.request_redraw();
                }
                self.sync_cursor(win);
            }
            WindowEvent::CursorLeft { .. } => {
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
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (cx, cy) = win.cursor_pos;
                if let Some((scroll_id, track, thumb, max_scroll_y)) =
                    win.arena.hit_test_scrollbar(cx, cy)
                {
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
                    win.scrollbar_drag =
                        Some((scroll_id, track, thumb.height, max_scroll_y, grab_offset_y));
                    win.request_redraw();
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
                    if !win.arena.auto_state_drag(action_id, rx) {
                        super::deliver::drag(&mut self.app, &win.arena, action_id, rx, ry);
                    }
                    self.sync_cursor(win);
                    win.request_redraw();
                    return;
                }
                let hit = win.arena.hit_test_node(cx, cy);
                if let Some(key) = hit.and_then(|(_, a)| a).and_then(crate::auto_field_of) {
                    let index = self.auto_field_index_at(win, key, cx, cy);
                    let shift = self.modifiers.shift_key();
                    win.arena.auto_field_press(key, index, shift);
                    win.auto_field_drag = Some(key);
                }
                win.arena.active_node = hit.map(|(n, _)| n);
                win.arena.active_action = hit.and_then(|(_, a)| a);
                if win.arena.active_node.is_some() {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if win.auto_field_drag.take().is_some() {
                    // Selection drag ends wherever the pointer is; never a click elsewhere.
                    win.arena.active_node = None;
                    win.arena.active_action = None;
                    win.request_redraw();
                    return;
                }
                if win.scrollbar_drag.take().is_some() {
                    win.arena.active_scrollbar = None;
                    win.request_redraw();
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
                    super::deliver::drag_end(&mut self.app, &win.arena, action_id, drop);
                    self.sync_cursor(win);
                    win.request_redraw();
                    return;
                }
                win.arena.active_node = None;
                win.arena.active_action = None;
                let hit = self.hit_test(win, win.cursor_pos.0, win.cursor_pos.1);
                if win.arena.auto_field_click(hit) {
                    // An uncontrolled text field took focus; the app never sees it.
                } else if let Some(action) = hit {
                    win.arena.set_pointer_focus_action(Some(action));
                    self.dispatch_action(win, action);
                } else {
                    win.arena.set_keyboard_focus_visible(false);
                }
                win.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Right,
                ..
            } => {
                if let Some(action) = win
                    .arena
                    .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1)
                {
                    self.deliver_action(win, action);
                    win.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if self.handle_wheel(win, delta) {
                    win.request_redraw();
                }
            }
            WindowEvent::Touch(touch) => {
                let (lx, ly) =
                    physical_to_logical(touch.location.x, touch.location.y, win.scale_factor);
                win.cursor_pos = (lx, ly);
                match touch.phase {
                    TouchPhase::Started => {
                        win.touch_scroll = Some((touch.id, ly));
                    }
                    TouchPhase::Moved => {
                        if let Some((tid, last_y)) = win.touch_scroll
                            && tid == touch.id
                        {
                            let dy = ly - last_y;
                            win.touch_scroll = Some((tid, ly));
                            if win.arena.scroll_by(lx, ly, dy) {
                                win.request_redraw();
                            }
                        }
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        win.touch_scroll = None;
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::Ime(ime) => self.handle_ime(win, ime),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key,
                        state: ElementState::Pressed,
                        text,
                        ..
                    },
                ..
            } if !win.arena.auto_field_composing() => {
                match logical_key {
                    Key::Named(named) => self.handle_named_key(win, named),
                    Key::Character(ref ch) => {
                        if self.modifiers.super_key() || self.modifiers.control_key() {
                            self.handle_shortcut(win, ch);
                        } else if let Some(txt) = text
                            && !win.arena.auto_field_insert(txt.as_str())
                        {
                            self.app.on_text_input(txt.as_str());
                        }
                    }
                    _ => {}
                }
                self.flush_auto_field_events(win);
                self.reveal_auto_field_caret(win);
                win.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                self.update_auto_field_drag(win);
                self.sync_ime(win);
                if let Some(gpu) = &mut win.gpu {
                    let size = win.window.inner_size();
                    if size.width == 0 || size.height == 0 {
                        return;
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let elapsed = {
                        let now = std::time::Instant::now();
                        let elapsed = now.duration_since(win.last_frame).as_secs_f32();
                        win.last_frame = now;
                        elapsed
                    };
                    #[cfg(target_arch = "wasm32")]
                    let elapsed = web_sys::window()
                        .and_then(|w| w.performance())
                        .map(|p| p.now())
                        .and_then(|now| win.last_frame_ms.replace(now).map(|prev| now - prev))
                        .map_or(f32::NAN, |ms| (ms / 1000.0) as f32);
                    let dt = win.pacer.step(elapsed);
                    let animating = win.arena.step_animations(dt);
                    let target_theme = *self.app.theme();
                    let theme_changing = win.theme_target != Some(target_theme)
                        || win.theme_visual != Some(target_theme);
                    let skip_view = !win.needs_view_rebuild.get()
                        && !theme_changing
                        && win.arena.can_skip_view(
                            self.app.allow_animation_only_frames(),
                            self.text_engine.atlas_overflowed,
                        );
                    win.draw_list.clear();
                    self.text_engine.prepare_frame();

                    let (root, theme) = if skip_view {
                        let root = win.arena.root_node.expect("checked by can_skip_view");
                        if let Err(err) = reemit_retained_layout(&mut win.arena, root) {
                            self.startup_error = Some(err);
                            event_loop.exit();
                            return;
                        }
                        (root, win.theme_visual.unwrap_or(target_theme))
                    } else {
                        win.needs_view_rebuild.set(false);
                        win.arena.clear();
                        let (logical_w, logical_h) =
                            logical_viewport_size(size.width, size.height, win.scale_factor);
                        win.arena.viewport_width = logical_w;
                        win.arena.viewport_height = logical_h;
                        win.arena.scale_factor = win.scale_factor;

                        let theme = super::window_state::resolve_frame_theme(
                            &mut win.arena,
                            &mut win.theme_from,
                            &mut win.theme_target,
                            &mut win.theme_visual,
                            &mut win.theme_gen,
                            target_theme,
                            self.app.theme_transition_secs(),
                        );
                        self.text_engine.apply_font_tokens(&theme.font);
                        win.arena.motion = theme.motion;
                        win.arena.solid_surface = theme.colors.elevated;
                        self.app.on_frame(&mut win.arena, &theme);
                        let root = self.app.view_for_window(win.key, &mut win.arena, &theme);
                        win.arena.adopt_staged_messages();
                        if let Err(err) = compute_layout(
                            &mut win.arena,
                            root,
                            logical_w,
                            logical_h,
                            &mut self.text_engine,
                        ) {
                            self.startup_error = Some(err);
                            event_loop.exit();
                            return;
                        }
                        win.arena.apply_keyboard_focus_ring(theme.colors.focus_ring);
                        #[cfg(not(target_arch = "wasm32"))]
                        super::access_runner::publish(&mut win.access, &win.arena, &win.window);
                        (root, theme)
                    };
                    collect_instances(
                        &win.arena,
                        root,
                        win.scale_factor,
                        &mut self.text_engine,
                        &mut win.draw_list,
                    );

                    gpu.render_frame(
                        theme.colors.canvas.to_wgpu_color(),
                        &win.draw_list,
                        &mut self.text_engine.atlas,
                        &mut self.text_engine.colour_atlas,
                        &win.arena.images,
                    );
                    // `animating` predates `view`, so also ask about targets set this frame.
                    let full_rate = animating
                        || win.arena.has_pending_motion()
                        || win.arena.wants_smooth_frame
                        || self.text_engine.atlas_overflowed;
                    win.pacer
                        .set_idle(!full_rate && !win.arena.wants_continuous_frame);
                    if full_rate {
                        win.request_animation_redraw();
                    } else if win.arena.wants_continuous_frame {
                        // Ambient-only motion (spinners, shimmer) is capped at ~60 fps;
                        // rebuilding the UI at 120 Hz for a spinner pins a core.
                        #[cfg(not(target_arch = "wasm32"))]
                        event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(
                            win.last_frame + AMBIENT_FRAME_INTERVAL,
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
