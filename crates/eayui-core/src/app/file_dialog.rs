//! Non-blocking native and web file open / save / folder dialogs.

use std::path::PathBuf;

use super::DroppedFile;

/// File-extension filter shown in an open or save file dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilter {
    /// Human-readable filter name (e.g. `"Images"`).
    pub name: String,
    /// Lowercase extensions without a leading dot (e.g. `["png", "jpg"]`).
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
    /// Optional window title (native desktop).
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

/// Runs a native OS file dialog synchronously (called on a background thread).
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn run_native_dialog(req: FileDialogRequest) -> FileDialogResult {
    #[cfg(target_os = "macos")]
    {
        run_macos_dialog(req)
    }
    #[cfg(target_os = "linux")]
    {
        run_linux_dialog(req)
    }
    #[cfg(target_os = "windows")]
    {
        run_windows_dialog(req)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = req;
        FileDialogResult::Error("File dialogs are not supported on this platform".into())
    }
}

#[cfg(target_os = "macos")]
fn run_macos_dialog(req: FileDialogRequest) -> FileDialogResult {
    use std::process::Command;

    let prompt = req
        .title
        .as_deref()
        .map(|t| format!(" with prompt \"{}\"", escape_applescript(t)))
        .unwrap_or_default();

    let script = match &req.kind {
        FileDialogKind::OpenFile => format!("POSIX path of (choose file{prompt})"),
        FileDialogKind::OpenFiles => format!(
            "set picked to choose file{prompt} with multiple selections allowed\n\
             set out to \"\"\n\
             repeat with f in picked\n\
               set out to out & (POSIX path of f) & linefeed\n\
             end repeat\n\
             return out"
        ),
        FileDialogKind::PickFolder => format!("POSIX path of (choose folder{prompt})"),
        FileDialogKind::SaveFile { default_name, .. } => {
            let def = default_name
                .as_deref()
                .map(|n| format!(" default name \"{}\"", escape_applescript(n)))
                .unwrap_or_default();
            format!("POSIX path of (choose file name{prompt}{def})")
        }
    };

    let output = match Command::new("osascript").arg("-e").arg(&script).output() {
        Ok(o) => o,
        Err(e) => return FileDialogResult::Error(format!("failed to launch osascript: {e}")),
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("-128") || stderr.to_ascii_lowercase().contains("cancel") {
            return FileDialogResult::Cancelled;
        }
        return FileDialogResult::Error(stderr.trim().to_string());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let paths: Vec<PathBuf> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    finalize_native_paths(req.kind, paths)
}

#[cfg(target_os = "macos")]
fn escape_applescript(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(target_os = "linux")]
fn run_linux_dialog(req: FileDialogRequest) -> FileDialogResult {
    use std::process::Command;

    let mut cmd = Command::new("zenity");
    cmd.arg("--file-selection");
    if let Some(t) = &req.title {
        cmd.arg("--title").arg(t);
    }
    match &req.kind {
        FileDialogKind::OpenFile => {}
        FileDialogKind::OpenFiles => {
            cmd.arg("--multiple").arg("--separator=\n");
        }
        FileDialogKind::PickFolder => {
            cmd.arg("--directory");
        }
        FileDialogKind::SaveFile { default_name, .. } => {
            cmd.arg("--save").arg("--confirm-overwrite");
            if let Some(name) = default_name {
                cmd.arg(format!("--filename={name}"));
            }
        }
    }
    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return FileDialogResult::Error(format!("failed to launch zenity: {e}")),
    };
    if !output.status.success() {
        return FileDialogResult::Cancelled;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let paths: Vec<PathBuf> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    finalize_native_paths(req.kind, paths)
}

#[cfg(target_os = "windows")]
fn run_windows_dialog(req: FileDialogRequest) -> FileDialogResult {
    use std::process::Command;

    let ps = match &req.kind {
        FileDialogKind::OpenFile => "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.OpenFileDialog; \
             if ($d.ShowDialog() -eq 'OK') { $d.FileName }"
            .to_string(),
        FileDialogKind::OpenFiles => "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.OpenFileDialog; \
             $d.Multiselect = $true; \
             if ($d.ShowDialog() -eq 'OK') { $d.FileNames -join \"`n\" }"
            .to_string(),
        FileDialogKind::PickFolder => "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
             if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }"
            .to_string(),
        FileDialogKind::SaveFile { default_name, .. } => {
            let def = default_name
                .as_deref()
                .map(|n| format!("$d.FileName = '{}'; ", n.replace('\'', "''")))
                .unwrap_or_default();
            format!(
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.SaveFileDialog; \
                 {def}if ($d.ShowDialog() -eq 'OK') {{ $d.FileName }}"
            )
        }
    };
    let output = match Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &ps])
        .output()
    {
        Ok(o) => o,
        Err(e) => return FileDialogResult::Error(format!("failed to launch powershell: {e}")),
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let paths: Vec<PathBuf> = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    finalize_native_paths(req.kind, paths)
}

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn finalize_native_paths(kind: FileDialogKind, paths: Vec<PathBuf>) -> FileDialogResult {
    if paths.is_empty() {
        return FileDialogResult::Cancelled;
    }
    if let FileDialogKind::SaveFile { bytes, .. } = kind {
        let dest = &paths[0];
        if let Err(e) = std::fs::write(dest, &bytes) {
            return FileDialogResult::Error(format!("failed to write {}: {e}", dest.display()));
        }
    }
    let files = paths.into_iter().map(DroppedFile::from_path_raw).collect();
    FileDialogResult::Selected(files)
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
            let accept: String = req
                .filters
                .iter()
                .flat_map(|f| f.extensions.iter().map(|e| format!(".{e}")))
                .collect::<Vec<_>>()
                .join(",");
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
