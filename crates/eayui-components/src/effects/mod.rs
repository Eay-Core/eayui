//! Visual effect & showcase components: [`BentoGrid`], [`GlowCard`],
//! [`BorderBeam`], [`Countdown`], [`IconDock`], [`OrbitingCircles`],
//! [`PulseRings`], [`WordRotate`], [`AnimatedIcon`], [`GlassPanel`] and
//! [`PatternBackground`].

mod ambient;
mod animated_icon;
mod bento;
mod countdown;
mod glass_panel;
mod glow;
mod icon_dock;
mod pattern;

pub use ambient::{OrbitingCircles, PulseRings, WordRotate, orbit_position};
pub use animated_icon::{AnimatedIcon, IconMotion, IconTrigger, icon_motion_at};
pub use bento::{BentoGrid, BentoItem};
pub use countdown::{Countdown, split_duration};
pub use glass_panel::GlassPanel;
pub use glow::{BorderBeam, GlowCard};
pub use icon_dock::{DockItem, IconDock, dock_magnification};
pub use pattern::{PatternBackground, PatternKind, pattern_lens, pattern_mask};
