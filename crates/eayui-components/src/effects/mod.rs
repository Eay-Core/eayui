//! Visual effect & showcase components: [`BentoGrid`], [`GlowCard`],
//! [`BorderBeam`], [`Countdown`], [`IconDock`], [`OrbitingCircles`],
//! [`PulseRings`], [`WordRotate`], [`AnimatedIcon`], [`GlassPanel`],
//! [`PatternBackground`], and the motion-first widgets [`TextReveal`],
//! [`RollingNumber`], [`LoadingDots`], [`Swap`], [`Magnetic`] and [`Confetti`].

mod ambient;
mod animated_icon;
mod bento;
mod confetti;
mod countdown;
mod glass_panel;
mod glow;
mod icon_dock;
mod loading_dots;
mod magnetic;
mod pattern;
mod rolling_number;
mod swap;
mod text_reveal;

#[cfg(test)]
mod layout_tests;

pub use ambient::{OrbitingCircles, PulseRings, WordRotate, orbit_position};
pub use animated_icon::{AnimatedIcon, IconMotion, IconTrigger, icon_motion_at};
pub use bento::{BentoGrid, BentoItem};
pub use confetti::{Confetti, ConfettiParticle, confetti_particle};
pub use countdown::{Countdown, split_duration};
pub use glass_panel::GlassPanel;
pub use glow::{BorderBeam, GlowCard};
pub use icon_dock::{DockItem, IconDock, dock_magnification};
pub use loading_dots::{DotsMotion, LoadingDots, dot_level};
pub use magnetic::{Magnetic, magnetic_offset};
pub use pattern::{PatternBackground, PatternKind, pattern_lens, pattern_mask};
pub use rolling_number::{RollingNumber, digit_slot_ratio, rolling_digit, rolling_step};
pub use swap::{Swap, SwapMotion, swap_pose};
pub use text_reveal::{RevealUnit, TextReveal, reveal_units};
