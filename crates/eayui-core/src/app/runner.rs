use super::EayApp;
use super::UserEvent;
#[cfg(not(target_arch = "wasm32"))]
use super::gpu::GpuContext;
#[cfg(not(target_arch = "wasm32"))]
use super::window_state::WindowKey;
use super::window_state::WindowState;
use crate::error::EayError;
use crate::text::TextEngine;
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::event_loop::EventLoopProxy;
#[cfg(target_os = "android")]
use winit::keyboard::NamedKey;
use winit::keyboard::{Key, ModifiersState};
use winit::window::WindowId;

pub(super) struct EayWindowRunner<A: EayApp> {
    pub(super) app: A,
    #[cfg(target_arch = "wasm32")]
    pub(super) proxy: Option<EventLoopProxy<UserEvent>>,
    #[cfg(target_arch = "wasm32")]
    pub(super) web_ime: Option<super::web_ime::WebImeHelper>,
    #[cfg(target_arch = "wasm32")]
    pub(super) web_access: Option<super::web_access::WebAccess>,
    /// Drop area of each browser file drop, by its number.
    #[cfg(target_arch = "wasm32")]
    pub(super) landed_zones: std::collections::HashMap<u32, Option<u64>>,
    /// Shared text shaping and glyph atlas for every window.
    /// Routes AccessKit requests from the OS back into the event loop.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) access_proxy: EventLoopProxy<UserEvent>,
    pub(super) text_engine: TextEngine,
    /// Per-window state, looked up by the id winit gives each event.
    pub(super) windows: HashMap<WindowId, WindowState>,
    pub(super) modifiers: ModifiersState,
    pub(super) clipboard_text: String,
    /// Set whenever an `&mut self` callback runs on `app` during a window event (#180).
    pub(super) other_windows_dirty: bool,
    /// What the app was last told, `None` before it first got the focus.
    pub(super) phase: Option<super::AppPhase>,
    pub(super) alarms: super::timer::Alarms,
    pub(super) kept: Option<super::keep::Kept>,
    pub(super) startup_error: Option<EayError>,
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    pub(super) drag_out: super::drag_out::DragOuts<A::Msg>,
    #[cfg(feature = "dev-state")]
    pub(super) dev_state: super::dev_state::DevState,
}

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

