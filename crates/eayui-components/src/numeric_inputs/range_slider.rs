//! Dual-thumb [`RangeSlider`] for selecting an inclusive `[low, high]` span.

use super::slider::{slide_overshoot, slider_follow, slider_lifted};
use crate::thumb::{Flex, Thumb};
use crate::{
    BORDER_W, ControlSize, ControlState, ResolvedSliderStyle, SliderStyle, normalize_slider_ratio,
    resolve_slider_style, step_slider_value,
};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text_medium,
    text_mono,
};
use std::borrow::Cow;

const RANGE_DEFAULT_WIDTH: f32 = 240.0;

/// Continuous or stepped dual-thumb range slider.
#[derive(Debug, Clone)]
pub struct RangeSlider<'a> {
    low: f32,
    high: f32,
    min: f32,
    max: f32,
    step: Option<f32>,
    width: f32,
    label: Option<Cow<'a, str>>,
    show_value: bool,
    size: ControlSize,
    state: ControlState,
    on_change_low: Option<ActionId>,
    on_change_high: Option<ActionId>,
    on_slide: Option<ActionId>,
    auto_keys: Option<(u64, u64)>,
    rtl: bool,
    style: SliderStyle,
}

impl<'a> RangeSlider<'a> {
    /// Creates a range slider for `[low, high]` within `[min, max]`.
    #[must_use]
    pub fn new(low: f32, high: f32, min: f32, max: f32) -> Self {
        Self {
            low,
            high,
            min,
            max,
            step: None,
            width: RANGE_DEFAULT_WIDTH,
            label: None,
            show_value: true,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_change_low: None,
            on_change_high: None,
            on_slide: None,
            auto_keys: None,
            rtl: false,
            style: SliderStyle::default(),
        }
    }

