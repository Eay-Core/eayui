use super::UserEvent;
use super::task::{Latest, Task};
use super::test_host::TestHost;
use super::timer::Alarm;
use super::window_config::WindowConfig;
use super::window_state::WindowKey;
use crate::element::Message;
use crate::error::{EayError, Result};
use std::sync::Arc;
use std::time::Duration;
use winit::event_loop::EventLoopProxy;

/// Cloneable, thread-safe handle to the running `eayui` event loop.
///
/// Delivered once to [`super::EayApp::on_start`] when the app starts. Clone and
/// move it into background work to wake the UI thread with [`Self::request_redraw`]
/// or deliver a typed message with [`Self::dispatch`].
#[derive(Clone)]
pub struct AppHandle {
    target: Target,
    pub(super) latest: Latest,
}

#[derive(Clone)]
enum Target {
    EventLoop(EventLoopProxy<UserEvent>),
    Test(Arc<TestHost>),
}

impl std::fmt::Debug for AppHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppHandle").finish_non_exhaustive()
    }
}

impl AppHandle {
    pub(super) fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self {
            target: Target::EventLoop(proxy),
            latest: Latest::default(),
        }
    }

    pub(super) fn for_test(host: Arc<TestHost>) -> Self {
        Self {
            latest: host.latest.clone(),
            target: Target::Test(host),
        }
    }

    /// The harness behind this handle, if this is a test.
    pub(super) fn test_host(&self) -> Option<&TestHost> {
        match &self.target {
            Target::EventLoop(_) => None,
            Target::Test(host) => Some(host),
        }
    }

    /// Queues `event` for the UI thread. Returns `false` if the event loop has already exited.
    /// A test has no event loop and takes only messages, timers and windows to close.
    pub(super) fn send(&self, event: UserEvent) -> bool {
        match (&self.target, event) {
            (Target::EventLoop(proxy), event) => proxy.send_event(event).is_ok(),
            (Target::Test(host), UserEvent::Message(message)) => {
                host.send(message);
                true
            }
            (Target::Test(host), UserEvent::Timer(alarm)) => {
                host.add_alarm(alarm);
                true
            }
            #[cfg(not(target_arch = "wasm32"))]
            (Target::Test(host), UserEvent::CloseWindow(key)) => {
                host.close(key);
                true
            }
            (Target::Test(_), _) => true,
        }
    }

    /// [`Self::dispatch`] that tells whether the app still runs.
    pub(super) fn send_message<M: Message + Send>(&self, msg: M) -> bool {
        self.send(UserEvent::Message(Box::new(msg)))
    }

    /// Wakes the event loop and requests a redraw of the active window.
    ///
    /// Safe to call from any thread. Silently ignored if the event loop has
    /// already exited.
    pub fn request_redraw(&self) {
        self.send(UserEvent::Redraw);
    }

    /// Sends a typed message to [`super::EayApp::update`] on the UI thread and
    /// wakes the event loop for a redraw.
    ///
    /// `M` must match the running app's `EayApp::Msg` type; a mismatch triggers
    /// a `debug_assert!` in debug builds and is ignored in release builds.
    pub fn dispatch<M: Message + Send>(&self, msg: M) {
        self.send_message(msg);
    }

    /// [`Self::dispatch`] once, `delay` from now. The app sleeps until then if nothing else
    /// happens.
    ///
    /// iOS and Android stop an app in the background, and browsers slow down hidden tabs, so the
    /// message can come late, but never early.
    pub fn dispatch_after<M: Message + Send>(&self, delay: Duration, msg: M) -> Task {
        self.set_alarm(delay, None, msg, Task::default())
    }

    /// [`Self::dispatch`] every `interval`, first after one interval, until the [`Task`] is
    /// cancelled. Late as [`Self::dispatch_after`]; what was missed meanwhile comes only once.
    pub fn dispatch_every<M: Message + Send>(&self, interval: Duration, msg: M) -> Task {
        let interval = interval.max(super::timer::MIN_WAIT);
        self.set_alarm(interval, Some(interval), msg, Task::default())
    }

    pub(super) fn set_alarm<M: Message + Send>(
        &self,
        delay: Duration,
        every: Option<Duration>,
        msg: M,
        task: Task,
    ) -> Task {
        let now = self
            .test_host()
            .map_or_else(super::timer::now, TestHost::now);
        self.send(UserEvent::Timer(Alarm {
            at: now.saturating_add(delay),
            every,
            message: Box::new(move || Box::new(msg.clone())),
            task: task.clone(),
        }));
        task
    }

    /// Opens a native or browser file dialog without blocking the window and
    /// delivers the [`super::FileDialogResult`] back to `EayApp::update` via `map`.
    ///
    /// | | Windows, macOS | Linux | Web |
    /// |---|---|---|---|
    /// | Open files, save | yes | yes | yes |
    /// | Pick a folder | yes | yes | error |
    /// | `title`, `directory` | yes | yes (`zenity`: no `title`) | ignored |
    /// | `filter` | yes; macOS shows no names when opening | yes | extensions only |
    /// | Belongs to the focused window | yes | yes (`zenity`: no) | - |
    ///
    /// Linux uses the desktop portal, or `zenity` when there is no portal. With neither, the
    /// result is `Cancelled`. iOS and Android have no file dialogs yet and give an `Error`.
    pub fn open_file_dialog<M: Message + Send>(
        &self,
        req: super::FileDialogRequest,
        map: impl FnOnce(super::FileDialogResult) -> M + Send + 'static,
    ) {
        let handle = self.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let done = Box::new(move |result| handle.dispatch(map(result)));
            self.send(UserEvent::OpenFileDialog { req, done });
        }
        #[cfg(target_arch = "wasm32")]
        {
            super::file_dialog::run_web_dialog(req, move |result| {
                handle.dispatch(map(result));
            });
        }
    }

    /// Requests a new native OS window with `config` and returns its [`WindowKey`].
    ///
    /// The window is created on the UI thread on the next event-loop turn, and
    /// [`super::EayApp::view_for_window`] will be called with the returned key.
    ///
    /// # Errors
    /// Returns [`EayError::Unsupported`] on WebAssembly (browser builds remain
    /// single-canvas) or [`EayError::EventLoopClosed`] if the event loop has exited.
    pub fn open_window(&self, config: WindowConfig) -> Result<WindowKey> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let key = WindowKey::next();
            if self.send(UserEvent::OpenWindow { key, config }) {
                Ok(key)
            } else {
                Err(EayError::EventLoopClosed)
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = config;
            Err(EayError::Unsupported(
                "additional windows are not supported on web",
            ))
        }
    }

    /// Changes which clicks go through `window` to the one behind it. Unknown keys are ignored.
    /// No-op on WebAssembly.
    pub fn set_click_through(&self, window: WindowKey, mode: super::ClickThrough) {
        #[cfg(not(target_arch = "wasm32"))]
        self.send(UserEvent::SetClickThrough(window, mode));
        #[cfg(target_arch = "wasm32")]
        let _ = (window, mode);
    }

    /// Calls [`super::EayApp::on_monitors`] again with the monitors connected now, for example
    /// before opening a window. No-op on WebAssembly.
    pub fn refresh_monitors(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.send(UserEvent::RefreshMonitors);
    }

    /// Closes the window identified by `key`, without asking
    /// [`super::EayApp::on_close_requested`].
    ///
    /// Closing [`WindowKey::MAIN`] exits the application, after [`super::EayApp::on_exit`];
    /// closing a secondary window drops its GPU resources and invokes
    /// [`super::EayApp::on_window_closed`].
    /// Unknown keys are ignored. No-op on WebAssembly.
    pub fn close_window(&self, key: WindowKey) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.send(UserEvent::CloseWindow(key));
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = key;
        }
    }
}

/// Runs `work` on a new thread, or on the web later on the UI thread: the page stands still
/// until it returns.
///
/// Pair with [`AppHandle::dispatch`] or [`AppHandle::request_redraw`] to report
/// completion back to the UI thread. [`AppHandle::run`] does that itself, can be cancelled and
/// tells about a panic, which is lost here.
pub fn spawn(work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::thread::spawn(work);
    }
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bindgen_futures::spawn_local(async move {
            work();
        });
    }
}

/// Runs a `!Send` async future on the browser's microtask queue (WASM only).
#[cfg(target_arch = "wasm32")]
pub fn spawn_local<F: std::future::Future<Output = ()> + 'static>(fut: F) {
    wasm_bindgen_futures::spawn_local(fut);
}

/// Checked on every target: the web has its own events.
const _: () = {
    const fn moves_to_other_threads<T: Send + Sync>() {}
    moves_to_other_threads::<AppHandle>();
};

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn spawn_runs_work_on_background_thread() {
        let caller = std::thread::current().id();
        let (tx, rx) = mpsc::channel();
        spawn(move || {
            let _ = tx.send(std::thread::current().id());
        });
        let worker = rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .expect("spawned work should finish");
        assert_ne!(caller, worker);
    }
}
