use super::EayApp;
#[cfg(target_arch = "wasm32")]
use super::UserEvent;
#[cfg(not(target_arch = "wasm32"))]
use super::drag_pointer::pointer_in_window;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;
use crate::element::UiArena;
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use winit::event::WindowEvent;
#[cfg(target_arch = "wasm32")]
use winit::event_loop::EventLoopProxy;

/// A file dropped onto the window from the OS file manager (native) or the browser (web).
///
/// On native, [`Self::path`] is set and [`Self::read_bytes`] reads the file from disk.
/// On web, the browser hands over the contents, so [`Self::read_bytes`] returns them
/// and [`Self::path`] is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroppedFile {
    name: String,
    path: Option<PathBuf>,
    bytes: Option<Vec<u8>>,
}

impl DroppedFile {
    /// File name including its extension, for example `logo.png`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Filesystem path on native desktop; `None` on the web.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Reads the file contents on both native and web.
    ///
    /// # Errors
    /// Returns an I/O error if the native file cannot be read, or if the web file
    /// data was not delivered.
    pub fn read_bytes(&self) -> std::io::Result<Vec<u8>> {
        if let Some(bytes) = &self.bytes {
            return Ok(bytes.clone());
        }
        match &self.path {
            Some(path) => std::fs::read(path),
            None => Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "dropped file has no data",
            )),
        }
    }

    /// Creates a [`DroppedFile`] from a filesystem path.
    #[must_use]
    pub fn from_path_raw(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Self {
            name,
            path: Some(path),
            bytes: None,
        }
    }

    /// Creates a [`DroppedFile`] from an in-memory buffer and filename.
    #[must_use]
    pub fn from_bytes_raw(name: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            name: name.into(),
            path: None,
            bytes: Some(bytes),
        }
    }

    /// File size in bytes when known (in-memory length or native file metadata).
    #[must_use]
    pub fn size_bytes(&self) -> Option<u64> {
        if let Some(bytes) = &self.bytes {
            return Some(bytes.len() as u64);
        }
        self.path
            .as_deref()
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
    }

    /// Lowercase file extension without the leading dot, if present.
    #[must_use]
    pub fn extension(&self) -> Option<String> {
        Path::new(&self.name)
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn from_path(path: PathBuf) -> Self {
        Self::from_path_raw(path)
    }

    #[cfg(target_arch = "wasm32")]
    fn from_bytes(name: String, bytes: Vec<u8>) -> Self {
        Self::from_bytes_raw(name, bytes)
    }
}

/// Ends the hover and hands `file` to the app, with the drop area at `pos`.
pub(super) fn deliver_file_drop<A: EayApp>(
    app: &mut A,
    arena: &mut UiArena,
    file: DroppedFile,
    pos: (f32, f32),
) {
    let zone = arena.file_zone_at(pos);
    arena.clear_files_hover();
    app.on_file_drop_in(zone, file, pos);
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Routes native OS file-drop events from `window_event`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn handle_file_event(&mut self, win: &mut WindowState, event: WindowEvent) {
        match event {
            WindowEvent::HoveredFile(_) => {
                self.apply_file_hover(win, true, pointer_in_window(&win.window));
            }
            WindowEvent::HoveredFileCancelled => self.apply_file_hover(win, false, None),
            WindowEvent::DroppedFile(path) => {
                let (x, y) = pointer_in_window(&win.window).unwrap_or(win.cursor_pos);
                self.apply_file_drop(win, DroppedFile::from_path(path), x, y);
            }
            _ => {}
        }
    }

    /// Updates where files hover over the window, or that none do.
    pub(super) fn apply_file_hover(
        &mut self,
        win: &mut WindowState,
        hovering: bool,
        pos: Option<(f32, f32)>,
    ) {
        if (win.arena.files_hovering, win.arena.files_hover_pos) == (hovering, pos) {
            return;
        }
        if hovering {
            win.arena.set_files_hover(pos);
        } else {
            win.arena.clear_files_hover();
        }
        win.request_redraw();
    }

    /// Follows files that hover over the window; winit sends no event when they move.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn track_file_hover(&mut self, win: &mut WindowState) {
        if win.arena.files_hovering {
            self.apply_file_hover(win, true, pointer_in_window(&win.window));
        }
    }

    /// Clears the hover flag and hands one dropped file to the app.
    pub(super) fn apply_file_drop(
        &mut self,
        win: &mut WindowState,
        file: DroppedFile,
        x: f32,
        y: f32,
    ) {
        deliver_file_drop(&mut self.app, &mut win.arena, file, (x, y));
        self.mark_app_mutated();
        win.request_redraw();
    }
}

