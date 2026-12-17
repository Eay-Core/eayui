//! Viewport breakpoints and per-breakpoint values for responsive layouts.

use super::UiArena;

/// Viewport width class, matching the common Tailwind scale (logical px).
///
/// | Variant | Min width |
/// |---------|-----------|
/// | `Xs`    | 0         |
/// | `Sm`    | 640       |
/// | `Md`    | 768       |
/// | `Lg`    | 1024      |
/// | `Xl`    | 1280      |
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Breakpoint {
    /// Phones (< 640px).
    #[default]
    Xs,
    /// Large phones / small tablets (>= 640px).
    Sm,
    /// Tablets (>= 768px).
    Md,
    /// Laptops (>= 1024px).
    Lg,
    /// Desktops (>= 1280px).
    Xl,
}

impl Breakpoint {
    /// All breakpoints, smallest first.
    pub const ALL: [Self; 5] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];

    /// Smallest logical width (px) at which this breakpoint applies.
    #[must_use]
    pub const fn min_width(self) -> f32 {
        match self {
            Self::Xs => 0.0,
            Self::Sm => 640.0,
            Self::Md => 768.0,
            Self::Lg => 1024.0,
            Self::Xl => 1280.0,
        }
    }

    /// Classifies a logical viewport width.
    #[must_use]
    pub fn from_width(width: f32) -> Self {
        Self::ALL
            .into_iter()
            .rev()
            .find(|bp| width >= bp.min_width())
            .unwrap_or(Self::Xs)
    }

    /// `true` below `Md` — the usual "mobile layout" switch.
    #[must_use]
    pub fn is_compact(self) -> bool {
        self < Self::Md
    }
}

/// A value that can change per [`Breakpoint`], mobile-first: each override
/// applies from its breakpoint upward until a larger override replaces it.
///
/// ```
/// use eayui_core::{Breakpoint, Responsive};
/// let cols = Responsive::new(1).md(2).xl(4);
/// assert_eq!(cols.resolve(Breakpoint::Sm), 1);
/// assert_eq!(cols.resolve(Breakpoint::Lg), 2);
/// assert_eq!(cols.resolve(Breakpoint::Xl), 4);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Responsive<T> {
    values: [Option<T>; 5],
}

impl<T: Copy> Responsive<T> {
    /// Value used from `Xs` upward.
    #[must_use]
    pub fn new(base: T) -> Self {
        Self {
            values: [Some(base), None, None, None, None],
        }
    }

    /// Overrides the value from `bp` upward.
    #[must_use]
    pub fn at(mut self, bp: Breakpoint, value: T) -> Self {
        self.values[bp as usize] = Some(value);
        self
    }

    /// Overrides from `Sm` upward.
    #[must_use]
    pub fn sm(self, value: T) -> Self {
        self.at(Breakpoint::Sm, value)
    }

    /// Overrides from `Md` upward.
    #[must_use]
    pub fn md(self, value: T) -> Self {
        self.at(Breakpoint::Md, value)
    }

    /// Overrides from `Lg` upward.
    #[must_use]
    pub fn lg(self, value: T) -> Self {
        self.at(Breakpoint::Lg, value)
    }

    /// Overrides from `Xl` upward.
    #[must_use]
    pub fn xl(self, value: T) -> Self {
        self.at(Breakpoint::Xl, value)
    }

    /// Value for `bp` (nearest override at or below it).
    #[must_use]
    pub fn resolve(&self, bp: Breakpoint) -> T {
        self.values[..=bp as usize]
            .iter()
            .rev()
            .find_map(|v| *v)
            .unwrap_or_else(|| self.values[0].expect("base value is always set"))
    }

    /// Value for the arena's current viewport.
    #[must_use]
    pub fn get(&self, arena: &UiArena) -> T {
        self.resolve(arena.breakpoint())
    }
}

impl<T: Copy> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl UiArena {
    /// Current [`Breakpoint`] derived from `viewport_width`.
    #[must_use]
    pub fn breakpoint(&self) -> Breakpoint {
        Breakpoint::from_width(self.viewport_width)
    }

    /// `true` when the viewport is narrower than `Md` (768px).
    #[must_use]
    pub fn is_compact(&self) -> bool {
        self.breakpoint().is_compact()
    }

    /// `true` when the viewport is at least `bp` wide.
    #[must_use]
    pub fn at_least(&self, bp: Breakpoint) -> bool {
        self.breakpoint() >= bp
    }

    /// Builds `f` as if the viewport were `width` wide, then restores it, so
    /// breakpoint-aware components inside a device preview (tablet/phone
    /// frame) lay out for that frame instead of the real window.
    pub fn with_viewport_width<R>(&mut self, width: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.viewport_width;
        self.viewport_width = width;
        let out = f(self);
        self.viewport_width = saved;
        out
    }

    /// Clamps a panel width so it keeps `gutter` px free on each side of the
    /// viewport (dialogs, sheets and popovers on phones).
    #[must_use]
    pub fn fit_width(&self, desired: f32, gutter: f32) -> f32 {
        desired.min(self.viewport_width - gutter * 2.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_width_should_pick_largest_matching_breakpoint() {
        assert_eq!(Breakpoint::from_width(0.0), Breakpoint::Xs);
        assert_eq!(Breakpoint::from_width(639.9), Breakpoint::Xs);
        assert_eq!(Breakpoint::from_width(640.0), Breakpoint::Sm);
        assert_eq!(Breakpoint::from_width(1023.0), Breakpoint::Md);
        assert_eq!(Breakpoint::from_width(4000.0), Breakpoint::Xl);
    }

    #[test]
    fn responsive_should_inherit_from_nearest_smaller_override() {
        let r = Responsive::new(10).lg(30);
        assert_eq!(r.resolve(Breakpoint::Md), 10);
        assert_eq!(r.resolve(Breakpoint::Lg), 30);
        assert_eq!(r.resolve(Breakpoint::Xl), 30);
    }

    #[test]
    fn arena_breakpoint_should_follow_viewport_width() {
        let mut arena = UiArena {
            viewport_width: 700.0,
            ..UiArena::default()
        };
        assert_eq!(arena.breakpoint(), Breakpoint::Sm);
        assert!(arena.is_compact());
        assert!(!arena.at_least(Breakpoint::Md));
        assert_eq!(arena.fit_width(500.0, 16.0), 500.0);
        arena.viewport_width = 360.0;
        assert_eq!(arena.fit_width(500.0, 16.0), 328.0);
        let inner = arena.with_viewport_width(1400.0, |a| a.breakpoint());
        assert_eq!(inner, Breakpoint::Xl);
        assert_eq!(arena.viewport_width, 360.0);
    }
}
