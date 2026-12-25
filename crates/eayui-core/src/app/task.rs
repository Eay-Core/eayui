//! Background work that can be cancelled and tells how it ended (#310).

use super::{AppHandle, spawn};
#[cfg(doc)]
use super::{EayApp, TestHarness};
use crate::element::Message;
use std::collections::HashMap;
use std::future::{Future, poll_fn};
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Poll, Waker};
use std::time::Duration;

/// Background work from [`AppHandle::run`] or [`AppHandle::run_async`], or a message on its way
/// from [`AppHandle::dispatch_after`] or [`AppHandle::dispatch_every`].
///
/// Dropping it changes nothing: the work goes on and the message still comes. Keep it only to
/// [`cancel`](Self::cancel).
#[derive(Debug, Clone, Default)]
pub struct Task(Arc<State>);

#[derive(Debug, Default)]
struct State {
    cancelled: AtomicBool,
    /// Wakes a waiting future, so that it is dropped at once.
    waker: Mutex<Option<Waker>>,
}

impl Task {
    /// Sends no more messages. When called on the UI thread, for example in [`EayApp::update`],
    /// none arrives after this.
    ///
    /// A future is dropped where it waits. A closure that already runs goes on, unless it looks at
    /// [`Self::is_cancelled`].
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
        if let Some(waker) = self.waker().take() {
            waker.wake();
        }
    }

    /// Whether [`Self::cancel`] was called. Long work should look now and then, and stop.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::Relaxed)
    }

    fn waker(&self) -> std::sync::MutexGuard<'_, Option<Waker>> {
        self.0.waker.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `future` to its end, or returns `None` and drops it when this is cancelled.
    async fn follow<F: Future>(self, future: F) -> Option<F::Output> {
        let mut future = std::pin::pin!(future);
        poll_fn(|cx| {
            // In this order, `cancel` either finds the waker or is seen here.
            *self.waker() = Some(cx.waker().clone());
            if self.is_cancelled() {
                return Poll::Ready(None);
            }
            future.as_mut().poll(cx).map(Some)
        })
        .await
    }
}

/// Background work panicked.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Panicked {
    /// What the panic said.
    pub message: String,
}

impl std::fmt::Display for Panicked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "background work panicked: {}", self.message)
    }
}

impl std::error::Error for Panicked {}

/// The newest task of each key, see [`AppHandle::replace`].
pub(super) type Latest = Arc<Mutex<HashMap<u64, Task>>>;

impl AppHandle {
    /// Runs `work` in the background and sends what `done` makes of its result to
    /// [`EayApp::update`]. If `work` panics, `done` gets [`Panicked`], so a loading state can end.
    ///
    /// ```no_run
    /// # use eayui_core::{AppHandle, Message, Task};
    /// # #[derive(Clone, PartialEq, Eq, Hash)]
    /// # enum Msg { Loaded(String), Failed(String) }
    /// # impl Message for Msg {}
    /// fn load(handle: &AppHandle) -> Task {
    ///     handle.run(
    ///         |_| std::fs::read_to_string("notes.txt"),
    ///         |result| match result {
    ///             Ok(Ok(text)) => Msg::Loaded(text),
    ///             Ok(Err(err)) => Msg::Failed(err.to_string()),
    ///             Err(panicked) => Msg::Failed(panicked.to_string()),
    ///         },
    ///     )
    /// }
    /// ```
    ///
    /// Each call starts a thread. **On the web there is none:** `work` runs on the UI thread and
    /// the page stands still until it returns, and a panic there ends the app. Split long work, or
    /// use a web worker.
    ///
    /// In a [`TestHarness`] it runs with [`TestHarness::deliver_messages`] or
    /// [`TestHarness::advance`], on the thread of the test.
    pub fn run<T, M: Message + Send>(
        &self,
        work: impl FnOnce(&Task) -> T + Send + 'static,
        done: impl FnOnce(Result<T, Panicked>) -> M + Send + 'static,
    ) -> Task {
        let task = Task::default();
        let (handle, running) = (self.clone(), task.clone());
        self.start(move || {
            if !running.is_cancelled() {
                let result = catch(|| work(&running));
                handle.finish(running, result, done);
            }
        });
        task
    }

