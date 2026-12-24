//! `SegmentedControl` (iOS/Linear-style segmented switch).

use crate::glass_lens::OnGlass;
use crate::icons::{Icon, IconKind};
use crate::thumb::{Flex, SlideRow, Thumb, tuned};
use crate::{Badge, BadgeTone};
use eayui_core::{
    Action, ActionId, DivBuilder, EayTheme, FocusNav, LiquidGlass, NodeId, Rgba, UiArena, div,
    rubber_band, text_medium, text_no_wrap, text_semibold,
};

const SEGMENT_KEY: u64 = 0x5345_474D_0000_0000;

/// Left edge and width of the sliding pill at fractional segment position `pos`,
/// given each segment's `(x, width)`: between two segments it blends their boxes.
#[must_use]
pub fn segmented_thumb(segments: &[(f32, f32)], pos: f32) -> Option<(f32, f32)> {
    let last = segments.len().checked_sub(1)?;
    let pos = pos.clamp(0.0, last as f32);
    let from = segments[pos.floor() as usize];
    let to = segments[(pos.ceil() as usize).min(last)];
    let t = pos.fract();
    Some((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t))
}

/// Size variant for [`SegmentedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentedSize {
    /// Compact 28px height strip.
    Sm,
    /// Standard 34px height strip.
    #[default]
    Md,
    /// Prominent 40px height strip.
    Lg,
}

/// Single selectable segment inside a [`SegmentedControl`].
#[derive(Debug, Clone, Copy)]
pub struct SegmentOption<'a> {
    /// Segment display label.
    pub label: &'a str,
    /// Optional leading GPU icon.
    pub icon: Option<IconKind>,
    /// Optional trailing count or badge label.
    pub badge: Option<&'a str>,
    /// Action dispatched when this segment is clicked.
    pub action: ActionId,
}

impl<'a> SegmentOption<'a> {
    /// Creates a new segment option with `label` and `action`.
    #[must_use]
    pub fn new(label: &'a str, action: impl Into<Action>) -> Self {
        Self {
            label,
            icon: None,
            badge: None,
            action: action.into().id(),
        }
    }

    /// Attaches a leading icon to this segment.
    #[must_use]
    pub const fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a compact trailing badge string to this segment.
    #[must_use]
    pub const fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }
}

/// iOS / Linear-style segmented control with elevated active pill and optional icons/badges.
#[derive(Debug, Clone)]
pub struct SegmentedControl<'a> {
    options: Vec<SegmentOption<'a>>,
    active: usize,
    size: SegmentedSize,
    full_width: bool,
    disabled: bool,
    glass: bool,
}

impl<'a> SegmentedControl<'a> {
    /// Creates a new [`SegmentedControl`] from `options` with `active` index selected.
    #[must_use]
    pub fn new(options: impl IntoIterator<Item = SegmentOption<'a>>, active: usize) -> Self {
        Self {
            options: options.into_iter().collect(),
            active,
            size: SegmentedSize::Md,
            full_width: false,
            disabled: false,
            glass: false,
        }
    }

