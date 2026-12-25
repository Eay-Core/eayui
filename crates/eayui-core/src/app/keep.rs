//! Keeps the state of the app and its main window until the next run (#312).

use super::runner::EayWindowRunner;
use super::store::Store;
use super::{EayApp, TestHarness};
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use super::{WindowConfig, window_state::WindowState};
use crate::element::UiArena;

/// First line of the text. A text that begins otherwise is ignored.
const HEADER: &str = "eayui-state 1\n";
/// The rest of the text after this line is what the app returned.
const APP: &str = "app\n";

/// Where the main window was, in logical pixels, except for the position: that is in physical
/// ones where the system counts the desktop in them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Place {
    size: (f64, f64),
    maximized: bool,
    at: Option<(f64, f64)>,
}

impl Place {
    fn line(&self) -> String {
        let (w, h) = self.size;
        let at = self.at.map(|(x, y)| format!(" {x} {y}"));
        format!(
            "window {w} {h} {}{}\n",
            self.maximized,
            at.unwrap_or_default()
        )
    }

    fn parse(line: &str) -> Option<Self> {
        let mut parts = line.strip_prefix("window ")?.split(' ');
        let number = |part: Option<&str>| part?.parse::<f64>().ok().filter(|n| n.is_finite());
        let size = (number(parts.next())?, number(parts.next())?);
        let maximized = parts.next()?.parse().ok()?;
        let at = number(parts.next()).zip(number(parts.next()));
        (size.0 >= 1.0 && size.1 >= 1.0).then_some(Self {
            size,
            maximized,
            at,
        })
    }
}

/// Everything that is kept, as one text.
fn save<A: EayApp>(app: &A, arena: &UiArena, place: Option<&Place>) -> String {
    let mut text = String::from(HEADER);
    text.extend(place.map(Place::line));
    text += &arena.kept_lines();
    if let Some(state) = app.save_state() {
        text += APP;
        text += &state;
    }
    text
}

/// A text of [`save`], taken apart: the place of the window, the lines of the arena, and the
/// state of the app.
fn read(text: &str) -> (Option<Place>, &str, Option<&str>) {
    let Some(text) = text.strip_prefix(HEADER) else {
        return (None, "", None);
    };
    let (lines, app) = match text.strip_prefix(APP) {
        Some(app) => ("", Some(app)),
        None => match text.split_once(&format!("\n{APP}")) {
            Some((lines, app)) => (lines, Some(app)),
            None => (text, None),
        },
    };
    match lines.split_once('\n').unwrap_or((lines, "")) {
        (first, rest) if first.starts_with("window ") => (Place::parse(first), rest, app),
        _ => (None, lines, app),
    }
}

pub(super) struct Kept {
    store: Store,
    place: Option<Place>,
    /// For the arena of the main window, which comes later.
    lines: String,
}

impl Kept {
    /// Gives `app` its state of the last run, if it wants to keep any.
    pub(super) fn open<A: EayApp>(app: &mut A) -> Option<Self> {
        Some(Self::from_store(app, Store::of_app(app.state_id()?)?))
    }

    fn from_store<A: EayApp>(app: &mut A, mut store: Store) -> Self {
        let text = store.read().unwrap_or_default();
        let (place, lines, state) = read(&text);
        if let Some(state) = state {
            // If the app cannot take it and panics, the next start is a fresh one.
            store.write("");
            app.restore_state(state);
            store.write(&text);
        }
        Self {
            store,
            place,
            lines: lines.into(),
        }
    }
}

impl<A: EayApp> TestHarness<A> {
    /// What the app keeps until its next run, as when it ends: [`EayApp::save_state`] and the parts
    /// of the main window that call [`UiArena::keep_state`]. Also without an
    /// [`EayApp::state_id`].
    #[must_use]
    pub fn saved_state(&self) -> String {
        save(self.app(), self.arena(), None)
    }

