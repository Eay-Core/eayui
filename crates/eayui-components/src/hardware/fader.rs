//! [`HardwareFader`]: the sliding control of a mixing desk.

use super::block::{Block, grow, rect};
use super::{BLACK, HardwareStyle, WHITE, resolve_hardware_style};
use crate::device_mockup::{DeviceFinish, rgb};
use crate::glass_lens::is_dark;
use crate::thumb::{elastic, tuned};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, AdjustSpec, BoxShadow, Canvas, CursorStyle, EayTheme,
    Gradient, NodeId, Rgba, TurnSpec, UiArena, div, text, text_medium, text_semibold,
};
use std::borrow::Cow;

/// The dark at the bottom of a slot.
const HOLE: Rgba = rgb(10, 10, 12);

/// A fader: a cap that slides up and down a slot, wherever you take hold of it. With
/// [`Self::steps`] it holds on to each step.
///
/// Without an action it keeps its own value. With [`Self::on_drag`] the app gets the position
/// `0.0..=1.0` from the bottom up as `ratio_x` in `EayApp::on_drag`.
#[derive(Debug, Clone)]
pub struct HardwareFader<'a> {
    value: f32,
    min: f32,
    max: f32,
    length: f32,
    steps: u32,
    lamp: bool,
    finish: DeviceFinish,
    marks: Vec<Cow<'a, str>>,
    label: Cow<'a, str>,
    unit: Cow<'a, str>,
    precision: usize,
    readout: bool,
    disabled: bool,
    on_drag: Option<ActionId>,
    style: HardwareStyle,
}

