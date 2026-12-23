//! What an [`AppHandle`](super::AppHandle) reaches in a [`TestHarness`](super::TestHarness):
//! waiting messages and a clipboard in memory (#274).

use super::clipboard::{ClipboardContent, ClipboardError, ClipboardFormat, Reply};
use std::any::Any;
use std::sync::{Mutex, MutexGuard, PoisonError};

type AnyMessage = Box<dyn Any + Send>;
pub(super) type Watcher = Box<dyn Fn() -> AnyMessage + Send>;

#[derive(Default)]
pub(super) struct TestHost {
    messages: Mutex<Vec<AnyMessage>>,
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

    pub(super) fn take_messages(&self) -> Vec<AnyMessage> {
        std::mem::take(&mut lock(&self.messages))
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
