use eayui_core::{Action, ActionId, EayTheme, NodeId, UiArena, div};

#[cfg(doc)]
use super::Carousel;
use crate::{BORDER_W, Icon, IconKind};

/// Wraps a slide index delta (`-1` or `+1`) cleanly within `0..count`.
#[must_use]
pub fn wrap_slide_index(current: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let c = count as isize;
    ((current as isize + delta).rem_euclid(c)) as usize
}

/// Clamps or wraps a slide index delta according to `loop_slides`.
#[must_use]
pub fn step_slide_index(current: usize, delta: isize, count: usize, loop_slides: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if loop_slides {
        wrap_slide_index(current, delta, count)
    } else {
        let max_idx = (count - 1) as isize;
        (current as isize + delta).clamp(0, max_idx) as usize
    }
}

/// Scroll axis orientation for [`Carousel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarouselOrientation {
    /// Slides flow horizontally along the X axis.
    #[default]
    Horizontal,
    /// Slides flow vertically along the Y axis.
    Vertical,
}

/// Reading/scrolling direction for horizontal [`Carousel`] instances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarouselDirection {
    /// Left-to-right slide progression (`dir="ltr"`).
    #[default]
    Ltr,
    /// Right-to-left slide progression (`dir="rtl"`) with mirrored navigation buttons.
    Rtl,
}

/// Snap alignment strategy inside the carousel viewport (`opts.align`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CarouselAlign {
    /// Align active slide with the leading edge of the viewport.
    #[default]
    Start,
    /// Center active slide inside the viewport.
    Center,
    /// Align active slide with the trailing edge of the viewport.
    End,
}

/// Configuration options matching Embla / shadcn `opts` (`align`, `loop`, `direction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarouselOptions {
    /// Alignment of snapped slides inside the viewport.
    pub align: CarouselAlign,
    /// When `true`, navigation wraps around seamlessly from last to first slide.
    pub loop_slides: bool,
    /// Horizontal scroll direction (`Ltr` or `Rtl`).
    pub direction: CarouselDirection,
}

impl Default for CarouselOptions {
    fn default() -> Self {
        Self {
            align: CarouselAlign::Start,
            loop_slides: false,
            direction: CarouselDirection::Ltr,
        }
    }
}

/// Pure Rust stateful controller mirroring shadcn/Embla's `CarouselApi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarouselApi {
    selected: usize,
    count: usize,
    loop_slides: bool,
}

impl CarouselApi {
    /// Creates a new [`CarouselApi`] for `count` snap points.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self {
            selected: 0,
            count,
            loop_slides: false,
        }
    }

    /// Configures whether `scroll_prev` and `scroll_next` wrap around.
    #[must_use]
    pub const fn with_loop(mut self, loop_slides: bool) -> Self {
        self.loop_slides = loop_slides;
        self
    }

    /// Returns the 0-based active snap index (`selectedScrollSnap()`).
    #[must_use]
    pub const fn selected_snap(&self) -> usize {
        self.selected
    }

    /// Returns the total number of snap points (`scrollSnapList().length`).
    #[must_use]
    pub const fn snap_count(&self) -> usize {
        self.count
    }

    /// Returns `true` if stepping backward is permitted (`canScrollPrev()`).
    #[must_use]
    pub const fn can_scroll_prev(&self) -> bool {
        self.count > 1 && (self.loop_slides || self.selected > 0)
    }

    /// Returns `true` if stepping forward is permitted (`canScrollNext()`).
    #[must_use]
    pub const fn can_scroll_next(&self) -> bool {
        self.count > 1 && (self.loop_slides || self.selected + 1 < self.count)
    }

    /// Steps backward by one snap point (`scrollPrev()`).
    pub fn scroll_prev(&mut self) {
        self.selected = step_slide_index(self.selected, -1, self.count, self.loop_slides);
    }

    /// Steps forward by one snap point (`scrollNext()`).
    pub fn scroll_next(&mut self) {
        self.selected = step_slide_index(self.selected, 1, self.count, self.loop_slides);
    }

    /// Jumps directly to `index` (`scrollTo(index)`).
    pub fn scroll_to(&mut self, index: usize) {
        if self.count > 0 {
            self.selected = index.min(self.count - 1);
        }
    }

    /// Updates the selected snap from a normalized pointer drag ratio (`0.0..=1.0`).
    pub fn scrub_ratio(&mut self, ratio: f32) {
        if self.count <= 1 {
            self.selected = 0;
            return;
        }
        let max_idx = (self.count - 1) as f32;
        self.selected = (ratio.clamp(0.0, 1.0) * max_idx).round() as usize;
    }
}

/// Convenience styled slide container (`CarouselItem`) for composable carousel cards.
#[derive(Debug, Clone)]
pub struct CarouselItem {
    child: NodeId,
    bg_elevated: bool,
}

impl CarouselItem {
    /// Wraps `child` inside a bordered surface slide card.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            bg_elevated: false,
        }
    }

    /// Uses `theme.colors.elevated` instead of `theme.colors.surface`.
    #[must_use]
    pub const fn elevated(mut self, enabled: bool) -> Self {
        self.bg_elevated = enabled;
        self
    }

    /// Emits the styled slide card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        div()
            .col()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .p(theme.space.md)
            .bg(if self.bg_elevated {
                c.elevated
            } else {
                c.surface
            })
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .child(self.child)
            .build(arena)
    }
}

/// Circular shadcn/ui navigation button (`CarouselPrevious` / `CarouselNext`).
#[derive(Debug, Clone, Copy)]
pub struct CarouselNavButton {
    icon: IconKind,
    action: ActionId,
    disabled: bool,
}

impl CarouselNavButton {
    /// Creates a circular navigation button with `icon` and `action`.
    #[must_use]
    pub fn new(icon: IconKind, action: impl Into<Action>) -> Self {
        Self {
            icon,
            action: action.into().id(),
            disabled: false,
        }
    }

    /// Disables click handling and dims the icon when at the start/end bound.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the 32x32 circular navigation button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let icon_node = Icon::new(self.icon)
            .size(14.0)
            .color(if self.disabled { c.text_muted } else { c.text })
            .build(arena, theme);
        let nav_lbl = match self.icon {
            IconKind::ChevronUp | IconKind::ArrowLeft | IconKind::ChevronLeft => "Previous slide",
            IconKind::ChevronDown | IconKind::ArrowRight | IconKind::ChevronRight => "Next slide",
            _ => "Navigate carousel",
        };
        let mut btn = div()
            .row()
            .w(32.0)
            .min_w(32.0)
            .h(32.0)
            .min_h(32.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .opacity(if self.disabled { 0.45 } else { 1.0 })
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Button, nav_lbl)
                    .disabled(self.disabled),
            )
            .child(icon_node);
        if !self.disabled {
            btn = btn
                .hover_bg(c.elevated)
                .on_click(Action::from_id(self.action));
        }
        btn.build(arena)
    }
}
