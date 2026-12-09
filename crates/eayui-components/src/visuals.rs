//! Visual and data-chart components: [`Carousel`] and [`Chart`].

use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text};

use crate::{BORDER_W, Icon, IconKind};

pub use crate::chart::{
    Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChartStyle, ResolvedChartStyle,
    compute_y_ticks, format_chart_value, interpolate_wave_samples, normalize_chart_heights,
    resolve_chart_style,
};

// ---------------------------------------------------------------------------
// Carousel
// ---------------------------------------------------------------------------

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
    pub const fn new(icon: IconKind, action: ActionId) -> Self {
        Self {
            icon,
            action,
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
            .child(icon_node);
        if !self.disabled {
            btn = btn.hover_bg(c.elevated).on_click(self.action);
        }
        btn.build(arena)
    }
}

/// Silky-smooth spring-animated slide carousel with multi-item `basis` sizing,
/// configurable spacing, horizontal/vertical orientation, drag scrubbing,
/// autoplay progress, RTL support, circular nav buttons, and animated dot pagination.
#[derive(Debug, Clone)]
pub struct Carousel {
    id: u64,
    slides: Vec<NodeId>,
    active: usize,
    width: f32,
    height: f32,
    basis: f32,
    spacing: f32,
    orientation: CarouselOrientation,
    options: CarouselOptions,
    on_prev: ActionId,
    on_next: ActionId,
    on_select_base: Option<ActionId>,
    on_scrub: Option<ActionId>,
    show_dots: bool,
    show_counter: bool,
    autoplay_secs: Option<f32>,
    autoplay_paused: bool,
}

impl Carousel {
    /// Creates a new [`Carousel`] displaying `slides` with spring motion toward `active`.
    #[must_use]
    pub fn new(
        slides: impl IntoIterator<Item = NodeId>,
        active: usize,
        on_prev: ActionId,
        on_next: ActionId,
    ) -> Self {
        Self {
            id: 0xCA05_E100_0000_0001 ^ on_prev.wrapping_mul(31) ^ on_next,
            slides: slides.into_iter().collect(),
            active,
            width: 340.0,
            height: 180.0,
            basis: 1.0,
            spacing: 12.0,
            orientation: CarouselOrientation::Horizontal,
            options: CarouselOptions {
                loop_slides: true,
                ..CarouselOptions::default()
            },
            on_prev,
            on_next,
            on_select_base: None,
            on_scrub: None,
            show_dots: true,
            show_counter: false,
            autoplay_secs: None,
            autoplay_paused: false,
        }
    }