    /// Starts `app` with the text of an earlier [`Self::saved_state`], as [`Self::new`].
    pub fn restored(mut app: A, saved: &str) -> Self {
        let (_, lines, state) = read(saved);
        if let Some(state) = state {
            app.restore_state(state);
        }
        Self::start(app, 1280.0, 800.0, lines)
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Gives the arena of the main window its state of the last run.
    pub(super) fn restore_arena(&mut self, arena: &mut UiArena) {
        if let Some(kept) = &mut self.kept {
            arena.restore_lines(&std::mem::take(&mut kept.lines));
        }
    }

    /// Saves now, if the app wants to keep its state.
    pub(super) fn keep_state(&mut self) {
        let main = self.windows.values().find(|win| win.key.is_main());
        if let (Some(kept), Some(win)) = (&mut self.kept, main) {
            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
            kept.look_at(win);
            let text = save(&self.app, &win.arena, kept.place.as_ref());
            kept.store.write(&text);
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
impl Kept {
    /// Remembers where the window is. The size and position of a maximised window are those that
    /// it had before.
    pub(super) fn look_at(&mut self, win: &WindowState) {
        let window = &win.window;
        if window.fullscreen().is_some() || window.is_minimized() == Some(true) {
            return;
        }
        let (scale, maximized) = (window.scale_factor(), window.is_maximized());
        if let (true, Some(place)) = (maximized, &mut self.place) {
            place.maximized = true;
            return;
        }
        let size = window.inner_size().to_logical::<f64>(scale);
        if size.width < 1.0 || size.height < 1.0 {
            return;
        }
        let at = window.outer_position().ok();
        self.place = Some(Place {
            size: (size.width, size.height),
            maximized,
            at: at.map(|at| desktop_units(at.into(), scale)),
        });
    }
}

/// macOS counts the desktop in logical pixels, the others in physical ones.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn desktop_units((x, y): (f64, f64), scale: f64) -> (f64, f64) {
    if cfg!(target_os = "macos") {
        (x / scale, y / scale)
    } else {
        (x, y)
    }
}

/// Whether the user can take hold of the title bar of a window of this width at `at`, on one of
/// the monitors `(x, y, width, height)`.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn in_reach(at: (f64, f64), width: f64, monitors: &[(f64, f64, f64, f64)]) -> bool {
    const GRIP: f64 = 80.0;
    monitors.iter().any(|&(x, y, w, h)| {
        let seen = (at.0 + width).min(x + w) - at.0.max(x);
        // Windows puts the invisible border of a window outside of the monitor.
        seen >= GRIP.min(width) && at.1 >= y - 16.0 && at.1 <= y + h - GRIP
    })
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
impl<A: EayApp> EayWindowRunner<A> {
    /// `config` with the size that the main window had in the last run, if the user can choose it.
    pub(super) fn with_last_size(
        &self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        mut config: WindowConfig,
    ) -> WindowConfig {
        let place = self.kept.as_ref().and_then(|kept| kept.place);
        if let Some(place) = place.filter(|_| config.resizable) {
            let mut most = (f64::INFINITY, f64::INFINITY);
            let sizes = event_loop
                .available_monitors()
                .map(|m| m.size().to_logical::<f64>(m.scale_factor()));
            if let Some(largest) = sizes.max_by(|a, b| a.width.total_cmp(&b.width)) {
                most = (largest.width, largest.height);
            }
            let least = config.min_size.unwrap_or((1.0, 1.0));
            config.width = place.size.0.min(most.0).max(least.0);
            config.height = place.size.1.min(most.1).max(least.1);
        }
        config
    }

    /// Puts the new main window where it was in the last run. The app decides if
    /// [`EayApp::window`] sets a position, and the system if that place is gone.
    pub(super) fn put_back(
        &self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window: &winit::window::Window,
        config: &WindowConfig,
    ) {
        let Some(place) = self.kept.as_ref().and_then(|kept| kept.place) else {
            return;
        };
        if let (Some(at), None) = (place.at, config.position) {
            let monitors: Vec<_> = event_loop
                .available_monitors()
                .map(|monitor| {
                    let (scale, size) = (monitor.scale_factor(), monitor.size());
                    let (x, y) = desktop_units(monitor.position().into(), scale);
                    let (w, h) = desktop_units(size.into(), scale);
                    (x, y, w, h)
                })
                .collect();
            if in_reach(at, config.width, &monitors) {
                #[cfg(target_os = "macos")]
                window.set_outer_position(winit::dpi::LogicalPosition::new(at.0, at.1));
                #[cfg(not(target_os = "macos"))]
                window.set_outer_position(winit::dpi::PhysicalPosition::new(at.0, at.1));
            }
        }
        if place.maximized && config.resizable {
            window.set_maximized(true);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::element::NodeId;
    use crate::theme::EayTheme;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    struct App(EayTheme, String);

    impl EayApp for App {
        type Msg = ();
        fn theme(&self) -> &EayTheme {
            &self.0
        }
        fn save_state(&self) -> Option<String> {
            (!self.1.is_empty()).then(|| self.1.clone())
        }
        fn restore_state(&mut self, state: &str) {
            assert_ne!(state, "bad");
            self.1 = state.into();
        }
        fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
            crate::div().build(arena)
        }
    }

    fn app(state: &str) -> App {
        App(EayTheme::dark(), state.into())
    }

    #[test]
    fn a_saved_text_should_come_apart_again() {
        let place = Place {
            size: (800.0, 600.5),
            maximized: true,
            at: Some((-1200.0, 25.0)),
        };
        // The words of the app may look like ours.
        let text = save(&app("app\nwindow 1\n"), &UiArena::default(), Some(&place));
        assert_eq!(read(&text), (Some(place), "", Some("app\nwindow 1\n")));
        let text = save(&app(""), &UiArena::default(), None);
        assert_eq!(read(&text), (None, "", None));
        assert_eq!(read("eayui-state 1\napp\nx"), (None, "", Some("x")));
        for line in [
            "window",
            "window 0 5 false",
            "window NaN 5 false",
            "window 5 5 maybe",
        ] {
            assert_eq!(Place::parse(line), None, "{line}");
        }
        let no_position = Place::parse("window 5 6 false x y").expect("size");
        assert_eq!((no_position.size, no_position.at), ((5.0, 6.0), None));
    }

    #[test]
    fn many_runs_should_not_make_the_file_grow() {
        let place = Place::parse("window 5 6 false 7 8").expect("place");
        let mut arena = UiArena::default();
        arena.restore_lines("bool 1 true\ntext 2 draft\n");
        let first = save(&app("page"), &arena, Some(&place));
        let (place, lines, state) = read(&first);
        let mut arena = UiArena::default();
        arena.restore_lines(lines);
        assert_eq!(
            save(&app(state.expect("state")), &arena, place.as_ref()),
            first
        );
    }

    #[test]
    fn a_broken_file_should_never_stop_the_app() {
        let folder = std::env::temp_dir().join(format!("eayui-keep-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("temp folder");
        let file = folder.join("state");
        let start = |app: &mut App| Kept::from_store(app, Store::at(file.clone()));

        for broken in [
            &b""[..],
            b"\xff\xfe",
            b"eayui-state 2\napp\nnew",
            b"{\"json\": 1}",
        ] {
            std::fs::write(&file, broken).expect("write");
            let mut app = app("fresh");
            start(&mut app);
            assert_eq!(app.1, "fresh");
        }

        std::fs::write(&file, "eayui-state 1\nnonsense\nbool x\napp\ngood").expect("write");
        let mut good = app("");
        start(&mut good);
        assert_eq!(good.1, "good");
        start(&mut app(""));
        assert!(
            std::fs::read_to_string(&file)
                .expect("file")
                .ends_with("good"),
            "still there"
        );

        std::fs::write(&file, "eayui-state 1\napp\nbad").expect("write");
        assert!(catch_unwind(AssertUnwindSafe(|| start(&mut app("")))).is_err());
        let mut next = app("fresh");
        start(&mut next);
        assert_eq!(
            next.1, "fresh",
            "the start after a panic leaves the state out"
        );
        std::fs::remove_dir_all(folder).expect("clean up");
    }

    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    #[test]
    fn a_window_should_come_back_only_where_its_title_bar_can_be_reached() {
        let laptop = (0.0, 0.0, 1440.0, 900.0);
        let left = (-1920.0, 0.0, 1920.0, 1080.0);
        let at = |x, y, monitors: &[_]| in_reach((x, y), 800.0, monitors);
        assert!(at(100.0, 100.0, &[laptop]));
        assert!(at(-8.0, -8.0, &[laptop]), "the border on Windows");
        assert!(at(-1500.0, 40.0, &[laptop, left]));
        assert!(!at(-1500.0, 40.0, &[laptop]), "that monitor is gone");
        assert!(!at(1400.0, 100.0, &[laptop]), "only a sliver");
        assert!(!at(100.0, 890.0, &[laptop]) && !at(100.0, -300.0, &[laptop]));
        assert!(!at(0.0, 0.0, &[]));
    }
}