    /// [`Self::run`] for a future, on native and on the web.
    ///
    /// `work` makes the future where it runs, so the future need not be `Send`. On the web that is
    /// the event loop of the browser: the page goes on while the future waits.
    ///
    /// On native the future has a thread of its own and needs no runtime. A future that belongs to
    /// one, such as Tokio, has to run there: give it to that runtime and wait for it here, with
    /// `handle.run_async(move || tokio_handle.spawn(fetch()), done)`. Cancelling then drops only
    /// the join handle, so abort the Tokio task as well if it must stop.
    pub fn run_async<F: Future + 'static, M: Message + Send>(
        &self,
        work: impl FnOnce() -> F + Send + 'static,
        done: impl FnOnce(Result<F::Output, Panicked>) -> M + Send + 'static,
    ) -> Task {
        let task = Task::default();
        let (handle, running) = (self.clone(), task.clone());
        self.start(move || {
            if running.is_cancelled() {
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(result) = catch(|| block_on(running.clone().follow(work()))).transpose() {
                handle.finish(running, result, done);
            }
            #[cfg(target_arch = "wasm32")]
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(value) = running.clone().follow(work()).await {
                    handle.finish(running, Ok(value), done);
                }
            });
        });
        task
    }

    /// Cancels the task last given for `key`, and remembers `newer` for it. This way an old answer
    /// never arrives after a new one, for example in a search that starts with every letter:
    ///
    /// ```no_run
    /// # use eayui_core::{AppHandle, Message};
    /// # #[derive(Clone, PartialEq, Eq, Hash)]
    /// # enum Msg { Search, Found(Option<Vec<String>>) }
    /// # impl Message for Msg {}
    /// # fn search(_: &str) -> Vec<String> { Vec::new() }
    /// # fn typed(handle: &AppHandle, words: String) {
    /// handle.replace("search", handle.run(move |_| search(&words), |found| Msg::Found(found.ok())));
    /// // Or wait until the user pauses:
    /// handle.replace("search", handle.dispatch_after(std::time::Duration::from_millis(250), Msg::Search));
    /// # }
    /// ```
    pub fn replace(&self, key: impl Hash, newer: Task) {
        let key = key_id(key);
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        // Nobody else knows a task that is over.
        latest.retain(|&of, task| of == key || Arc::strong_count(&task.0) > 1);
        if let Some(older) = latest.insert(key, newer) {
            older.cancel();
        }
    }

    /// Cancels the task last given to [`Self::replace`] for `key`, for example when the page that
    /// needed it is gone, see [`crate::UiArena::on_appear`].
    pub fn cancel(&self, key: impl Hash) {
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(task) = latest.remove(&key_id(key)) {
            task.cancel();
        }
    }

    /// Sends the message of finished work. It waits where timed messages do, so that cancelling
    /// still holds it back.
    fn finish<T, M: Message + Send>(
        &self,
        task: Task,
        result: Result<T, Panicked>,
        done: impl FnOnce(Result<T, Panicked>) -> M,
    ) {
        if !task.is_cancelled() {
            self.set_alarm(Duration::ZERO, None, done(result), task);
        }
    }

    // shortcut: one thread for each piece of work, add a pool when apps start hundreds at once.
    fn start(&self, work: impl FnOnce() + Send + 'static) {
        match self.test_host() {
            Some(host) => host.add_work(Box::new(work)),
            None => spawn(work),
        }
    }
}

fn key_id(key: impl Hash) -> u64 {
    BuildHasherDefault::<DefaultHasher>::default().hash_one(key)
}

fn catch<T>(work: impl FnOnce() -> T) -> Result<T, Panicked> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|panic| {
        let text = panic.downcast_ref::<&str>().map(ToString::to_string);
        let message = text.or_else(|| panic.downcast_ref::<String>().cloned());
        Panicked {
            message: message.unwrap_or_default(),
        }
    })
}

/// Runs `future` on this thread, which sleeps while the future waits.
#[cfg(not(target_arch = "wasm32"))]
fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(std::thread::Thread);
    impl std::task::Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Arc::new(Unpark(std::thread::current())).into();
    let mut cx = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
        std::thread::park();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_future_should_wait_without_a_runtime_and_be_dropped_when_cancelled() {
        // Ready on the second look, after a wake from another thread.
        let mut looks = 0;
        let later = poll_fn(move |cx| {
            looks += 1;
            if looks == 2 {
                return Poll::Ready(7);
            }
            let waker = cx.waker().clone();
            std::thread::spawn(move || waker.wake());
            Poll::Pending
        });
        assert_eq!(block_on(Task::default().follow(later)), Some(7));

        let task = Task::default();
        let canceller = task.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            canceller.cancel();
        });
        assert_eq!(block_on(task.follow(std::future::pending::<u8>())), None);
    }
}
