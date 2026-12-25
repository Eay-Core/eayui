//! Sleeping until a frame or a message is due (#309).

use super::EayApp;
use super::runner::EayWindowRunner;
use super::task::Task;
use std::any::Any;
use std::time::Duration;
use winit::event_loop::{ActiveEventLoop, ControlFlow};

/// Shortest time between two frames or messages that a timer asks for.
pub(crate) const MIN_WAIT: Duration = Duration::from_millis(1);

/// Real time since the first call, on a clock that never goes back.
pub(crate) fn now() -> Duration {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed()
    }
    #[cfg(target_arch = "wasm32")]
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(Duration::ZERO, |clock| {
            Duration::from_secs_f64(clock.now().max(0.0) / 1000.0)
        })
}

/// A message and when it is due.
pub(super) struct Alarm {
    pub(super) at: Duration,
    pub(super) every: Option<Duration>,
    pub(super) message: Box<dyn Fn() -> Box<dyn Any + Send> + Send>,
    pub(super) task: Task,
}

/// The messages that wait for their time.
#[derive(Default)]
pub(super) struct Alarms(Vec<Alarm>);

impl Alarms {
    pub(super) fn add(&mut self, alarm: Alarm) {
        self.0.push(alarm);
    }

    /// When the next message is due.
    pub(super) fn next_at(&self) -> Option<Duration> {
        let waiting = self.0.iter().filter(|alarm| !alarm.task.is_cancelled());
        waiting.map(|alarm| alarm.at).min()
    }

    /// Takes the message that has been due the longest. One at a time, because it may cancel the
    /// next one.
    pub(super) fn pop_due(&mut self, now: Duration) -> Option<Box<dyn Any + Send>> {
        self.0.retain(|alarm| !alarm.task.is_cancelled());
        let due = self.0.iter().enumerate().filter(|(_, a)| a.at <= now);
        let (i, _) = due.min_by_key(|(_, alarm)| alarm.at)?;
        let alarm = &mut self.0[i];
        let message = (alarm.message)();
        if let Some(every) = alarm.every {
            // Keeps the beat, but does not make up for beats missed while the app slept.
            alarm.at += every;
            if alarm.at <= now {
                alarm.at = now + every;
            }
        } else {
            self.0.remove(i);
        }
        Some(message)
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Draws the windows and delivers the messages that are due.
    pub(super) fn fire_due(&mut self) {
        let now = now();
        for win in self.windows.values_mut() {
            if win.arena.redraw_at.is_some_and(|at| at <= now) {
                win.arena.redraw_at = None;
                win.request_redraw();
            }
        }
        while let Some(message) = self.alarms.pop_due(now) {
            if self.deliver_dispatched_message(message) {
                self.request_redraw_other_windows();
            }
        }
    }

    /// Lets the loop sleep until something is due, or for `at_most`.
    pub(super) fn sleep(&self, event_loop: &ActiveEventLoop, at_most: Option<Duration>) {
        let frames = self.windows.values().filter_map(|win| win.arena.redraw_at);
        let due = frames.chain(self.alarms.next_at()).min();
        let wait = due.map(|at| at.saturating_sub(now()));
        event_loop.set_control_flow(
            wait.into_iter()
                .chain(at_most)
                .min()
                .map_or(ControlFlow::Wait, ControlFlow::wait_duration),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEC: Duration = Duration::from_secs(1);

    fn alarm(at: Duration, every: Option<Duration>, id: u8) -> Alarm {
        Alarm {
            at,
            every,
            message: Box::new(move || Box::new(id)),
            task: Task::default(),
        }
    }

    fn due(alarms: &mut Alarms, now: Duration) -> Vec<u8> {
        std::iter::from_fn(|| alarms.pop_due(now))
            .map(|id| *id.downcast().unwrap())
            .collect()
    }

    #[test]
    fn messages_should_come_in_the_order_they_are_due() {
        let mut alarms = Alarms::default();
        alarms.add(alarm(SEC * 2, None, 2));
        alarms.add(alarm(SEC, None, 1));
        assert_eq!(alarms.next_at(), Some(SEC));
        assert!(due(&mut alarms, SEC / 2).is_empty());
        assert_eq!(due(&mut alarms, SEC * 3), [1, 2]);
        assert_eq!(alarms.next_at(), None);
    }

    #[test]
    fn an_interval_should_keep_its_beat_and_skip_what_it_missed() {
        let mut alarms = Alarms::default();
        alarms.add(alarm(SEC, Some(SEC), 1));
        assert_eq!(due(&mut alarms, SEC + SEC / 4), [1]);
        assert_eq!(alarms.next_at(), Some(SEC * 2), "a late wake moves nothing");
        assert_eq!(due(&mut alarms, SEC * 60), [1], "once after a long sleep");
        assert_eq!(alarms.next_at(), Some(SEC * 61));
    }

    #[test]
    fn a_cancelled_message_should_not_wake_the_app() {
        let mut alarms = Alarms::default();
        let one = alarm(SEC, Some(SEC), 1);
        let task = one.task.clone();
        alarms.add(one);
        task.cancel();
        assert_eq!(alarms.next_at(), None);
        assert!(due(&mut alarms, SEC).is_empty());
    }
}
