//! Non-blocking native and web file open / save / folder dialogs.

use std::path::PathBuf;

use super::DroppedFile;

/// File-extension filter shown in an open or save file dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilter {
    /// Human-readable filter name (e.g. `"Images"`).
    pub name: String,
    /// Lowercase extensions without a leading dot (e.g. `["png", "jpg"]`). `"*"` allows any file.
    pub extensions: Vec<String>,
}

impl FileFilter {
    /// Creates a new [`FileFilter`].
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        extensions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            name: name.into(),
            extensions: extensions
                .into_iter()
                .map(|e| e.into().trim_start_matches('.').to_ascii_lowercase())
                .filter(|e| !e.is_empty())
                .collect(),
        }
    }
}

/// Operation performed by a [`FileDialogRequest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileDialogKind {
    /// Pick a single file to open.
    OpenFile,
    /// Pick one or more files to open.
    OpenFiles,
    /// Pick a directory (native desktop only; web returns an error).
    PickFolder,
    /// Save `bytes` to a user-chosen file (native writes to disk; web downloads a Blob).
    SaveFile {
        /// Suggested filename (e.g. `"export.json"`).
        default_name: Option<String>,
        /// Bytes to write once the user confirms.
        bytes: Vec<u8>,
    },
}

/// Parameters for [`super::AppHandle::open_file_dialog`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDialogRequest {
    /// Dialog operation kind.
    pub kind: FileDialogKind,
    /// Optional dialog title (native desktop).
    pub title: Option<String>,
    /// Optional starting directory (native desktop).
    pub directory: Option<PathBuf>,
    /// Extension filters.
    pub filters: Vec<FileFilter>,
}

impl FileDialogRequest {
    /// Creates a request to open one file.
    #[must_use]
    pub fn open_file() -> Self {
        Self::new(FileDialogKind::OpenFile)
    }

    /// Creates a request to open one or more files.
    #[must_use]
    pub fn open_files() -> Self {
        Self::new(FileDialogKind::OpenFiles)
    }

    /// Creates a request to pick a folder.
    #[must_use]
    pub fn pick_folder() -> Self {
        Self::new(FileDialogKind::PickFolder)
    }

    /// Creates a request to save `bytes` with an optional suggested filename.
    #[must_use]
    pub fn save_file(default_name: Option<impl Into<String>>, bytes: Vec<u8>) -> Self {
        Self::new(FileDialogKind::SaveFile {
            default_name: default_name.map(Into::into),
            bytes,
        })
    }

    fn new(kind: FileDialogKind) -> Self {
        Self {
            kind,
            title: None,
            directory: None,
            filters: Vec::new(),
        }
    }

    /// Sets the dialog title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the starting directory (native desktop only).
    #[must_use]
    pub fn directory(mut self, dir: impl Into<PathBuf>) -> Self {
        self.directory = Some(dir.into());
        self
    }

    /// Appends a [`FileFilter`].
    #[must_use]
    pub fn filter(
        mut self,
        name: impl Into<String>,
        extensions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.filters.push(FileFilter::new(name, extensions));
        self
    }
}

/// Outcome delivered back to the app as a message when a file dialog finishes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileDialogResult {
    /// User picked one or more files (or saved to a path).
    Selected(Vec<DroppedFile>),
    /// User dismissed the dialog without choosing a file.
    Cancelled,
    /// Dialog failed or the requested operation is unsupported on this platform.
    Error(String),
}

/// Shows the system's file dialog as a child of `parent` and calls `done` on another thread when
/// it closes. Must run on the main thread, because macOS opens dialogs only there.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(super) fn show_native_dialog(
    req: FileDialogRequest,
    parent: std::sync::Arc<winit::window::Window>,
    done: impl FnOnce(FileDialogResult) + Send + 'static,
) {
    let mut dialog = rfd::AsyncFileDialog::new().set_parent(&*parent);
    if let Some(title) = req.title {
        dialog = dialog.set_title(title);
    }
    if let Some(directory) = req.directory {
        dialog = dialog.set_directory(directory);
    }
    let saves = matches!(req.kind, FileDialogKind::SaveFile { .. });
    for filter in native_filters(req.filters, saves) {
        dialog = dialog.add_filter(&filter.name, &filter.extensions);
    }
    let one = |file: Option<rfd::FileHandle>| file.into_iter().collect::<Vec<_>>();
    match req.kind {
        FileDialogKind::OpenFile => {
            let picked = dialog.pick_file();
            finish(async move { one(picked.await) }, None, parent, done);
        }
        FileDialogKind::OpenFiles => {
            let picked = dialog.pick_files();
            finish(
                async move { picked.await.unwrap_or_default() },
                None,
                parent,
                done,
            );
        }
        FileDialogKind::PickFolder => {
            let picked = dialog.pick_folder();
            finish(async move { one(picked.await) }, None, parent, done);
        }
        FileDialogKind::SaveFile {
            default_name,
            bytes,
        } => {
            if let Some(name) = default_name {
                dialog = dialog.set_file_name(name);
            }
            let picked = dialog.save_file();
            finish(async move { one(picked.await) }, Some(bytes), parent, done);
        }
    }
}

