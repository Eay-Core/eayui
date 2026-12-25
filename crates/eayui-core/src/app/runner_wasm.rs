use super::gpu::GpuContext;
use super::runner::EayWindowRunner;
use super::window_state::{WindowKey, WindowState};
use super::{EayApp, UserEvent};
use crate::error::EayError;
use std::cell::RefCell;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::platform::web::{WindowAttributesExtWebSys, WindowExtWebSys};
use winit::window::{Window, WindowId};

impl<A: EayApp> EayWindowRunner<A> {
    /// Updates the screen-reader tree, and describes a focused text field on the input helper
    /// that has DOM focus in its place.
    pub(super) fn publish_web_access(&mut self, win: &WindowState) {
        let Some(access) = &mut self.web_access else {
            return;
        };
        access.publish(&win.arena);
        if let Some(ime) = &mut self.web_ime {
            ime.describe(access.focused());
        }
    }

    fn gpu_ready(&mut self, event_loop: &ActiveEventLoop, result: GpuResult) {
        match result {
            Ok((window, mut gpu)) => {
                let id = window.id();
                self.text_engine
                    .set_max_atlas_size(gpu.max_texture_dimension_2d());
                if let Some(web_win) = web_sys::window() {
                    let (vw, vh) = read_web_viewport(&web_win);
                    let _ = window.request_inner_size(winit::dpi::LogicalSize::new(vw, vh));
                }
                let scale = (window.scale_factor() as f32).max(0.1);
                gpu.set_scale_factor(scale);
                let size = window.inner_size();
                if size.width > 0 && size.height > 0 {
                    gpu.resize(size.width, size.height);
                }
                self.with_window(id, |_, win| {
                    win.scale_factor = scale;
                    win.gpu = Some(gpu);
                    win.gpu_rebuilding = false;
                    win.context_lost = false;
                    win.device_recovery_attempts = 0;
                    win.request_redraw();
                });
            }
            Err(err) => {
                self.with_primary(|_, win| {
                    win.gpu_rebuilding = false;
                });
                let msg = format!("eayui GPU init failed: {err}");
                web_sys::console::error_1(&msg.clone().into());
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Some(overlay) = doc.get_element_by_id("boot-overlay") {
                        let _ = overlay.set_attribute("class", "");
                    }
                    if let Some(err_el) = doc.get_element_by_id("boot-error") {
                        let _ = err_el.set_attribute("style", "display: block");
                        err_el.set_text_content(Some(&msg));
                    }
                }
                self.startup_error = Some(err);
                event_loop.exit();
            }
        }
    }
}

type GpuResult = crate::error::Result<(Arc<Window>, GpuContext)>;

thread_local! {
    /// GPU contexts on their way to the event loop. They belong to this thread, but an
    /// [`AppHandle`](super::AppHandle), which can send any [`UserEvent`], may go to others.
    static READY: RefCell<Vec<GpuResult>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn send_gpu(proxy: &EventLoopProxy<UserEvent>, result: GpuResult) {
    READY.with_borrow_mut(|ready| ready.push(result));
    let _ = proxy.send_event(UserEvent::GpuReady);
}

fn read_web_viewport(win: &web_sys::Window) -> (f64, f64) {
    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0)
        .max(320.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0)
        .max(240.0);
    (vw, vh)
}

