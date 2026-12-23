//! Hands a node's files and text to the operating system's drag and drop (#273). winit only
//! receives drags, so each platform starts them here.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", test))]
mod preview;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

use super::EayApp;
use super::UserEvent;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::{DragOut, DragOutcome};
#[cfg(target_os = "linux")]
use std::time::Duration;

/// Drags out of the app's windows.
pub(super) struct DragOuts<M> {
    /// The app's message for the source that is being dragged, if it carries one.
    running: Option<Option<M>>,
    /// The outer `None` until a window first has a drag source, the inner one without Wayland.
    #[cfg(target_os = "linux")]
    wayland: Option<Option<wayland::Link>>,
}

impl<M> Default for DragOuts<M> {
    fn default() -> Self {
        Self {
            running: None,
            #[cfg(target_os = "linux")]
            wayland: None,
        }
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Starts the drag when the pointer has pulled a drag source far enough.
    pub(super) fn begin_drag_out(&mut self, win: &mut WindowState) -> bool {
        let Some(held) = win.arena.take_drag_out(win.cursor_pos) else {
            return false;
        };
        // The system may have dropped an earlier drag without a word.
        self.finish_drag_out(DragOutcome::Cancelled);
        self.drag_out.running = Some(win.arena.message_for(held.source));
        win.pointer_left();
        if !self.start_system_drag(win, absolute(held.content)) {
            self.finish_drag_out(DragOutcome::Cancelled);
        }
        win.request_redraw();
        true
    }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn start_system_drag(&mut self, win: &WindowState, content: DragOut) -> bool {
        let proxy = self.access_proxy.clone();
        let done = move |outcome| {
            let _ = proxy.send_event(UserEvent::DragOutEnded(outcome));
        };
        #[cfg(target_os = "macos")]
        let started = macos::start(&win.window, &content, done);
        #[cfg(target_os = "windows")]
        let started = windows::start(&win.window, &content, done);
        started
    }

    #[cfg(target_os = "linux")]
    fn start_system_drag(&mut self, win: &WindowState, content: DragOut) -> bool {
        let picture = preview::draw(
            &mut self.text_engine,
            self.app.theme(),
            &content,
            win.scale_factor,
        );
        if let Some(Some(link)) = &mut self.drag_out.wayland {
            return link.start(&win.window, content, &picture, win.scale_factor);
        }
        if super::drag_pointer::x11_id(&win.window).is_none() {
            return false;
        }
        let proxy = self.access_proxy.clone();
        std::thread::spawn(move || {
            let outcome = x11::run(&content, &picture).unwrap_or(DragOutcome::Cancelled);
            let _ = proxy.send_event(UserEvent::DragOutEnded(outcome));
        });
        true
    }

    /// Tells the app how the drag ended.
    pub(super) fn finish_drag_out(&mut self, outcome: DragOutcome) {
        let Some(source) = self.drag_out.running.take() else {
            return;
        };
        if let Some(source) = source {
            self.app.on_drag_out(source, outcome);
            self.mark_app_mutated();
        }
        for win in self.windows.values() {
            win.request_redraw();
        }
    }

    /// Takes in what Wayland sent. winit wakes the loop only for its own events, so this returns
    /// when to look again while a drag is under way.
    #[cfg(target_os = "linux")]
    pub(super) fn poll_drag_out(&mut self) -> Option<Duration> {
        let windows = &self.windows;
        let link = &mut self.drag_out.wayland;
        if link.is_none() {
            let win = windows.values().find(|win| win.arena.has_drag_sources())?;
            *link = Some(wayland::Link::open(&win.window));
        }
        let link = link.as_mut()?.as_mut()?;
        if let Some(outcome) = link.poll() {
            self.finish_drag_out(outcome);
            return None;
        }
        link.dragging().then_some(Duration::from_millis(30))
    }
}

/// Other apps do not share this one's working directory.
fn absolute(mut content: DragOut) -> DragOut {
    for path in &mut content.files {
        if let Ok(full) = std::path::absolute(&path) {
            *path = full;
        }
    }
    content
}

/// The files as `text/uri-list`.
#[cfg(any(target_os = "linux", test))]
fn uri_list(files: &[std::path::PathBuf]) -> String {
    use std::fmt::Write;
    let mut list = String::new();
    for file in files {
        list.push_str("file://");
        for &byte in file.as_os_str().as_encoded_bytes() {
            if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
                list.push(byte.into());
            } else {
                let _ = write!(list, "%{byte:02X}");
            }
        }
        list.push_str("\r\n");
    }
    list
}

/// The formats Linux apps ask for, with their content.
#[cfg(any(target_os = "linux", test))]
fn formats(content: &DragOut) -> Vec<(&'static str, Vec<u8>)> {
    let mut formats = Vec::new();
    if !content.files.is_empty() {
        formats.push(("text/uri-list", uri_list(&content.files).into_bytes()));
    }
    if let Some(text) = &content.text {
        for name in ["text/plain;charset=utf-8", "UTF8_STRING"] {
            formats.push((name, text.clone().into_bytes()));
        }
    }
    formats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_list_escapes_names() {
        let files = ["/tmp/a b.txt".into(), "/tmp/é#1".into()];
        assert_eq!(
            uri_list(&files),
            "file:///tmp/a%20b.txt\r\nfile:///tmp/%C3%A9%231\r\n"
        );
    }

    #[test]
    fn text_is_offered_only_when_given() {
        let files = DragOut::files(["/a"]);
        assert_eq!(formats(&files).len(), 1);
        assert_eq!(formats(&files.text("a")).len(), 3);
    }
}