/// The filters as the system's dialog understands them.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn native_filters(mut filters: Vec<FileFilter>, saves: bool) -> Vec<FileFilter> {
    let any_file = |filter: &FileFilter| filter.extensions.iter().any(|e| e == "*");
    if cfg!(target_os = "macos") {
        // macOS joins the filters of an open dialog into one and knows no wildcard.
        if !saves && filters.iter().any(any_file) {
            return Vec::new();
        }
        for filter in filters.iter_mut().filter(|f| any_file(f)) {
            filter.extensions.clear();
        }
    }
    // Not for saving: KDE takes the extension it adds to a name from the pattern.
    if cfg!(target_os = "linux") && !saves {
        for extension in filters.iter_mut().flat_map(|f| &mut f.extensions) {
            *extension = any_case(extension);
        }
    }
    filters
}

/// `jpg` as the pattern `[jJ][pP][gG]`: Linux dialogs tell `a.JPG` from `a.jpg`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn any_case(extension: &str) -> String {
    let mut pattern = String::new();
    for c in extension.chars() {
        if c.is_ascii_alphabetic() {
            pattern.extend(['[', c.to_ascii_lowercase(), c.to_ascii_uppercase(), ']']);
        } else {
            pattern.push(c);
        }
    }
    pattern
}

/// Waits for the dialog without blocking the window, then writes `save` to the chosen file.
/// `parent` stays alive until then, because the dialog refers to it.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn finish(
    picked: impl Future<Output = Vec<rfd::FileHandle>> + Send + 'static,
    save: Option<Vec<u8>>,
    parent: std::sync::Arc<winit::window::Window>,
    done: impl FnOnce(FileDialogResult) + Send + 'static,
) {
    std::thread::spawn(move || {
        let paths = pollster::block_on(picked)
            .iter()
            .map(|file| file.path().to_path_buf())
            .collect();
        drop(parent);
        done(finalize_native_paths(save, paths));
    });
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn finalize_native_paths(save: Option<Vec<u8>>, paths: Vec<PathBuf>) -> FileDialogResult {
    let Some(first) = paths.first() else {
        return FileDialogResult::Cancelled;
    };
    if let Some(bytes) = save
        && let Err(e) = std::fs::write(first, bytes)
    {
        return FileDialogResult::Error(format!("failed to write {}: {e}", first.display()));
    }
    FileDialogResult::Selected(paths.into_iter().map(DroppedFile::from_path_raw).collect())
}

/// Runs a browser file dialog asynchronously and invokes `done` with the [`FileDialogResult`].
#[cfg(target_arch = "wasm32")]
pub(super) fn run_web_dialog(
    req: FileDialogRequest,
    done: impl FnOnce(FileDialogResult) + 'static,
) {
    use wasm_bindgen::closure::Closure;

    match req.kind {
        FileDialogKind::PickFolder => {
            done(FileDialogResult::Error(
                "Folder picker is not supported in this browser".into(),
            ));
        }
        FileDialogKind::SaveFile {
            default_name,
            bytes,
        } => {
            let name = default_name.unwrap_or_else(|| "download.bin".into());
            let arr = js_sys::Uint8Array::from(bytes.as_slice());
            web::download_blob(&name, &arr.into());
            done(FileDialogResult::Selected(vec![
                DroppedFile::from_bytes_raw(name, bytes),
            ]));
        }
        FileDialogKind::OpenFile | FileDialogKind::OpenFiles => {
            let multiple = matches!(req.kind, FileDialogKind::OpenFiles);
            let extensions = || req.filters.iter().flat_map(|f| &f.extensions);
            let accept = if extensions().any(|e| e == "*") {
                String::new()
            } else {
                let dotted: Vec<_> = extensions().map(|e| format!(".{e}")).collect();
                dotted.join(",")
            };
            let done = std::rc::Rc::new(std::cell::RefCell::new(Some(done)));
            let done_ok = done.clone();
            let on_picked = Closure::once(move |names: js_sys::Array, blobs: js_sys::Array| {
                let mut files = Vec::new();
                let len = names.length().min(blobs.length());
                for i in 0..len {
                    let name = names.get(i).as_string().unwrap_or_default();
                    let bytes = js_sys::Uint8Array::new(&blobs.get(i)).to_vec();
                    files.push(DroppedFile::from_bytes_raw(name, bytes));
                }
                if let Some(cb) = done_ok.borrow_mut().take() {
                    if files.is_empty() {
                        cb(FileDialogResult::Cancelled);
                    } else {
                        cb(FileDialogResult::Selected(files));
                    }
                }
            });
            let on_cancel = Closure::once(move || {
                if let Some(cb) = done.borrow_mut().take() {
                    cb(FileDialogResult::Cancelled);
                }
            });
            web::open_file_input(multiple, &accept, on_picked.as_ref(), on_cancel.as_ref());
            on_picked.forget();
            on_cancel.forget();
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function eayui_core_open_file_input(multiple, accept, onPicked, onCancel) {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = !!multiple;
  if (accept) input.accept = accept;
  input.style.display = 'none';
  document.body.appendChild(input);
  let settled = false;
  const cleanup = () => { if (input.parentNode) input.parentNode.removeChild(input); };
  input.addEventListener('change', () => {
    settled = true;
    const files = Array.from(input.files || []);
    cleanup();
    if (!files.length) { onCancel(); return; }
    Promise.all(files.map((f) => f.arrayBuffer().then((b) => [f.name, new Uint8Array(b)])))
      .then((pairs) => {
        const names = pairs.map((p) => p[0]);
        const blobs = pairs.map((p) => p[1]);
        onPicked(names, blobs);
      }, () => onCancel());
  });
  input.addEventListener('cancel', () => {
    if (!settled) { settled = true; cleanup(); onCancel(); }
  });
  input.click();
}
export function eayui_core_download_blob(name, bytes) {
  const blob = new Blob([bytes]);
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = eayui_core_open_file_input)]
        pub(super) fn open_file_input(
            multiple: bool,
            accept: &str,
            on_picked: &JsValue,
            on_cancel: &JsValue,
        );
        #[wasm_bindgen(js_name = eayui_core_download_blob)]
        pub(super) fn download_blob(name: &str, bytes: &JsValue);
    }
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod tests {
    use super::*;

    #[test]
    fn filters_match_any_file_and_any_case() {
        assert_eq!(any_case("jpg"), "[jJ][pP][gG]");
        assert_eq!(any_case("*"), "*");
        assert_eq!(any_case("mp3"), "[mM][pP]3");

        let filters = || {
            vec![
                FileFilter::new("Images", ["png"]),
                FileFilter::new("All", ["*"]),
            ]
        };
        let (open, save) = (
            native_filters(filters(), false),
            native_filters(filters(), true),
        );
        if cfg!(target_os = "macos") {
            assert!(open.is_empty());
            assert_eq!(save[0].extensions, ["png"]);
            assert!(save[1].extensions.is_empty());
        } else {
            assert_eq!(save[0].extensions, ["png"]);
            assert_eq!(open[1].extensions, ["*"]);
        }
    }

    #[test]
    fn saving_writes_to_the_chosen_name_in_any_language() {
        let dir = std::env::temp_dir().join(format!("eayui-dialog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("文件-é.txt");
        let result = finalize_native_paths(Some(b"hello".to_vec()), vec![path.clone()]);
        let FileDialogResult::Selected(files) = result else {
            panic!("expected a file, got {result:?}");
        };
        assert_eq!(files[0].path(), Some(path.as_path()));
        assert_eq!(files[0].read_bytes().expect("read back"), b"hello");
        std::fs::remove_dir_all(&dir).expect("clean up");

        let missing = finalize_native_paths(Some(Vec::new()), vec![path]);
        assert!(matches!(missing, FileDialogResult::Error(_)));
        assert_eq!(
            finalize_native_paths(None, Vec::new()),
            FileDialogResult::Cancelled
        );
    }
}
