//! Keeps the app's state across restarts during development (`dev-state` feature, #262).
//!
//! The state is written whenever a frame shows it changed, not when the app closes, so it
//! survives being killed by a rebuild or crashing. Native apps use the file named by
//! `EAYUI_STATE_FILE`, which `cargo xtask dev` sets; the web uses `sessionStorage`, so a page
//! reload keeps the state and a new tab starts fresh.

use super::EayApp;

/// Where the state goes, and what was written last.
pub(super) struct DevState {
    #[cfg(not(target_arch = "wasm32"))]
    file: Option<std::path::PathBuf>,
    last: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl DevState {
    pub(super) fn open() -> Self {
        Self::at(std::env::var_os("EAYUI_STATE_FILE").map(Into::into))
    }

    fn at(file: Option<std::path::PathBuf>) -> Self {
        Self { file, last: None }
    }

    fn read(&self) -> Option<String> {
        std::fs::read_to_string(self.file.as_ref()?).ok()
    }

    fn write(&self, state: &str) {
        let Some(file) = &self.file else { return };
        // Write next to the file, then swap: a kill in between must not leave half a state.
        let part = file.with_extension("part");
        if let Err(err) = std::fs::write(&part, state).and_then(|()| std::fs::rename(&part, file)) {
            eprintln!(
                "eayui: could not save the state to {}: {err}",
                file.display()
            );
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl DevState {
    pub(super) fn open() -> Self {
        Self { last: None }
    }

    /// The storage and a key of its own for each page of the site.
    fn storage() -> Option<(web_sys::Storage, String)> {
        let window = web_sys::window()?;
        let key = format!("eayui-dev-state:{}", window.location().pathname().ok()?);
        Some((window.session_storage().ok()??, key))
    }

    fn read(&self) -> Option<String> {
        let (storage, key) = Self::storage()?;
        storage.get_item(&key).ok()?
    }

    fn write(&self, state: &str) {
        if let Some((storage, key)) = Self::storage() {
            let _ = storage.set_item(&key, state);
        }
    }
}

impl DevState {
    /// Hands the saved state to the app, if there is one.
    pub(super) fn restore<A: EayApp>(&mut self, app: &mut A) {
        if let Some(state) = self.read() {
            app.restore_state(&state);
        }
    }

    /// Saves the state if it changed since the last call.
    pub(super) fn save<A: EayApp>(&mut self, app: &A) {
        let state = app.save_state();
        if state != self.last {
            if let Some(state) = &state {
                self.write(state);
            }
            self.last = state;
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::element::{NodeId, UiArena, div};
    use crate::theme::EayTheme;

    struct App {
        count: i32,
        theme: EayTheme,
    }

    impl EayApp for App {
        type Msg = ();
        fn theme(&self) -> &EayTheme {
            &self.theme
        }
        fn save_state(&self) -> Option<String> {
            (self.count >= 0).then(|| self.count.to_string())
        }
        fn restore_state(&mut self, state: &str) {
            self.count = state.parse().unwrap_or(self.count);
        }
        fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
            div().build(arena)
        }
    }

    fn app(count: i32) -> App {
        App {
            count,
            theme: EayTheme::dark(),
        }
    }

    #[test]
    fn a_restarted_app_continues_and_bad_state_is_ignored() {
        let dir = std::env::temp_dir().join(format!("eayui-dev-state-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let file = dir.join("counter.txt");
        let open = || DevState::at(Some(file.clone()));

        let mut first = app(1);
        open().restore(&mut first);
        assert_eq!(first.count, 1, "nothing saved yet");
        let mut state = open();
        state.save(&first);
        first.count = 7;
        state.save(&first);
        first.count = -1;
        state.save(&first);

        let mut second = app(0);
        open().restore(&mut second);
        assert_eq!(second.count, 7, "`None` keeps what was saved");

        std::fs::remove_file(&file).expect("saved file");
        state.last = Some("8".into());
        state.save(&app(8));
        assert!(!file.exists(), "unchanged state is not written again");

        std::fs::write(&file, "from another version").expect("write");
        open().restore(&mut second);
        assert_eq!(second.count, 7);
        std::fs::remove_dir_all(dir).expect("clean up");
    }

    #[test]
    fn without_a_file_nothing_happens() {
        let mut state = DevState::at(None);
        let mut app = app(3);
        state.save(&app);
        state.restore(&mut app);
        assert_eq!(app.count, 3);
    }
}