    /// Right-to-left track: the minimum sits at the right edge and `ArrowLeft` raises a thumb.
    #[must_use]
    pub const fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Sets an optional quantization step.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Sets the track width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(64.0);
        self
    }

    /// Attaches an optional label above the track.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Controls whether the numeric readout is shown.
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the control as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the control as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Drag action for the low thumb. The ratio is along the track, see [`range_low_from_ratio`].
    #[must_use]
    pub fn on_change_low(mut self, action: impl Into<Action>) -> Self {
        self.on_change_low = Some(action.into().id());
        self
    }

    /// Drag action for the high thumb. The ratio is along the track, see [`range_high_from_ratio`].
    #[must_use]
    pub fn on_change_high(mut self, action: impl Into<Action>) -> Self {
        self.on_change_high = Some(action.into().id());
        self
    }

    /// Drag anywhere on the track. `ratio_x` is the position along the rail (`0.0` = `min`).
    ///
    /// The app picks the nearer thumb (see [`range_targets_high`]) and keeps that choice until drag end.
    #[must_use]
    pub fn on_slide(mut self, action: impl Into<Action>) -> Self {
        self.on_slide = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides (shared with [`crate::Slider`]).
    #[must_use]
    pub fn style(mut self, style: SliderStyle) -> Self {
        self.style = style;
        self
    }

    /// Uncontrolled mode: the track drag moves whichever thumb is nearer.
    fn apply_auto(&mut self, arena: &mut UiArena) {
        let span = (self.max - self.min).max(f32::EPSILON);
        let ratio = |v: f32| ((v - self.min) / span).clamp(0.0, 1.0);
        let seed = ("range-slider", self.min.to_bits(), self.max.to_bits());
        let k = crate::auto::key(arena, seed);
        let (k_lo, k_hi, k_drag) = (k, k ^ 0x1, k ^ 0x2);
        let mut lo = arena.auto_ratio(k_lo, ratio(self.low.min(self.high)));
        let mut hi = arena.auto_ratio(k_hi, ratio(self.high.max(self.low)));
        if let Some(r) = arena.auto_ratio_value(k_drag) {
            if (r - lo).abs() <= (r - hi).abs() {
                lo = r;
                arena.set_auto_ratio(k_lo, r);
            } else {
                hi = r;
                arena.set_auto_ratio(k_hi, r);
            }
        }
        // A thumb stops at the other one instead of trading places with it.
        if lo > hi {
            if arena.active_action == Some(eayui_core::auto_drag_action(k_hi)) {
                hi = lo;
                arena.set_auto_ratio(k_hi, hi);
            } else {
                lo = hi;
                arena.set_auto_ratio(k_lo, lo);
            }
        }
        self.low = self.min + lo * span;
        self.high = self.min + hi * span;
        self.on_slide = Some(eayui_core::auto_drag_action(k_drag));
        self.auto_keys = Some((k_lo, k_hi));
    }

    /// Emits the dual-thumb range into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.state.disabled
            && crate::auto::is_auto(self.on_slide)
            && crate::auto::is_auto(self.on_change_low)
            && crate::auto::is_auto(self.on_change_high)
        {
            self.apply_auto(arena);
        }
        let s = resolve_slider_style(theme, self.size, self.state, self.style);
        let lo = step_slider_value(self.low.min(self.high), self.min, self.max, self.step);
        let hi = step_slider_value(self.high.max(self.low), self.min, self.max, self.step);
        let lo_r = normalize_slider_ratio(lo, self.min, self.max);
        let hi_r = normalize_slider_ratio(hi, self.min, self.max);

        let rail_h = s.thumb_height.max(22.0);
        let usable_w = (self.width - s.thumb_width).max(1.0);
        let track_top = ((rail_h - s.track_height) * 0.5).max(0.0);
        // Each thumb is its own Tab stop and adjustable control (#191).
        let span = (self.max - self.min).max(f32::EPSILON);
        let step = self.step.filter(|v| *v > 0.0).map_or(0.01, |v| v / span);
        let thumb_actions = if self.state.disabled {
            (None, None)
        } else if let Some((k_lo, k_hi)) = self.auto_keys {
            (
                Some(eayui_core::auto_drag_action(k_lo)),
                Some(eayui_core::auto_drag_action(k_hi)),
            )
        } else {
            (self.on_change_low, self.on_change_high)
        };
        for (act, r) in [(thumb_actions.0, lo_r), (thumb_actions.1, hi_r)] {
            if let Some(act) = act {
                arena.bind_adjust(
                    act,
                    eayui_core::AdjustSpec {
                        ratio: r,
                        step,
                        page: (step * 10.0).min(1.0),
                        rtl: self.rtl,
                    },
                );
            }
        }
        let slide = if self.state.disabled {
            None
        } else {
            self.on_slide.or(self.on_change_low).or(self.on_change_high)
        };
        // On the rail the thumb nearer to the pointer is the one being dragged.
        let on_rail = arena.drag.filter(|d| Some(d.source) == slide).map(|d| {
            let r = (d.pos.0 - d.source_bounds.x) / d.source_bounds.width.max(1.0);
            (r - hi_r).abs() < (r - lo_r).abs() || (lo_r == hi_r && r > hi_r)
        });
        let mut place = |action: Option<ActionId>, ratio: f32, is_high: bool| {
            let Some(id) = action.or(slide).filter(|_| !self.state.disabled) else {
                return RangeThumb {
                    x: usable_w * ratio + s.thumb_width * 0.5,
                    size: (s.thumb_width, s.thumb_height),
                };
            };
            let grabbed = action.is_some() && arena.active_action == action;
            let held = grabbed || on_rail == Some(is_high);
            let source = if grabbed { action } else { slide };
            let past = match source {
                Some(source) if held => slide_overshoot(arena, source) / usable_w,
                _ => 0.0,
            };
            let target = ratio + past;
            let thumb = Thumb {
                key: (0x5A4E_0000_0000_0000 | u64::from(is_high) << 47) ^ id,
                unit: usable_w,
                rest: (s.thumb_width, s.thumb_height),
                lifted: slider_lifted(&s, false),
                flex: Flex::Thumb,
                hop: false,
            };
            let follow = slider_follow(arena, &thumb, target, held && self.step.is_none());
            let pose = thumb.step(arena, target, follow, held);
            RangeThumb {
                x: usable_w * pose.pos + s.thumb_width * 0.5,
                size: pose.size,
            }
        };
        let lo_pose = place(thumb_actions.0, lo_r, false);
        let hi_pose = place(thumb_actions.1, hi_r, true);

        let fill_left = lo_pose.x.clamp(0.0, self.width);
        let fill_w = (hi_pose.x.min(self.width) - fill_left).max(s.track_height);

        let fill = div()
            .absolute()
            .inset(Some(track_top), None, None, Some(fill_left))
            .w(fill_w)
            .h(s.track_height)
            .bg(s.fill_bg)
            .rounded(theme.radius.full)
            .build(arena);

        let track = div()
            .absolute()
            .inset(Some(track_top), None, None, Some(0.0))
            .w(self.width)
            .h(s.track_height)
            .bg(s.track_bg)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.full)
            .build(arena);

        let lo_thumb = thumb_node(
            arena,
            theme,
            &s,
            rail_h,
            lo_pose,
            thumb_actions.0,
            "Minimum",
        );
        let hi_thumb = thumb_node(
            arena,
            theme,
            &s,
            rail_h,
            hi_pose,
            thumb_actions.1,
            "Maximum",
        );

        let mut rail = div()
            .row()
            .w(self.width)
            .h(rail_h)
            .accessible(
                Accessible::new(
                    AccessRole::Slider,
                    self.label.as_deref().unwrap_or("Range slider"),
                )
                .value(format_pair(lo, hi))
                .numeric_range(f64::from(lo), f64::from(self.min), f64::from(self.max))
                .disabled(self.state.disabled),
            )
            .children([track, fill, lo_thumb, hi_thumb]);
        if let Some(act) = slide {
            rail = rail.on_drag(Action::from_id(act));
        }
        let rail = rail.build(arena);

        if self.label.is_none() && !self.show_value {
            return rail;
        }

        let mut header_children = Vec::new();
        if let Some(lbl) = self.label {
            header_children.push(text_medium(arena, lbl, s.fg, s.font_size));
        }
        header_children.push(div().grow(1.0).build(arena));
        if self.show_value {
            let formatted = format_pair(lo, hi);
            header_children.push(text_mono(
                arena,
                formatted,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }

        let header = div()
            .row()
            .items_center()
            .w(self.width)
            .children(header_children)
            .build(arena);

        div()
            .col()
            .gap(theme.space.xs)
            .children([header, rail])
            .build(arena)
    }
}

