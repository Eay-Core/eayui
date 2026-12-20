use super::gpu::GpuContext;
use super::runner::EayWindowRunner;
use super::{EayApp, UserEvent};
use crate::error::EayError;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::{Window, WindowId};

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
        if self.window.is_none() {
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

            match event_loop.create_window(attrs) {
                Ok(win) => {
                    let window = Arc::new(win);
                    if let Some(t) = window.theme() {
                        self.app.on_system_theme(t == winit::window::Theme::Dark);
                    }
                    self.arena.prefers_reduced_motion = web_win
                        .as_ref()
                        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok())
                        .flatten()
                        .is_some_and(|m| m.matches());
                    self.arena.reduced_motion = self.arena.prefers_reduced_motion;
                    self.arena.prefers_reduced_transparency = web_win
                        .as_ref()
                        .and_then(|w| w.match_media("(prefers-reduced-transparency: reduce)").ok())
                        .flatten()
                        .is_some_and(|m| m.matches());
                    self.arena.reduced_transparency = self.arena.prefers_reduced_transparency;
                    self.window = Some(window.clone());
                    if let Some(proxy) = self.proxy.clone() {
                        if let Some(win_ref) = web_win.clone() {
                            let resize_proxy = proxy.clone();
                            let on_resize =
                                wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                                    let (vw, vh) = read_web_viewport(&win_ref);
                                    let _ =
                                        resize_proxy.send_event(UserEvent::ViewportResized(vw, vh));
                                });
                            if let Some(w) = web_win.as_ref() {
                                let _ = w.add_event_listener_with_callback(
                                    "resize",
                                    on_resize.as_ref().unchecked_ref(),
                                );
                                let paste_proxy = proxy.clone();
                                let on_paste = wasm_bindgen::closure::Closure::<
                                    dyn FnMut(wasm_bindgen::JsValue),
                                >::new(
                                    move |ev: wasm_bindgen::JsValue| {
                                        let txt = super::runner_input::extract_wasm_paste_text(&ev);
                                        if !txt.is_empty() {
                                            let _ = paste_proxy
                                                .send_event(UserEvent::ClipboardPaste(txt));
                                        }
                                    },
                                );
                                let _ = w.add_event_listener_with_callback(
                                    "paste",
                                    on_paste.as_ref().unchecked_ref(),
                                );
                                on_paste.forget();
                            }
                            on_resize.forget();
                        }
                        let file_proxy = proxy.clone();
                        super::file_drop::install_web_listeners(file_proxy);
                        wasm_bindgen_futures::spawn_local(async move {
                            let res = GpuContext::new_async(window.clone())
                                .await
                                .map(|gpu| (window, gpu));
                            let _ = proxy.send_event(UserEvent::GpuReady(res));
                        });
                    }
                }
                Err(err) => {
                    self.startup_error = Some(EayError::WindowCreation(err));
                    event_loop.exit();
                }
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Redraw => {
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            UserEvent::Message(boxed) => self.deliver_dispatched_message(boxed),
            UserEvent::FileHover(hovering) => self.apply_file_hover(hovering),
            UserEvent::FileDropped(file, x, y) => self.apply_file_drop(file, x, y),
            UserEvent::GpuReady(Ok((window, mut gpu))) => {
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
                self.scale_factor = scale;
                self.gpu = Some(gpu);
                window.request_redraw();
            }
            UserEvent::GpuReady(Err(err)) => {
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
            UserEvent::ViewportResized(vw, vh) => {
                if let Some(win) = &self.window {
                    let logical = winit::dpi::LogicalSize::new(vw.max(320.0), vh.max(240.0));
                    let _ = win.request_inner_size(logical);
                    let scale = (win.scale_factor() as f32).max(0.1);
                    self.scale_factor = scale;
                    if let Some(gpu) = &mut self.gpu {
                        gpu.set_scale_factor(scale);
                        let phys_w = (vw.max(320.0) * f64::from(scale)).round() as u32;
                        let phys_h = (vh.max(240.0) * f64::from(scale)).round() as u32;
                        gpu.resize(phys_w.max(1), phys_h.max(1));
                    }
                    win.request_redraw();
                }
            }
            UserEvent::ClipboardPaste(text) => {
                self.clipboard_text = text.clone();
                self.paste_text(text);
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            UserEvent::ClipboardRead(text) => {
                // Empty means the browser denied/failed the read: use the in-app clipboard.
                let text = if text.is_empty() {
                    self.clipboard_text.clone()
                } else {
                    text
                };
                self.paste_text(text);
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.handle_window_event(event_loop, event);
    }
}