    /// Sets the visual size (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub const fn size(mut self, size: SegmentedSize) -> Self {
        self.size = size;
        self
    }

    /// Stretches segments evenly to fill the container width.
    #[must_use]
    pub const fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disables pointer interaction on all segments.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draws the strip as frosted [`LiquidGlass`] with a clear glass thumb
    /// that swells while a segment is pressed. Meant for controls that float
    /// over content (photos, maps, video); over a flat surface there is
    /// nothing to refract. Falls back to the solid look under
    /// [`UiArena::reduced_transparency`].
    #[must_use]
    pub const fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Builds the GPU segmented control tree.
    /// Options whose action is [`eayui_core::AUTO_ACTION`] make it uncontrolled.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let labels: Vec<&str> = self.options.iter().map(|o| o.label).collect();
        let mut active = Some(self.active);
        crate::auto::pick(
            arena,
            self.options.iter_mut().map(|o| &mut o.action).collect(),
            &mut active,
            ("segmented", &labels),
        );
        self.active = active.unwrap_or(self.active);
        let c = &theme.colors;
        let (pad_x, pad_y, font_sz, icon_sz) = match self.size {
            SegmentedSize::Sm => (10.0, 4.0, theme.type_scale.caption, 12.0),
            SegmentedSize::Md => (13.0, 6.0, theme.type_scale.small, 13.0),
            SegmentedSize::Lg => (16.0, 8.0, theme.type_scale.body, 14.0),
        };

        // The active pill is one shared thumb that slides between segments. It is
        // placed from last frame's segment boxes, so layout changes are followed
        // exactly and only a change of selection animates.
        let actions: Vec<ActionId> = self.options.iter().map(|o| o.action).collect();
        let key = SEGMENT_KEY ^ crate::auto::key(arena, ("segmented-thumb", &labels, &actions));
        let seg_key = |idx: usize| key ^ ((idx as u64 + 1) << 40);
        let track = arena.tracked_bounds(key);
        let segs: Option<Vec<_>> = (0..self.options.len())
            .map(|i| arena.tracked_bounds(seg_key(i)))
            .collect();

        // Glass: frosted strip and a clear thumb. Either way the thumb lifts while held.
        let glass = self.glass && !arena.reduced_transparency;
        let on_glass = OnGlass::new(arena, theme, key, glass);
        let darkness = on_glass.darkness;
        let thumb = track
            .zip(segs)
            .filter(|_| !self.disabled)
            .and_then(|(track, segs)| {
                let spans: Vec<(f32, f32)> =
                    segs.iter().map(|b| (b.x - track.x, b.width)).collect();
                let row = segs.get(self.active)?;
                slide_thumb(
                    arena,
                    key,
                    &spans,
                    &actions,
                    self.active,
                    (row.y - track.y, row.height),
                    glass,
                )
            });
        let pill = |node: DivBuilder| {
            if glass {
                let sheen = Rgba::rgba8(255, 255, 255, 255).with_alpha(0.59 - 0.45 * darkness);
                node.liquid_glass(LiquidGlass::CLEAR.darkness(darkness).tinted(sheen))
            } else {
                node.bg(c.surface)
                    .border(1.0, c.border_strong)
                    .box_shadow(theme.shadow.md)
            }
        };

        // A hover fill would cover the thumb that is being dragged there.
        let held = actions.iter().any(|&a| arena.active_action == Some(a));
        let mut items = Vec::with_capacity(self.options.len() + 1);
        if let Some((x, y, w, h)) = thumb {
            let node = div()
                .absolute()
                .inset(Some(y), None, None, Some(x))
                .w(w)
                .h(h)
                .rounded(theme.radius.sm);
            items.push(pill(node).build(arena));
        }
        for (idx, opt) in self.options.into_iter().enumerate() {
            let is_active = idx == self.active;
            let fg = if self.disabled {
                c.text_muted.with_alpha(0.55)
            } else if glass {
                let strength = if is_active { 1.0 } else { 0.72 };
                on_glass.text.with_alpha(strength)
            } else if is_active {
                c.text
            } else {
                c.text_muted
            };

            let mut parts = Vec::with_capacity(3);
            if let Some(ic) = opt.icon {
                parts.push(Icon::new(ic).size(icon_sz).color(fg).build(arena, theme));
            }
            let lbl = if is_active {
                text_semibold(arena, opt.label, fg, font_sz)
            } else {
                text_medium(arena, opt.label, fg, font_sz)
            };
            parts.push(text_no_wrap(arena, lbl));
            if let Some(b) = opt.badge {
                parts.push(
                    Badge::new(b)
                        .tone(if is_active {
                            BadgeTone::Accent
                        } else {
                            BadgeTone::Neutral
                        })
                        .build(arena, theme),
                );
            }

            let mut seg = div()
                .row()
                .items_center()
                .justify_center()
                .gap(6.0)
                .px(pad_x)
                .py(pad_y)
                .rounded(theme.radius.sm)
                .track_bounds(seg_key(idx))
                .children(parts);

            if self.full_width {
                seg = seg.grow(1.0).basis_0().min_w(0.0);
            }
            if is_active && thumb.is_none() {
                // First frame (no measured boxes yet) or disabled: draw the pill in place.
                seg = pill(seg);
            } else if !is_active && !self.disabled && !held {
                seg = seg.hover_bg(c.hover);
            }
            if !self.disabled {
                seg = seg.on_click(Action::from_id(opt.action));
            }
            seg = seg.accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Button, opt.label)
                    .selected(is_active)
                    .disabled(self.disabled),
            );
            items.push(seg.build(arena));
        }

        let mut track = div()
            .row()
            .items_center()
            .gap(3.0)
            .p(3.0)
            .rounded(theme.radius.md)
            .focus_nav(FocusNav::Horizontal)
            .focus_nav_activate(true)
            .track_bounds(key)
            .children(items);
        track = if glass {
            track
                .watch_backdrop(key)
                .liquid_glass(LiquidGlass::REGULAR.darkness(darkness))
        } else {
            track.bg(c.elevated).border(1.0, c.border)
        };
        if self.full_width {
            track = track.w_full();
        }
        track
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Group,
                "Segmented control",
            ))
            .build(arena)
    }
}

