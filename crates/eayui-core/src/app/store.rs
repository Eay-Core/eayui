//! One text that outlives the app: a file, or an entry in the storage of the browser.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

pub(super) struct Store {
    #[cfg(not(target_arch = "wasm32"))]
    file: PathBuf,
    #[cfg(target_arch = "wasm32")]
    storage: web_sys::Storage,
    #[cfg(target_arch = "wasm32")]
    key: String,
    last: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    /// The state of the app `id`, in the folder that the system has for it.
    pub(super) fn of_app(id: &str) -> Option<Self> {
        Some(Self::at(folder()?.join(file_name(id)?).join("state")))
    }

    pub(super) fn at(file: PathBuf) -> Self {
        Self { file, last: None }
    }

    pub(super) fn read(&self) -> Option<String> {
        std::fs::read_to_string(&self.file).ok()
    }

    /// Writes `text`, unless it is what was written last.
    pub(super) fn write(&mut self, text: &str) {
        if self.last.as_deref() == Some(text) {
            return;
        }
        match self.replace_file(text) {
            Ok(()) => self.last = Some(text.into()),
            Err(err) => eprintln!(
                "eayui: could not save the state to {}: {err}",
                self.file.display()
            ),
        }
    }

    /// Writes next to the file, then swaps: a kill in between must not leave half a state.
    fn replace_file(&self, text: &str) -> std::io::Result<()> {
        use std::io::Write;
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let part = self.file.with_extension("part");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        // It may hold what the user typed, which other users of the computer should not read.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&part)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&part, &self.file)
    }
}

/// `id` as the name of one folder.
#[cfg(not(target_arch = "wasm32"))]
fn file_name(id: &str) -> Option<String> {
    let allowed = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ');
    let name: String = id
        .chars()
        .map(|c| if allowed(c) { c } else { '_' })
        .collect();
    let name = name.trim_matches(['.', ' ']);
    (!name.is_empty()).then(|| name.into())
}

#[cfg(target_os = "android")]
fn folder() -> Option<PathBuf> {
    super::android::data_folder()
}

#[cfg(target_os = "windows")]
fn folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(Into::into)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn folder() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support"))
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(
        target_os = "android",
        target_os = "windows",
        target_os = "macos",
        target_os = "ios"
    ))
))]
fn folder() -> Option<PathBuf> {
    // The specification says to ignore a relative path.
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state")))
}

#[cfg(target_arch = "wasm32")]
impl Store {
    /// The state of the app `id`, for this browser and site.
    pub(super) fn of_app(id: &str) -> Option<Self> {
        let storage = web_sys::window()?.local_storage().ok()??;
        Some(Self::at(storage, format!("eayui-state:{id}")))
    }

    pub(super) fn at(storage: web_sys::Storage, key: String) -> Self {
        Self {
            storage,
            key,
            last: None,
        }
    }

    pub(super) fn read(&self) -> Option<String> {
        self.storage.get_item(&self.key).ok()?
    }

    /// Writes `text`, unless it is what was written last.
    pub(super) fn write(&mut self, text: &str) {
        if self.last.as_deref() != Some(text) && self.storage.set_item(&self.key, text).is_ok() {
            self.last = Some(text.into());
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn an_id_should_name_one_folder_and_not_leave_it() {
        assert_eq!(
            file_name("com.acme.notes").as_deref(),
            Some("com.acme.notes")
        );
        assert_eq!(file_name("../../etc/x").as_deref(), Some("_.._etc_x"));
        assert_eq!(file_name(".."), None);
        assert_eq!(file_name(""), None);
    }

    #[cfg(unix)]
    #[test]
    fn others_should_not_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("eayui-store-{}", std::process::id()));
        let file = folder.join("new/state");
        let mut store = Store::at(file.clone());
        assert_eq!(store.read(), None);
        store.write("draft");
        assert_eq!(store.read().as_deref(), Some("draft"));
        let mode = std::fs::metadata(&file).expect("file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(folder).expect("clean up");
    }
}
