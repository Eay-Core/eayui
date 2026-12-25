//! What an [`AppHandle`](super::AppHandle) reaches in a [`TestHarness`](super::TestHarness):
//! waiting messages and a clipboard in memory (#274).

use super::clipboard::{ClipboardContent, ClipboardError, ClipboardFormat, Reply};
use super::task::Latest;
use super::timer::{Alarm, Alarms};
use super::window_state::WindowKey;
use std::any::Any;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

type AnyMessage = Box<dyn Any + Send>;
pub(super) type Watcher = Box<dyn Fn() -> AnyMessage + Send>;

#[derive(Default)]
pub(super) struct TestHost {
    messages: Mutex<Vec<AnyMessage>>,
    /// The simulated clock, see [`UiArena::now`](crate::UiArena::now).
    now: Mutex<Duration>,
    alarms: Mutex<Alarms>,
    work: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    pub(super) latest: Latest,
    closing: Mutex<Vec<WindowKey>>,
    clipboard: Mutex<Option<ClipboardContent>>,
    watchers: Mutex<Vec<Watcher>>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

impl TestHost {
    pub(super) fn send(&self, message: AnyMessage) {
        lock(&self.messages).push(message);
    }

    /// Messages that were sent, or else the next one that is due.
    pub(super) fn take_messages(&self) -> Vec<AnyMessage> {
        let mut messages = std::mem::take(&mut *lock(&self.messages));
        if messages.is_empty() {
            messages.extend(lock(&self.alarms).pop_due(self.now()));
        }
        messages
    }

    pub(super) fn add_work(&self, work: Box<dyn FnOnce() + Send>) {
        lock(&self.work).push(work);
    }

    /// Does the background work that was asked for. Its messages are due at once.
    pub(super) fn run_work(&self) {
        let work = std::mem::take(&mut *lock(&self.work));
        work.into_iter().for_each(|work| work());
    }

    pub(super) fn now(&self) -> Duration {
        *lock(&self.now)
    }

    pub(super) fn set_now(&self, now: Duration) {
        *lock(&self.now) = now;
    }

    pub(super) fn add_alarm(&self, alarm: Alarm) {
        lock(&self.alarms).add(alarm);
    }

    pub(super) fn next_alarm(&self) -> Option<Duration> {
        lock(&self.alarms).next_at()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn close(&self, window: WindowKey) {
        lock(&self.closing).push(window);
    }

    /// Windows the app asked to close.
    pub(super) fn take_closing(&self) -> Vec<WindowKey> {
        std::mem::take(&mut lock(&self.closing))
    }

    pub(super) fn read(&self, formats: &[ClipboardFormat]) -> Reply<ClipboardContent> {
        self.content()
            .filter(|content| formats.contains(&content.data.format()))
            .ok_or(ClipboardError::Empty)
    }

    pub(super) fn content(&self) -> Option<ClipboardContent> {
        lock(&self.clipboard).clone()
    }

    /// Replaces the content and tells every watcher.
    pub(super) fn set(&self, content: Option<ClipboardContent>) {
        *lock(&self.clipboard) = content;
        let messages: Vec<_> = lock(&self.watchers).iter().map(|make| make()).collect();
        lock(&self.messages).extend(messages);
    }

    pub(super) fn watch(&self, watcher: Watcher) {
        lock(&self.watchers).push(watcher);
    }
}