/// Moves the shared thumb and returns its `(x, y, width, height)`. Dragging it selects the
/// segment it is let go over. `row` is the top edge and height of the segments.
fn slide_thumb(
    arena: &mut UiArena,
    key: u64,
    spans: &[(f32, f32)],
    actions: &[ActionId],
    active: usize,
    (top, height): (f32, f32),
    glass: bool,
) -> Option<(f32, f32, f32, f32)> {
    let last = spans.len().checked_sub(1)?;
    let unit = ((spans[last].0 - spans[0].0) / last.max(1) as f32).max(1.0);
    let slide = SlideRow::read(arena, spans, actions, active);
    let target = slide.target + rubber_band(slide.past, 8.0) / unit;
    let follow = if slide.dragged {
        tuned(0.13, 0.90)
    } else {
        tuned(0.36, 0.80)
    };
    let now = Thumb::now(arena, key, target);
    let (x, width) = segmented_thumb(spans, now)?;
    let pose = Thumb {
        key,
        unit,
        rest: (width, height),
        lifted: if glass {
            (width * 1.07 + 4.0, height * 1.25)
        } else {
            (width + 4.0, height + 4.0)
        },
        flex: Flex::Thumb,
        hop: true,
    }
    .step(arena, target, follow, slide.held.is_some());
    let past = (pose.pos - pose.pos.clamp(0.0, last as f32)) * unit;
    let (w, h) = pose.size;
    let left = x + past + (width - w) * 0.5;
    Some((left, top + (height - h) * 0.5, w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_should_blend_between_neighbouring_segments() {
        let segs = [(4.0, 60.0), (67.0, 100.0), (170.0, 40.0)];
        assert_eq!(segmented_thumb(&segs, 0.0), Some((4.0, 60.0)));
        assert_eq!(segmented_thumb(&segs, 2.0), Some((170.0, 40.0)));
        assert_eq!(segmented_thumb(&segs, 0.5), Some((35.5, 80.0)));
        // Spring overshoot past either end stays on the end segment.
        assert_eq!(segmented_thumb(&segs, 2.4), Some((170.0, 40.0)));
        assert_eq!(segmented_thumb(&segs, -0.3), Some((4.0, 60.0)));
        assert_eq!(segmented_thumb(&[], 0.0), None);
    }

    #[test]
    fn segmented_control_should_slide_one_thumb_once_segments_are_measured() {
        use eayui_core::{layout::compute_layout, text::TextEngine};
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        // Builds one frame and returns the control's children (thumb first, if any).
        let mut frame = |arena: &mut UiArena, active: usize| {
            arena.clear();
            let opts = [
                SegmentOption::new("Day", Action::from_id(11)),
                SegmentOption::new("Week", Action::from_id(12)),
                SegmentOption::new("Month", Action::from_id(13)),
            ];
            let ctrl = SegmentedControl::new(opts, active).build(arena, &theme);
            let root = div().col().items_start().p(20.0).child(ctrl).build(arena);
            compute_layout(arena, root, 600.0, 200.0, &mut engine).expect("layout");
            arena.nodes[ctrl].children.clone()
        };
        let bounds = |arena: &UiArena, node: NodeId| arena.nodes[node].computed_bounds;
        // First frame has no measurements: three segments, pill drawn in place.
        assert_eq!(frame(&mut arena, 0).len(), 3);
        // From then on a fourth node, the thumb, covers the active segment exactly.
        let kids = frame(&mut arena, 0);
        assert_eq!(kids.len(), 4);
        let (at_rest, first) = (bounds(&arena, kids[0]), bounds(&arena, kids[1]));
        assert!((at_rest.x - first.x).abs() < 0.5 && (at_rest.y - first.y).abs() < 0.5);
        assert!((at_rest.width - first.width).abs() < 0.5);
        assert!((at_rest.height - first.height).abs() < 0.5);
        // Selecting the last segment moves it there over several frames.
        frame(&mut arena, 2);
        arena.step_animations(1.0 / 60.0);
        let kids = frame(&mut arena, 2);
        let (moving, last) = (bounds(&arena, kids[0]).x, bounds(&arena, kids[3]).x);
        assert!(
            moving > at_rest.x && moving < last,
            "mid-flight at {moving}"
        );
        for _ in 0..120 {
            arena.step_animations(1.0 / 60.0);
            frame(&mut arena, 2);
        }
        let kids = frame(&mut arena, 2);
        let settled = bounds(&arena, kids[0]).x;
        assert!(
            (settled - last).abs() < 0.5,
            "settled at {settled} vs {last}"
        );
    }
}
