//! Turns wall-clock gaps between redraws into the time step animations advance by.

/// Longest gap still treated as one slow frame; anything longer is a pause.
const MAX_GAP: f32 = 0.12;
/// Largest step animations may take in a single frame.
const MAX_STEP: f32 = 0.05;
/// Step used when there is no usable measurement (60 Hz).
const NOMINAL: f32 = 1.0 / 60.0;
/// Gaps within this fraction of the running average count as timer jitter.
const JITTER: f32 = 0.2;

/// Frame time source for [`crate::UiArena::step_animations`].
///
/// Redraw timestamps wobble by a millisecond or two around the display's real
/// refresh interval. Fed straight into animations, that wobble shows up as
/// uneven motion, so steady frames use a running average instead. A frame that
/// follows an idle period takes one ordinary step rather than the whole gap,
/// which would make the first frame of a hover or scroll jump.
#[derive(Debug, Clone, Copy)]
pub(super) struct FramePacer {
    avg: f32,
    idle: bool,
}

impl FramePacer {
    pub(super) const fn new() -> Self {
        Self {
            avg: NOMINAL,
            idle: true,
        }
    }

    /// Records whether the frame just drawn asked for another one. If it did
    /// not, the gap before the next redraw is a pause, not a frame time.
    pub(super) fn set_idle(&mut self, idle: bool) {
        self.idle = idle;
    }

    /// Animation step for a redraw that comes `elapsed` seconds after the last one.
    pub(super) fn step(&mut self, elapsed: f32) -> f32 {
        let resumed = std::mem::replace(&mut self.idle, false);
        if resumed || !elapsed.is_finite() || elapsed <= 0.0 || elapsed > MAX_GAP {
            return self.avg.clamp(1.0 / 240.0, NOMINAL);
        }
        let raw = elapsed.clamp(0.001, MAX_STEP);
        if (raw - self.avg).abs() <= self.avg * JITTER {
            self.avg += (raw - self.avg) * 0.2;
            self.avg
        } else {
            // A dropped frame or a new refresh rate: follow it at once.
            self.avg = raw;
            raw
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pacer that has already drawn one frame, so it is not resuming from idle.
    fn running() -> FramePacer {
        let mut pacer = FramePacer::new();
        pacer.step(NOMINAL);
        pacer
    }

    #[test]
    fn jittery_frames_should_step_evenly() {
        let mut pacer = running();
        let steps: Vec<f32> = [0.0150, 0.0185, 0.0160, 0.0175, 0.0155, 0.0180]
            .into_iter()
            .map(|gap| pacer.step(gap))
            .collect();
        let (min, max) = steps
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), s| (lo.min(*s), hi.max(*s)));
        assert!(max - min < 0.0008, "steps spread {min}..{max}");
    }

    #[test]
    fn dropped_frame_should_advance_by_the_real_gap() {
        let mut pacer = running();
        assert!((pacer.step(0.0334) - 0.0334).abs() < 1e-6);
        // Very slow frames are capped so animations slow down instead of teleporting.
        assert!((pacer.step(0.09) - MAX_STEP).abs() < 1e-6);
    }

    #[test]
    fn frame_after_idle_should_take_one_ordinary_step() {
        let mut pacer = running();
        pacer.set_idle(true);
        assert!(pacer.step(0.08) <= NOMINAL + 1e-6);
        // Only the first frame after the pause is treated that way.
        assert!((pacer.step(0.0334) - 0.0334).abs() < 1e-6);
        assert!(pacer.step(f32::NAN) <= NOMINAL + 1e-6);
        assert!(pacer.step(3.0) <= NOMINAL + 1e-6);
    }
}