    /// Sets an explicit animation identity key so multiple carousels on the same page
    /// maintain independent spring states.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sets viewport dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(120.0);
        self.height = height.max(80.0);
        self
    }

    /// Sets the fraction of viewport size occupied by each slide item
    /// (e.g., `1.0` = full width, `0.5` = `basis-1/2`, `1.0 / 3.0` = `basis-1/3`).
    #[must_use]
    pub fn basis(mut self, basis: f32) -> Self {
        self.basis = basis.clamp(0.2, 1.0);
        self
    }

    /// Sets the gap between adjacent slide items in logical pixels (`pl-4` / `-ml-4`).
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Sets horizontal or vertical scrolling orientation.
    #[must_use]
    pub const fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets full [`CarouselOptions`] (`align`, `loop_slides`, `direction`).
    #[must_use]
    pub const fn options(mut self, options: CarouselOptions) -> Self {
        self.options = options;
        self
    }

    /// Enables or disables loop wrap-around at the ends.
    #[must_use]
    pub const fn loop_slides(mut self, enabled: bool) -> Self {
        self.options.loop_slides = enabled;
        self
    }

    /// Sets slide snap alignment (`Start`, `Center`, `End`).
    #[must_use]
    pub const fn align(mut self, align: CarouselAlign) -> Self {
        self.options.align = align;
        self
    }

    /// Sets horizontal scroll direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: CarouselDirection) -> Self {
        self.options.direction = direction;
        self
    }

    /// Enables clickable dot indicators dispatching `base + snap_index`.
    #[must_use]
    pub const fn on_select_dot(mut self, base_action: ActionId) -> Self {
        self.on_select_base = Some(base_action);
        self
    }

    /// Enables drag/swipe scrubbing across the viewport stage.
    #[must_use]
    pub const fn on_scrub(mut self, drag_action: ActionId) -> Self {
        self.on_scrub = Some(drag_action);
        self
    }

    /// Shows or hides the animated pill pagination dots.
    #[must_use]
    pub const fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Shows a muted `"Slide X of Y"` counter below the carousel (matching `carousel-api`).
    #[must_use]
    pub const fn show_counter(mut self, show: bool) -> Self {
        self.show_counter = show;
        self
    }

    /// Enables smooth timed autoplay advancing every `delay_secs` seconds unless `paused`.
    #[must_use]
    pub fn autoplay(mut self, delay_secs: f32, paused: bool) -> Self {
        self.autoplay_secs = Some(delay_secs.max(0.5));
        self.autoplay_paused = paused;
        self
    }

    /// Computes how many discrete snap positions exist for `count` items at `basis`.
    #[must_use]
    pub fn snap_count_for(count: usize, basis: f32, align: CarouselAlign) -> usize {
        if count == 0 {
            return 0;
        }
        let visible = (1.0 / basis.clamp(0.2, 1.0)).floor().max(1.0) as usize;
        match align {
            CarouselAlign::Center => count,
            CarouselAlign::Start | CarouselAlign::End => count.saturating_sub(visible) + 1,
        }
    }

    /// Emits the spring-animated carousel into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let count = self.slides.len();
        let snap_count = Self::snap_count_for(count, self.basis, self.options.align).max(1);

        let (effective_active, autoplay_progress) = match self.autoplay_secs {
            Some(delay) if count > 1 && !self.autoplay_paused => {
                arena.wants_continuous_frame = true;
                let ticks = (arena.elapsed_secs / delay).floor() as usize;
                let prog = ((arena.elapsed_secs % delay) / delay).clamp(0.0, 1.0);
                ((self.active + ticks) % snap_count, Some(prog))
            }
            Some(_) => (self.active.min(snap_count.saturating_sub(1)), Some(0.0)),
            None => (
                if self.options.loop_slides && snap_count > 0 {
                    self.active % snap_count
                } else {
                    self.active.min(snap_count.saturating_sub(1))
                },
                None,
            ),
        };

        let is_vertical = self.orientation == CarouselOrientation::Vertical;
        let is_rtl = !is_vertical && self.options.direction == CarouselDirection::Rtl;

        let visible_f = (1.0 / self.basis).max(1.0);
        let visible_gaps = (visible_f - 1.0).max(0.0);
        let (item_w, item_h, step_px, viewport_extent, total_track) = if is_vertical {
            let ih = ((self.height - self.spacing * visible_gaps) / visible_f).max(48.0);
            let step = ih + self.spacing;
            let total = if count == 0 {
                self.height
            } else {
                count as f32 * ih + (count.saturating_sub(1) as f32) * self.spacing
            };
            (self.width, ih, step, self.height, total)
        } else {
            let iw = ((self.width - self.spacing * visible_gaps) / visible_f).max(60.0);
            let step = iw + self.spacing;
            let total = if count == 0 {
                self.width
            } else {
                count as f32 * iw + (count.saturating_sub(1) as f32) * self.spacing
            };
            (iw, self.height, step, self.width, total)
        };

        let max_offset = (total_track - viewport_extent).max(0.0);
        let raw_target = match self.options.align {
            CarouselAlign::Start => effective_active as f32 * step_px,
            CarouselAlign::Center => {
                let item_ext = if is_vertical { item_h } else { item_w };
                let center_pad = (viewport_extent - item_ext) * 0.5;
                (effective_active as f32 * step_px - center_pad).clamp(0.0, max_offset)
            }
            CarouselAlign::End => {
                let item_ext = if is_vertical { item_h } else { item_w };
                let end_pad = viewport_extent - item_ext;
                (effective_active as f32 * step_px - end_pad).clamp(0.0, max_offset)
            }
        }
        .clamp(0.0, max_offset);

        let target_offset = if is_rtl {
            (max_offset - raw_target).max(0.0)
        } else {
            raw_target
        };

        // Critically-damped GPU spring motion for silky 120 FPS glide!
        let anim_key = 0xCA05_E100_0000_0000 ^ self.id;
        let animated_offset = arena.animate_spring(anim_key, target_offset);

        // Build ordered slide slots (reversed visually in RTL so slide 0 starts on the right).
        let mut slide_nodes = Vec::with_capacity(count);
        for visual_pos in 0..count {
            let logical_idx = if is_rtl {
                count - 1 - visual_pos
            } else {
                visual_pos
            };
            let slide_child = self.slides[logical_idx];
            // Subtle depth opacity fade for slides away from the active focal point in single-view mode
            let slide_opacity = if self.basis >= 0.95 {
                let expected = if is_rtl {
                    max_offset - (logical_idx as f32 * step_px).clamp(0.0, max_offset)
                } else {
                    (logical_idx as f32 * step_px).clamp(0.0, max_offset)
                };
                let dist = ((animated_offset - expected).abs() / step_px.max(1.0)).clamp(0.0, 1.0);
                1.0 - dist * 0.35
            } else {
                1.0
            };
            let slot = div()
                .col()
                .w(item_w)
                .min_w(item_w)
                .max_w(item_w)
                .h(item_h)
                .min_h(item_h)
                .max_h(item_h)
                .shrink_0()
                .opacity(slide_opacity)
                .child(slide_child)
                .build(arena);
            slide_nodes.push(slot);
        }

        let track = if is_vertical {
            div()
                .col()
                .w_full()
                .shrink_0()
                .gap(self.spacing)
                .translate(0.0, -animated_offset)
                .children(slide_nodes)
                .build(arena)
        } else {
            div()
                .row()
                .h_full()
                .shrink_0()
                .gap(self.spacing)
                .translate(-animated_offset, 0.0)
                .children(slide_nodes)
                .build(arena)
        };

        let mut viewport = div()
            .row()
            .w(self.width)
            .min_w(self.width)
            .max_w(self.width)
            .h(self.height)
            .min_h(self.height)
            .max_h(self.height)
            .shrink_0()
            .clip()
            .rounded(theme.radius.lg)
            .child(track);
        if let Some(drag_act) = self.on_scrub {
            viewport = viewport.on_drag(drag_act);
        }
        let stage = viewport.build(arena);

        let can_prev = snap_count > 1 && (self.options.loop_slides || effective_active > 0);
        let can_next =
            snap_count > 1 && (self.options.loop_slides || effective_active + 1 < snap_count);

        let main_stage = if is_vertical {
            let prev_btn = CarouselNavButton::new(IconKind::ChevronUp, self.on_prev)
                .disabled(!can_prev)
                .build(arena, theme);
            let next_btn = CarouselNavButton::new(IconKind::ChevronDown, self.on_next)
                .disabled(!can_next)
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .gap(theme.space.sm)
                .children([prev_btn, stage, next_btn])
                .build(arena)
        } else if is_rtl {
            // RTL: Next button sits on the left pointing left; Previous button sits on the right pointing right.
            let next_btn = CarouselNavButton::new(IconKind::ArrowLeft, self.on_next)
                .disabled(!can_next)
                .build(arena, theme);
            let prev_btn = CarouselNavButton::new(IconKind::ArrowRight, self.on_prev)
                .disabled(!can_prev)
                .build(arena, theme);
            div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([next_btn, stage, prev_btn])
                .build(arena)
        } else {
            let prev_btn = CarouselNavButton::new(IconKind::ArrowLeft, self.on_prev)
                .disabled(!can_prev)
                .build(arena, theme);
            let next_btn = CarouselNavButton::new(IconKind::ArrowRight, self.on_next)
                .disabled(!can_next)
                .build(arena, theme);
            div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children([prev_btn, stage, next_btn])
                .build(arena)
        };

        let mut footer_parts = vec![main_stage];

        // Optional autoplay progress bar
        if let Some(prog) = autoplay_progress {
            let bar_w = (self.width * 0.6).max(120.0);
            let fill_w = (bar_w * prog).max(2.0);
            let bar = div()
                .row()
                .w(bar_w)
                .h(3.0)
                .bg(c.border)
                .rounded(theme.radius.full)
                .clip()
                .child(
                    div()
                        .w(fill_w)
                        .h_full()
                        .bg(c.accent)
                        .rounded(theme.radius.full)
                        .build(arena),
                )
                .build(arena);
            footer_parts.push(bar);
        }

        // Animated spring pill pagination dots
        if self.show_dots && snap_count > 1 {
            let mut dots = Vec::with_capacity(snap_count);
            for i in 0..snap_count {
                let logical_dot = if is_rtl { snap_count - 1 - i } else { i };
                let is_active = logical_dot == effective_active;
                let dot_w = arena.animate_spring(
                    anim_key.wrapping_add(100 + logical_dot as u64),
                    if is_active { 20.0 } else { 6.0 },
                );
                let mut dot = div()
                    .w(dot_w.max(6.0))
                    .h(6.0)
                    .bg(if is_active {
                        c.accent
                    } else {
                        c.border_strong
                    })
                    .rounded(theme.radius.full);
                if let Some(base) = self.on_select_base {
                    dot = dot.hover_bg(c.text_secondary).on_click(base + logical_dot as u64);
                }
                dots.push(dot.build(arena));
            }
            let dot_row = div()
                .row()
                .items_center()
                .justify_center()
                .gap(6.0)
                .children(dots)
                .build(arena);
            footer_parts.push(dot_row);
        }

        if self.show_counter && snap_count > 0 {
            let counter = text(
                arena,
                format!("Slide {} of {}", effective_active + 1, snap_count),
                c.text_muted,
                theme.type_scale.caption,
            );
            footer_parts.push(counter);
        }

        div()
            .col()
            .items_center()
            .gap(theme.space.sm)
            .children(footer_parts)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_slide_index_should_wrap_both_directions() {
        assert_eq!(wrap_slide_index(0, -1, 3), 2);
        assert_eq!(wrap_slide_index(2, 1, 3), 0);
        assert_eq!(wrap_slide_index(1, 1, 3), 2);
    }

    #[test]
    fn carousel_api_should_clamp_or_loop_cleanly() {
        let mut api = CarouselApi::new(5);
        assert!(!api.can_scroll_prev());
        assert!(api.can_scroll_next());
        api.scroll_prev();
        assert_eq!(api.selected_snap(), 0);
        api.scroll_next();
        assert_eq!(api.selected_snap(), 1);
        api.scrub_ratio(1.0);
        assert_eq!(api.selected_snap(), 4);
        assert!(!api.can_scroll_next());

        let mut looping = CarouselApi::new(5).with_loop(true);
        assert!(looping.can_scroll_prev());
        looping.scroll_prev();
        assert_eq!(looping.selected_snap(), 4);
    }

    #[test]
    fn snap_count_should_account_for_multi_item_basis() {
        assert_eq!(Carousel::snap_count_for(5, 1.0, CarouselAlign::Start), 5);
        assert_eq!(Carousel::snap_count_for(5, 1.0 / 3.0, CarouselAlign::Start), 3);
        assert_eq!(Carousel::snap_count_for(5, 0.5, CarouselAlign::Start), 4);
        assert_eq!(Carousel::snap_count_for(5, 1.0 / 3.0, CarouselAlign::Center), 5);
    }
}