/// Attaches browser drag-and-drop listeners to the window (WASM only).
///
/// `winit` does not forward file drops on the web, so the listeners are installed
/// here. Each dropped file is read with `File.arrayBuffer()` and delivered as a
/// [`UserEvent::FileDropped`] with the pointer position relative to the canvas.
#[cfg(target_arch = "wasm32")]
pub(super) fn install_web_listeners(proxy: EventLoopProxy<UserEvent>) {
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    let hover_proxy = proxy.clone();
    let on_hover =
        Closure::<dyn FnMut(bool, f64, f64)>::new(move |hovering: bool, x: f64, y: f64| {
            let pos = hovering.then_some((x as f32, y as f32));
            let _ = hover_proxy.send_event(UserEvent::FileHover(pos));
        });
    let on_drop = Closure::<dyn FnMut(JsValue, JsValue, f64, f64)>::new(
        move |name: JsValue, bytes: JsValue, x: f64, y: f64| {
            let name = name.as_string().unwrap_or_default();
            let bytes = js_sys::Uint8Array::new(&bytes).to_vec();
            let file = DroppedFile::from_bytes(name, bytes);
            let _ = proxy.send_event(UserEvent::FileDropped(file, x as f32, y as f32));
        },
    );
    web::install_file_drop(on_hover.as_ref(), on_drop.as_ref());
    on_hover.forget();
    on_drop.forget();
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function eayui_core_install_file_drop(onHover, onDrop) {
  let depth = 0;
  const hasFiles = (ev) =>
    !!(ev.dataTransfer && ev.dataTransfer.types &&
       Array.prototype.indexOf.call(ev.dataTransfer.types, 'Files') !== -1);
  const canvasOffset = () => {
    const el = document.getElementById('eayui-canvas');
    const r = el ? el.getBoundingClientRect() : { left: 0, top: 0 };
    return [r.left, r.top];
  };
  const hover = (ev) => {
    const [left, top] = canvasOffset();
    onHover(true, ev.clientX - left, ev.clientY - top);
  };
  window.addEventListener('dragenter', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    depth += 1;
    hover(ev);
  });
  window.addEventListener('dragover', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    ev.dataTransfer.dropEffect = 'copy';
    hover(ev);
  });
  window.addEventListener('dragleave', (ev) => {
    if (!hasFiles(ev)) return;
    depth = Math.max(0, depth - 1);
    if (depth === 0) onHover(false, 0, 0);
  });
  window.addEventListener('drop', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    depth = 0;
    onHover(false, 0, 0);
    const [left, top] = canvasOffset();
    const x = ev.clientX - left;
    const y = ev.clientY - top;
    for (const file of Array.from(ev.dataTransfer.files)) {
      file.arrayBuffer().then(
        (buf) => onDrop(file.name, new Uint8Array(buf), x, y),
        () => {}
      );
    }
  });
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = eayui_core_install_file_drop)]
        pub(super) fn install_file_drop(on_hover: &JsValue, on_drop: &JsValue);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn dropped_file_takes_name_and_path_from_os_path() {
        let file = DroppedFile::from_path(PathBuf::from("/tmp/assets/logo.png"));
        assert_eq!(file.name(), "logo.png");
        assert_eq!(file.path(), Some(Path::new("/tmp/assets/logo.png")));
    }

    #[test]
    fn read_bytes_reads_native_file_from_disk() {
        let dir = std::env::temp_dir().join("eayui-file-drop-test");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("note.txt");
        std::fs::write(&path, b"hello drop").expect("write fixture");
        let file = DroppedFile::from_path(path);
        assert_eq!(file.read_bytes().expect("read"), b"hello drop");
    }

    #[test]
    fn read_bytes_reports_missing_data() {
        let file = DroppedFile::from_path(PathBuf::from("/definitely/not/here.bin"));
        assert!(file.read_bytes().is_err());
    }
}