impl<A: EayApp> ApplicationHandler<UserEvent> for EayWindowRunner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.set_running(true);
        if !self.windows.is_empty() {
            return;
        }
        let web_win = web_sys::window();
        let canvas = web_win
            .as_ref()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("eayui-canvas"))
            .and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok());

        let (logical_w, logical_h) = web_win
            .as_ref()
            .map(read_web_viewport)
            .unwrap_or((1280.0, 800.0));

        let mut attrs = Window::default_attributes()
            .with_title(self.app.title())
            .with_inner_size(winit::dpi::LogicalSize::new(logical_w, logical_h));
        if let Some(canvas) = canvas {
            attrs = attrs.with_canvas(Some(canvas));
        }

        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.startup_error = Some(EayError::WindowCreation(err));
                event_loop.exit();
                return;
            }
        };
        if let Some(t) = window.theme() {
            self.app.on_system_theme(t == winit::window::Theme::Dark);
        }
        let mut arena = super::arena_for::<A>();
        self.restore_arena(&mut arena);
        let mut state = WindowState::new(WindowKey::MAIN, window.clone(), None, 1.0, arena);
        let options = self.app.window().gpu_options();
        state.gpu_options = options;
        state.arena.prefers_reduced_motion = web_win
            .as_ref()
            .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
            .flatten()
            .is_some_and(|m| m.matches());
        state.arena.reduced_motion = state.arena.prefers_reduced_motion;
        state.arena.prefers_reduced_transparency = web_win
            .as_ref()
            .and_then(|w| w.match_media("(prefers-reduced-transparency: reduce)").ok())
            .flatten()
            .is_some_and(|m| m.matches());
        state.arena.reduced_transparency = state.arena.prefers_reduced_transparency;
        self.windows.insert(window.id(), state);
        self.app
            .on_window_change(WindowKey::MAIN, super::WindowChange::Opened);

        let Some(proxy) = self.proxy.clone() else {
            return;
        };
        if let Some(win_ref) = web_win.clone() {
            let resize_proxy = proxy.clone();
            let on_resize = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                let (vw, vh) = read_web_viewport(&win_ref);
                let _ = resize_proxy.send_event(UserEvent::ViewportResized(vw, vh));
            });
            if let Some(w) = web_win.as_ref() {
                let _ = w
                    .add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
                let focus_proxy = proxy.clone();
                let on_focus = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                    let _ = focus_proxy.send_event(UserEvent::PageFocus);
                });
                for name in ["focus", "blur"] {
                    let _ =
                        w.add_event_listener_with_callback(name, on_focus.as_ref().unchecked_ref());
                }
                on_focus.forget();
                let paste_proxy = proxy.clone();
                let on_paste =
                    wasm_bindgen::closure::Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(
                        move |ev: wasm_bindgen::JsValue| {
                            let txt = super::runner_input::extract_wasm_paste_text(&ev);
                            if !txt.is_empty() {
                                let _ = paste_proxy.send_event(UserEvent::ClipboardPaste(txt));
                            }
                        },
                    );
                let _ =
                    w.add_event_listener_with_callback("paste", on_paste.as_ref().unchecked_ref());
                on_paste.forget();
            }
            on_resize.forget();
        }
        let file_proxy = proxy.clone();
        super::file_drop::install_web_listeners(file_proxy);
        self.web_ime = super::web_ime::WebImeHelper::install(proxy.clone());
        if let Some(canvas_el) = window.canvas() {
            self.web_access =
                super::web_access::WebAccess::install(canvas_el.clone().into(), proxy.clone());
            let lost_proxy = proxy.clone();
            let on_lost = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
                move |ev: web_sys::Event| {
                    ev.prevent_default();
                    let _ = lost_proxy.send_event(UserEvent::WebContextLost);
                },
            );
            let _ = canvas_el.add_event_listener_with_callback(
                "webglcontextlost",
                on_lost.as_ref().unchecked_ref(),
            );
            on_lost.forget();

            let restored_proxy = proxy.clone();
            let on_restored = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(
                move |_ev: web_sys::Event| {
                    let _ = restored_proxy.send_event(UserEvent::WebContextRestored);
                },
            );
            let _ = canvas_el.add_event_listener_with_callback(
                "webglcontextrestored",
                on_restored.as_ref().unchecked_ref(),
            );
            on_restored.forget();
        }
        let notify = self.wasm_device_lost_notify();
        wasm_bindgen_futures::spawn_local(async move {
            let res = GpuContext::new_async(window.clone(), options, notify)
                .await
                .map(|gpu| (window, gpu));
            send_gpu(&proxy, res);
        });
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Redraw => {
                for win in self.windows.values() {
                    win.request_redraw();
                }
            }
            UserEvent::Timer(alarm) => self.alarms.add(alarm),
            UserEvent::LoadFont(family, data) => self.load_font(family, data),
            UserEvent::Message(boxed) => {
                if self.deliver_dispatched_message(boxed) {
                    for win in self.windows.values() {
                        win.request_redraw();
                    }
                }
            }
            UserEvent::GpuReady => {
                for result in READY.take() {
                    self.gpu_ready(event_loop, result);
                }
            }
            UserEvent::WebContextLost => {
                self.with_primary(|_, win| {
                    win.context_lost = true;
                    win.gpu = None;
                    win.gpu_rebuilding = false;
                });
            }
            UserEvent::WebContextRestored => {
                self.with_primary(|s, win| {
                    win.context_lost = false;
                    win.device_recovery_attempts = 0;
                    s.spawn_wasm_gpu_recovery(win);
                });
            }
            UserEvent::GpuDeviceLost => {
                self.with_primary(|s, win| {
                    if !win.context_lost {
                        s.spawn_wasm_gpu_recovery(win);
                    }
                });
            }
            UserEvent::PageFocus => self.sync_focus(),
            UserEvent::ViewportResized(vw, vh) => {
                self.with_primary(|_, win| {
                    let logical = winit::dpi::LogicalSize::new(vw.max(320.0), vh.max(240.0));
                    let _ = win.window.request_inner_size(logical);
                    let scale = (win.window.scale_factor() as f32).max(0.1);
                    win.scale_factor = scale;
                    if let Some(gpu) = &mut win.gpu {
                        gpu.set_scale_factor(scale);
                        let phys_w = (vw.max(320.0) * f64::from(scale)).round() as u32;
                        let phys_h = (vh.max(240.0) * f64::from(scale)).round() as u32;
                        gpu.resize(phys_w.max(1), phys_h.max(1));
                    }
                    win.request_redraw();
                });
            }
            UserEvent::ClipboardPaste(text) => {
                self.with_primary(|s, win| {
                    s.clipboard_text = text.clone();
                    s.paste_text(win, text);
                    win.request_redraw();
                });
            }
            UserEvent::ClipboardRead(text) => {
                self.with_primary(|s, win| {
                    // The browser refused or failed the read: use the in-app clipboard.
                    let text = text.unwrap_or_else(|| s.clipboard_text.clone());
                    s.paste_text(win, text);
                    win.request_redraw();
                });
            }
            UserEvent::FileHover(pos) => {
                self.with_primary(|s, win| s.apply_file_hover(win, pos.is_some(), pos));
            }
            UserEvent::FilesLanded(drop, pos) => {
                self.with_primary(|s, win| s.files_landed(win, drop, pos));
            }
            UserEvent::FileDropped(drop, file, pos) => {
                let zone = self.landed_zones.get(&drop).copied().flatten();
                self.with_primary(|s, win| s.apply_file_drop(win, zone, file, pos));
            }
            UserEvent::WebAccess(id, request) => {
                if let Some(action) = super::access_tree::action_of(id) {
                    self.with_primary(|s, win| {
                        s.handle_access(win, action, &request);
                        s.flush_auto_field_events(win);
                    });
                }
            }
            UserEvent::WebIme(ime) => {
                self.with_primary(|s, win| s.handle_ime(win, ime));
            }
            UserEvent::WebTextInput(text) => {
                self.with_primary(|s, win| {
                    #[cfg(feature = "devtools")]
                    if win.overlay.typed(&text) {
                        return win.request_redraw();
                    }
                    if win.arena.auto_field_insert(&text) {
                        s.flush_auto_field_events(win);
                        s.reveal_auto_field_caret(win);
                    } else {
                        s.app.on_text_input(&text);
                        s.mark_app_mutated();
                    }
                    win.request_redraw();
                });
            }
            UserEvent::WebNamedKey(named, mods) => {
                self.with_primary(|s, win| {
                    s.modifiers = mods;
                    s.handle_named_key(win, named);
                    s.flush_auto_field_events(win);
                    s.reveal_auto_field_caret(win);
                    s.sync_ime(win);
                    win.request_redraw();
                });
            }
            UserEvent::WebShortcut(ch, mods) => {
                self.with_primary(|s, win| {
                    s.modifiers = mods;
                    let mut buf = [0u8; 4];
                    s.handle_shortcut(
                        win,
                        ch.encode_utf8(&mut buf),
                        winit::keyboard::PhysicalKey::Unidentified(
                            winit::keyboard::NativeKeyCode::Unidentified,
                        ),
                    );
                    s.flush_auto_field_events(win);
                    s.reveal_auto_field_caret(win);
                    s.sync_ime(win);
                    win.request_redraw();
                });
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: winit::event::StartCause) {
        self.fire_due();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.sleep(event_loop, None);
    }

    /// The browser keeps the page for its back button.
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.set_running(false);
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.end_app();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, id, event);
    }
}