impl<'a> HardwareFader<'a> {
    /// Creates a fader at `value` in the range `0.0..=100.0`.
    #[must_use]
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            length: 180.0,
            steps: 0,
            lamp: true,
            finish: DeviceFinish::default(),
            marks: Vec::new(),
            label: Cow::Borrowed(""),
            unit: Cow::Borrowed(""),
            precision: 0,
            readout: false,
            disabled: false,
            on_drag: None,
            style: HardwareStyle::default(),
        }
    }

    /// Sets the values at the bottom and at the top.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = if max > min { max } else { min + 1.0 };
        self
    }

    /// Sets how far the cap slides, in logical pixels.
    #[must_use]
    pub fn length(mut self, length: f32) -> Self {
        self.length = length.clamp(60.0, 600.0);
        self
    }

    /// Sets how many steps it holds on to from one end to the other; `0` slides smoothly.
    #[must_use]
    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    /// Lights the slot up to the cap (default).
    #[must_use]
    pub fn lamp(mut self, lamp: bool) -> Self {
        self.lamp = lamp;
        self
    }

    /// Sets the metal of the cap. [`HardwareStyle::body`] paints it instead.
    #[must_use]
    pub fn finish(mut self, finish: DeviceFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Prints words or numbers next to it, spread evenly from the bottom to the top.
    #[must_use]
    pub fn marks(mut self, marks: impl IntoIterator<Item = impl Into<Cow<'a, str>>>) -> Self {
        self.marks = marks.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the label under it.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets the text after the value, such as `" dB"`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Sets how many decimals the value shows.
    #[must_use]
    pub fn precision(mut self, decimals: usize) -> Self {
        self.precision = decimals.min(3);
        self
    }

    /// Shows the value under it.
    #[must_use]
    pub fn readout(mut self, readout: bool) -> Self {
        self.readout = readout;
        self
    }

    /// Fades it and stops it from sliding.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sends the position `0.0..=1.0` to `EayApp::on_drag` as `ratio_x` while it slides.
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: HardwareStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the fader into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let span = self.max - self.min;
        let mut ratio = ((self.value - self.min) / span).clamp(0.0, 1.0);
        if ratio.is_nan() {
            ratio = 0.0;
        }
        let seed = ("hardware-fader", &*self.label);
        let key = crate::auto::key(arena, seed);
        if self.disabled {
            self.on_drag = None;
        } else if crate::auto::is_auto(self.on_drag) {
            self.on_drag = Some(crate::auto::ratio(arena, &mut ratio, seed));
        }
        let at = self.position(arena, key, ratio);
        let track = self.paint(arena, theme, at);

        let value = self.min + ratio * span;
        let shown = format!("{value:.*}{}", self.precision, self.unit);
        let name = if self.label.is_empty() {
            "Fader"
        } else {
            &self.label
        };
        let (w, h) = self.room();
        let mut node = div().w(w).h(h).shrink_0().children(track).accessible(
            Accessible::new(AccessRole::Slider, name)
                .value(shown.clone())
                .numeric_range(f64::from(value), f64::from(self.min), f64::from(self.max))
                .disabled(self.disabled),
        );
        node = match self.on_drag {
            Some(act) => {
                let step = if self.steps == 0 {
                    0.01
                } else {
                    1.0 / self.steps as f32
                };
                let spec = AdjustSpec {
                    ratio,
                    step,
                    page: step.max(0.1),
                    rtl: false,
                };
                arena.bind_adjust(act, spec);
                node.cursor(CursorStyle::Grab).on_drag(Action::from_id(act))
            }
            None => node.opacity(0.5),
        };
        let mut middle = node.build(arena);
        if !self.marks.is_empty() {
            let words = self.printed(arena, theme);
            middle = div().row().gap(4.0).children([words, middle]).build(arena);
        }
        let mut parts = vec![middle];
        let s = resolve_hardware_style(theme, self.style);
        if !self.label.is_empty() {
            let size = theme.type_scale.small;
            parts.push(text_medium(arena, &*self.label, s.text, size));
        }
        if self.readout {
            let (color, size) = (theme.colors.text, theme.type_scale.body);
            parts.push(text_semibold(arena, shown, color, size));
        }
        div()
            .col()
            .shrink_0()
            .items_center()
            .gap(theme.space.xs)
            .children(parts)
            .build(arena)
    }

    /// Height of the cap.
    fn cap(&self) -> f32 {
        (self.length * 0.24).clamp(26.0, 60.0)
    }

    /// Width and height of all of it, with half a cap past each end.
    fn room(&self) -> (f32, f32) {
        (self.cap() * 1.5, self.length + self.cap() * 1.3)
    }

    /// Where the cap stands, `0.0` at the bottom. It gives a little past its ends.
    fn position(&self, arena: &mut UiArena, key: u64, ratio: f32) -> f32 {
        let hand = self.on_drag.and_then(|act| {
            let spec = TurnSpec {
                ratio,
                sweep: std::f32::consts::PI,
                steps: self.steps,
                endless: false,
                slide: true,
            };
            arena.bind_track(act, spec, (0.0, self.length))
        });
        let limit = self.cap() * 0.12;
        let to = match hand {
            Some(raw) if self.steps > 0 => {
                // Leans a little towards the hand and jumps half way.
                let steps = self.steps as f32;
                let on = (raw.clamp(0.0, 1.0) * steps).round() / steps;
                elastic(on + (raw - on) * 0.18, 0.0, 1.0, self.length, limit)
            }
            Some(raw) => elastic(raw, 0.0, 1.0, self.length, limit),
            None => ratio,
        };
        if arena.reduced_motion {
            return to;
        }
        let spring = if hand.is_some() {
            tuned(0.1, 1.0)
        } else {
            tuned(0.28, 0.85)
        };
        arena.animate_spring_with(key ^ 0xF1, to, spring)
    }

    fn paint(&self, arena: &mut UiArena, theme: &EayTheme, at: f32) -> Vec<NodeId> {
        let s = resolve_hardware_style(theme, self.style);
        let m = s.metal(self.finish);
        let dark = theme.is_dark();
        let ((w, h), cap) = (self.room(), self.cap());
        let (x, first) = (w * 0.5, cap * 0.65);
        let y = |ratio: f32| first + self.length * (1.0 - ratio);
        let slot = cap * 0.15;
        let hole = [x - slot * 0.5, first, slot, self.length];
        let mut out = Vec::with_capacity(32);

        let ticks = if self.steps == 0 {
            10
        } else {
            self.steps.min(60)
        };
        out.push(
            Canvas::new(w, h)
                .paint(|c| {
                    for i in 0..=ticks {
                        let y = y(i as f32 / ticks as f32);
                        let long = i == 0 || i == ticks || (ticks % 2 == 0 && i == ticks / 2);
                        let (from, to) = (0.32, if long { 0.62 } else { 0.5 });
                        let ink = s.mark.with_alpha(if long { 0.8 } else { 0.42 });
                        for side in [-1.0, 1.0] {
                            let x = |by: f32| x + side * by * cap;
                            c.line((x(from), y), (x(to), y), 1.0, ink);
                        }
                    }
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
        out.push(
            rect(grow(hole, 1.0), slot)
                .bg(HOLE)
                .shadow_inset(0.0, 1.0, 3.0, 0.0, BLACK.with_alpha(0.9))
                .box_shadow(BoxShadow::new(
                    0.0,
                    1.0,
                    0.0,
                    0.0,
                    WHITE.with_alpha(if dark { 0.12 } else { 0.7 }),
                ))
                .build(arena),
        );
        let cy = y(at);
        if self.lamp && !self.disabled {
            let lit = (first + self.length - cy).max(0.0);
            let line = [x - slot * 0.22, cy, slot * 0.44, lit];
            out.push(
                rect(line, slot * 0.22)
                    .bg(s.glow)
                    .box_shadow(BoxShadow::new(
                        0.0,
                        0.0,
                        slot * 1.1,
                        0.0,
                        s.glow.with_alpha(0.55),
                    ))
                    .build(arena),
            );
        }

        // You look at the desk from the front, so the cap leans up from its foot.
        let (cw, up) = (cap * 0.74, cap * 0.2);
        let foot = [x - cw * 0.5, cy - cap * 0.5, cw, cap];
        let top = [
            foot[0] + cap * 0.05,
            foot[1] + cap * 0.09 - up,
            cw - cap * 0.1,
            cap * 0.82,
        ];
        let r = cap * 0.09;
        let block = Block {
            foot: (foot, r),
            top: (top, r),
        };
        block.shadow(arena, up * 1.3, if dark { 0.6 } else { 0.34 }, &mut out);
        block.sides(arena, &m, &mut out);
        out.push(rect(top, r).bg(m.at(1.0).lerp(WHITE, 0.15)).build(arena));
        // Both halves slope down to the line in the middle, where the finger lies.
        let slopes = [0.95, 0.66, 0.34, 0.5, 0.8].map(|lit| m.at(lit));
        out.push(
            rect(grow(top, -(cap * 0.02).max(0.7)), r * 0.8)
                .bg_gradient(Gradient::linear_stops(180.0, &slopes))
                .build(arena),
        );
        let ink = if self.lamp && !self.disabled {
            s.glow
        } else if is_dark(m.mid) {
            WHITE.with_alpha(0.9)
        } else {
            BLACK.with_alpha(0.7)
        };
        out.push(
            Canvas::new(w, h)
                .paint(|c| {
                    let (left, right) = (top[0] + cap * 0.06, top[0] + top[2] - cap * 0.06);
                    let middle = top[1] + top[3] * 0.5;
                    for k in 1..=3 {
                        for side in [-1.0, 1.0] {
                            let y = middle + side * (cap * 0.06 + cap * 0.075 * k as f32);
                            c.line((left, y), (right, y), 1.0, BLACK.with_alpha(0.3));
                            let y = y + 1.0;
                            c.line((left, y), (right, y), 1.0, WHITE.with_alpha(0.16));
                        }
                    }
                    let thick = (cap * 0.055).max(1.5);
                    let ends = ((top[0], middle), (top[0] + top[2], middle));
                    c.line(ends.0, ends.1, thick, ink);
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
        out
    }

    /// The words next to it, each level with its place.
    fn printed(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_hardware_style(theme, self.style);
        let size = theme.type_scale.caption;
        let last = (self.marks.len() - 1).max(1) as f32;
        let (_, h) = self.room();
        // Lines of the same height, so that the longest word gives the width.
        let line = size * 1.4;
        let mut kids = Vec::with_capacity(self.marks.len() * 2);
        let gap = (self.length - line * last) / last;
        for (i, word) in self.marks.iter().rev().enumerate() {
            if i > 0 {
                kids.push(div().h(gap.max(0.0)).build(arena));
            }
            let word = text(arena, &**word, s.mark, size);
            kids.push(
                div()
                    .row()
                    .h(line)
                    .items_center()
                    .justify_end()
                    .child(word)
                    .build(arena),
            );
        }
        div()
            .col()
            .h(h)
            .pt(self.cap() * 0.65 - line * 0.5)
            .items_end()
            .children(kids)
            .build(arena)
    }
}