/// Centre along the rail and size of one thumb.
struct RangeThumb {
    x: f32,
    size: (f32, f32),
}

fn thumb_node(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedSliderStyle,
    rail_h: f32,
    pose: RangeThumb,
    action: Option<ActionId>,
    label: &str,
) -> NodeId {
    let (w, h) = pose.size;
    let mut thumb = div()
        .absolute()
        .inset(Some((rail_h - h) * 0.5), None, None, Some(pose.x - w * 0.5))
        .w(w)
        .h(h)
        .bg(s.thumb_bg)
        .border(s.thumb_border_width, s.thumb_border)
        .rounded(theme.radius.full)
        .box_shadow(theme.shadow.sm)
        .accessible(Accessible::new(AccessRole::Slider, label).disabled(action.is_none()));
    if let Some(act) = action {
        thumb = thumb.on_drag(Action::from_id(act)).drag_along_parent();
    }
    thumb.build(arena)
}

/// `true` when `ratio` is closer to `high` than to `low` on `[min, max]`.
#[must_use]
pub fn range_targets_high(ratio: f32, low: f32, high: f32, min: f32, max: f32) -> bool {
    let lo = normalize_slider_ratio(low, min, max);
    let hi = normalize_slider_ratio(high, min, max);
    let r = ratio.clamp(0.0, 1.0);
    (r - hi).abs() < (r - lo).abs()
}

fn format_pair(lo: f32, hi: f32) -> String {
    let fmt = |v: f32| {
        if (v.fract()).abs() < 1e-4 {
            format!("{v:.0}")
        } else {
            format!("{v:.1}")
        }
    };
    format!("{} – {}", fmt(lo), fmt(hi))
}

/// Maps a drag `ratio_x` to a low value that never exceeds `high`.
#[must_use]
pub fn range_low_from_ratio(ratio: f32, high: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    let raw = crate::slider_value_from_ratio(ratio, min, max, step);
    raw.min(high)
}

/// Maps a drag `ratio_x` to a high value that never goes below `low`.
#[must_use]
pub fn range_high_from_ratio(ratio: f32, low: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    let raw = crate::slider_value_from_ratio(ratio, min, max, step);
    raw.max(low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_helpers_should_clamp_crossed_thumbs() {
        assert!((range_low_from_ratio(0.9, 50.0, 0.0, 100.0, None) - 50.0).abs() < 1e-4);
        assert!((range_high_from_ratio(0.1, 50.0, 0.0, 100.0, None) - 50.0).abs() < 1e-4);
        assert!((range_low_from_ratio(0.25, 80.0, 0.0, 100.0, Some(10.0)) - 30.0).abs() < 1e-4);
        assert!(!range_targets_high(0.2, 20.0, 80.0, 0.0, 100.0));
        assert!(range_targets_high(0.7, 20.0, 80.0, 0.0, 100.0));
    }

    #[test]
    fn slide_drag_should_cover_the_rail_not_the_thumb() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let id = RangeSlider::new(20.0, 80.0, 0.0, 100.0)
            .label("Price")
            .on_slide(Action::from_id(7))
            .build(&mut arena, &t);
        let rail = arena.nodes[id].children[1];
        assert_eq!(arena.nodes[rail].on_drag, Some(7));
        assert!(
            arena.nodes[rail]
                .children
                .iter()
                .all(|&child| arena.nodes[child].on_drag.is_none())
        );
    }

    #[test]
    fn slide_hit_should_land_on_the_rail_including_the_thumb() {
        let mut arena = UiArena::default();
        let mut text = eayui_core::text::TextEngine::new();
        let t = EayTheme::dark();
        let root = RangeSlider::new(20.0, 80.0, 0.0, 100.0)
            .width(200.0)
            .label("Price")
            .on_slide(Action::from_id(7))
            .build(&mut arena, &t);
        eayui_core::layout::compute_layout(&mut arena, root, 400.0, 200.0, &mut text)
            .expect("layout");
        let rail = arena.nodes[root].children[1];
        let b = arena.nodes[rail].computed_bounds;
        assert!(b.width > 100.0);
        let mid = arena.hit_test_drag(b.x + b.width * 0.5, b.y + b.height * 0.5);
        let thumb = arena.hit_test_drag(b.x + 8.0, b.y + b.height * 0.5);
        assert_eq!(mid.map(|(_, action, _)| action), Some(7));
        assert_eq!(thumb.map(|(_, action, _)| action), Some(7));
    }
}