#[cfg(not(target_arch = "wasm32"))]
impl<A: EayApp> ApplicationHandler<UserEvent> for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Android takes the surface away in the background; `set_running` dropped the GPU state.
        #[cfg(target_os = "android")]
        self.with_primary(|s, win| {
            win.device_recovery_attempts = 0;
            s.recover_lost_device(win, event_loop);
        });
        #[cfg(any(target_os = "ios", target_os = "android"))]
        self.set_running(true);
        if !self.windows.is_empty() {
            return;
        }
        // Hidden until the AccessKit adapter exists; AccessKit requires that ordering.
        self.tell_monitors(event_loop);
        let config = self.app.window();
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        let config = self.with_last_size(event_loop, config);
        #[cfg(target_os = "macos")]
        if !config.taskbar {
            super::overlay::hide_dock_icon();
        }
        let attrs = config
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
        #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
        self.put_back(event_loop, &window, &config);
        let access = super::access_runner::attach(self, event_loop, &window);
        super::overlay::show(&window, &config);
        let notify = self.device_lost_notify(window.id());
        match GpuContext::new(window.clone(), config.gpu_options(), Some(notify)) {
            Ok(gpu) => {
                self.text_engine
                    .set_max_atlas_size(gpu.max_texture_dimension_2d());
                if let Some(t) = window.theme() {
                    self.app.on_system_theme(t == winit::window::Theme::Dark);
                }
                let id = window.id();
                let scale = gpu.scale_factor;
                let mut arena = super::arena_for::<A>();
                self.restore_arena(&mut arena);
                let mut state = WindowState::new(WindowKey::MAIN, window, Some(gpu), scale, arena);
                state.access = Some(access);
                state.gpu_options = config.gpu_options();
                state.click_through = config.click_through;
                #[cfg(target_os = "macos")]
                super::quit::ask_first(&state.window);
                #[cfg(any(target_os = "ios", target_os = "android"))]
                {
                    state.keyboard = super::mobile::SoftKeyboard::install(
                        &state.window,
                        self.access_proxy.clone(),
                    );
                }
                self.windows.insert(id, state);
                self.app
                    .on_window_change(WindowKey::MAIN, super::WindowChange::Opened);
            }
            Err(err) => {
                self.startup_error = Some(err);
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: winit::event::StartCause) {
        self.fire_due();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Redraw => {
                for win in self.windows.values_mut() {
                    win.request_redraw();
                }
            }
            UserEvent::Timer(alarm) => self.alarms.add(alarm),
            UserEvent::LoadFont(family, data) => self.load_font(family, data),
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
            UserEvent::OpenFileDialog { req, done } => self.open_file_dialog(req, done),
            UserEvent::CloseWindow(key) => self.close_window_by_key(event_loop, key),
            UserEvent::SetClickThrough(key, mode) => {
                // `follow_pointer` applies it before the loop waits again.
                if let Some(win) = self.windows.values_mut().find(|win| win.key == key) {
                    win.click_through = mode;
                }
            }
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            UserEvent::DragOutEnded(outcome) => self.finish_drag_out(outcome),
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            UserEvent::Pasted(window, files, text) => self.apply_paste(window, files, text),
            UserEvent::RefreshMonitors => self.tell_monitors(event_loop),
            UserEvent::Access(event) => self.handle_access_event(event),
            #[cfg(any(target_os = "ios", target_os = "android"))]
            UserEvent::Keyboard(event) => self.handle_keyboard(event),
            UserEvent::DeviceLost(window_id) => {
                self.with_window(window_id, |s, win| {
                    // Without GPU state the app is in the background and has no surface.
                    if win.gpu.is_some() {
                        s.recover_lost_device(win, event_loop);
                    }
                });
            }
        }
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.set_running(false);
    }

    fn memory_warning(&mut self, _event_loop: &ActiveEventLoop) {
        self.free_memory();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "android")]
        self.poll_android(event_loop);
        let look_again = self.follow_pointer();
        self.sync_phase();
        #[cfg(all(feature = "devtools", not(target_arch = "wasm32")))]
        self.sync_panel_windows(event_loop);
        self.sleep(event_loop, look_again);
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.end_app();
        // winit closes its Wayland connection after this.
        #[cfg(target_os = "linux")]
        {
            self.drag_out = Default::default();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, id, event);
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Runs `f` on the window `id`, keeping `self` borrowable. Unknown ids are ignored.
    /// If any `&mut self` callback ran on `app` during `f`, every other open window is
    /// asked to redraw once `f` returns (#180).
    pub(super) fn with_window(
        &mut self,
        id: WindowId,
        f: impl FnOnce(&mut Self, &mut WindowState),
    ) {
        if let Some(mut win) = self.windows.remove(&id) {
            self.other_windows_dirty = false;
            f(self, &mut win);
            if std::mem::take(&mut self.other_windows_dirty) {
                self.request_redraw_other_windows();
            }
            self.windows.insert(id, win);
        }
    }

    /// Runs `f` on the only window a web or phone build has, if it exists yet.
    #[cfg(any(target_arch = "wasm32", target_os = "ios", target_os = "android"))]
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
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(event, WindowEvent::CloseRequested) {
            self.handle_close_requested(event_loop, id);
            return;
        }
        self.track_presence(id, &event);
        self.tell_change(id, &event);
        self.with_window(id, |s, win| {
            win.arena.now = super::timer::now();
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(access) = win.access.as_mut() {
                access.process_event(&win.window, &event);
            }
            // Coming back from the system settings, where the user may have changed it.
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(
                event,
                WindowEvent::Focused(true) | WindowEvent::Occluded(false)
            ) {
                s.sync_system_settings(win);
            }
            #[cfg(target_os = "android")]
            let mut event = event;
            #[cfg(target_os = "android")]
            s.before_window_event(win, &mut event);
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
        #[cfg(feature = "devtools")]
        if self.devtools_event(win, &event) {
            return;
        }
        match event {
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::HoveredFile(_)
            | WindowEvent::HoveredFileCancelled
            | WindowEvent::DroppedFile(_) => self.handle_file_event(win, event),
            WindowEvent::ThemeChanged(t) => {
                self.app.on_system_theme(t == winit::window::Theme::Dark);
                self.mark_app_mutated();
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
                    let (rx, ry) = win.arena.follow_drag(action_id, bounds, (cx, cy));
                    if !win.arena.auto_state_drag(action_id, rx)
                        && super::deliver::drag(&mut self.app, &win.arena, action_id, rx, ry)
                    {
                        self.mark_app_mutated();
                    }
                    win.request_redraw();
                    return;
                }
                #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
                if self.begin_drag_out(win) {
                    return;
                }
                let hit_sb = win.arena.hit_test_scrollbar(cx, cy).map(|(sid, ..)| sid);
                let hit = win.arena.hit_test_node(cx, cy);
                let hit_node = hit.map(|(n, _)| n);
                let hit_action = hit.and_then(|(_, a)| a);
                let followed = win.arena.pointer_followed((cx, cy));
                if hit_sb != win.arena.hovered_scrollbar
                    || hit_node != win.arena.hovered_node
                    || hit_action != win.arena.hovered_action
                    || followed
                {
                    win.arena.hovered_scrollbar = hit_sb;
                    win.arena.hovered_node = hit_node;
                    win.arena.hovered_action = hit_action;
                    win.request_redraw();
                }
                self.sync_cursor(win);
            }
            WindowEvent::CursorLeft { .. } => win.pointer_left(),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let (cx, cy) = win.cursor_pos;
                if self.modifiers.control_key()
                    && let Some(ctx_action) = win.arena.hit_test_context_menu(cx, cy)
                {
                    win.right_press_action = Some(ctx_action);
                    return;
                }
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
                    let (rx, ry) = win.arena.begin_drag(action_id, bounds, (cx, cy));
                    if !win.arena.auto_state_drag(action_id, rx)
                        && super::deliver::drag(&mut self.app, &win.arena, action_id, rx, ry)
                    {
                        self.mark_app_mutated();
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
                } else {
                    win.arena.hold_drag_source((cx, cy));
                }
                win.arena.active_node = hit.map(|(n, _)| n);
                win.arena.active_action = hit.and_then(|(_, a)| a).or_else(|| {
                    crate::text::rich::hit_test_rich_link(&win.arena, &mut self.text_engine, cx, cy)
                });
                if win.arena.active_node.is_some() || win.arena.active_action.is_some() {
                    win.request_redraw();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(pressed) = win.right_press_action.take() {
                    let hit = win
                        .arena
                        .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
                    if let Some(action) =
                        super::runner_touch::should_activate_release(Some(pressed), hit)
                    {
                        win.arena.context_menu_anchor = Some(win.cursor_pos);
                        self.dispatch_action(win, action);
                        win.request_redraw();
                    }
                    return;
                }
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
                    if super::deliver::drag_end(&mut self.app, &win.arena, action_id, drop) {
                        self.mark_app_mutated();
                    }
                    if let Some(tap) = win.arena.drag_tap(action_id) {
                        self.dispatch_action(win, tap);
                    }
                    self.sync_cursor(win);
                    win.request_redraw();
                    return;
                }
                win.arena.release_drag_source();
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
                            &mut self.text_engine,
                            win.cursor_pos.0,
                            win.cursor_pos.1,
                        )
                    });
                if let Some(action) = win.arena.released_action(pressed, hit) {
                    if !repeated && !win.arena.auto_field_click(Some(action)) {
                        win.arena.set_pointer_focus_action(Some(action));
                        self.dispatch_action(win, action);
                    }
                } else if hit.is_none() {
                    win.arena.auto_field_click(None);
                    win.arena.set_keyboard_focus_visible(false);
                }
                win.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                win.right_press_action = win
                    .arena
                    .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Right,
                ..
            } => {
                let pressed = win.right_press_action.take();
                let hit = win
                    .arena
                    .hit_test_context_menu(win.cursor_pos.0, win.cursor_pos.1);
                if let Some(action) = super::runner_touch::should_activate_release(pressed, hit) {
                    win.arena.context_menu_anchor = Some(win.cursor_pos);
                    self.dispatch_action(win, action);
                    win.request_redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if self.handle_wheel(win, delta) {
                    win.request_redraw();
                }
            }
            WindowEvent::Touch(touch) => {
                self.handle_touch(win, touch);
            }
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::Ime(ime) => self.handle_ime(win, ime),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key,
                        physical_key,
                        state: ElementState::Pressed,
                        text,
                        ..
                    },
                ..
            } if !win.arena.auto_field_composing() => {
                match logical_key {
                    #[cfg(target_os = "android")]
                    Key::Named(NamedKey::BrowserBack) => self.handle_back(win),
                    Key::Named(named) => self.handle_named_key(win, named),
                    Key::Character(ref ch) => {
                        if self.modifiers.super_key() || self.modifiers.control_key() {
                            self.handle_shortcut(win, ch, physical_key);
                        } else if let Some(txt) = text
                            && !win.arena.auto_field_insert(txt.as_str())
                        {
                            self.app.on_text_input(txt.as_str());
                            self.mark_app_mutated();
                        }
                    }
                    _ => {}
                }
                self.flush_auto_field_events(win);
                self.reveal_auto_field_caret(win);
                win.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                self.handle_redraw(win, event_loop);
            }
            _ => {}
        }
    }
}
