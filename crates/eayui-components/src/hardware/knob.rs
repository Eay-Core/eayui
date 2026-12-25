//! [`HardwareKnob`]: a knob with a height that is turned round its middle and clicks into steps.

use super::knob_draw::{Dial, paint_scale, paint_top, paint_wall};
use super::{HardwareStyle, Material, held, resolve_hardware_style, view};
use crate::device_mockup::{DeviceFinish, DeviceTilt};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, AdjustSpec, CursorStyle, EayTheme, NodeId, Spring,
    TurnSpec, UiArena, div, rubber_band, text_medium, text_semibold,
};
use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Shape of a [`HardwareKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KnobKind {
    /// Turned metal with a knurled wall and a brushed top.
    #[default]
    Machined,
    /// Matte plastic with a dished top and a dot.
    Soft,
    /// A tall fluted barrel on a wide skirt, as on old amplifiers.
    Skirted,
    /// A pointed bar on a round base, as on a stove or a tube tester.
    Pointer,
    /// Black glass that shows the value, with a ring of light around it.
    Halo,
    /// A low wide wheel with a dip for the finger.
    Jog,
}

impl KnobKind {
    /// All kinds in display order.
    pub const ALL: [Self; 6] = [
        Self::Machined,
        Self::Soft,
        Self::Skirted,
        Self::Pointer,
        Self::Halo,
        Self::Jog,
    ];

    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Machined => "Machined",
            Self::Soft => "Soft",
            Self::Skirted => "Skirted",
            Self::Pointer => "Pointer",
            Self::Halo => "Halo",
            Self::Jog => "Jog",
        }
    }
}

/// What is printed around a [`HardwareKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KnobScale {
    /// Nothing.
    None,
    /// A line for every step.
    #[default]
    Ticks,
    /// A lamp for every step, lit up to the value.
    Lamps,
}

/// A knob modelled like the real thing. Drag around it to turn it: with [`Self::steps`] it
/// holds on to each step and snaps over to the next, and at its ends it gives a little.
///
/// Without an action it keeps its own value. With [`Self::on_drag`] the app gets the position
/// `0.0..=1.0` as `ratio_x` in `EayApp::on_drag`.
#[derive(Debug, Clone)]
pub struct HardwareKnob<'a> {
    value: f32,
    min: f32,
    max: f32,
    kind: KnobKind,
    finish: DeviceFinish,
    size: f32,
    height: f32,
    steps: u32,
    sweep: f32,
    endless: bool,
    slide: bool,
    scale: KnobScale,
    marks: Vec<Cow<'a, str>>,
    label: Cow<'a, str>,
    unit: Cow<'a, str>,
    precision: usize,
    readout: bool,
    tilt: DeviceTilt,
    disabled: bool,
    on_drag: Option<ActionId>,
    style: HardwareStyle,
}

impl<'a> HardwareKnob<'a> {
    /// Creates a knob at `value` in the range `0.0..=100.0`.
    #[must_use]
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            kind: KnobKind::default(),
            finish: DeviceFinish::default(),
            size: 88.0,
            height: 1.0,
            steps: 0,
            sweep: 270.0,
            endless: false,
            slide: false,
            scale: KnobScale::default(),
            marks: Vec::new(),
            label: Cow::Borrowed(""),
            unit: Cow::Borrowed(""),
            precision: 0,
            readout: false,
            tilt: DeviceTilt::default(),
            disabled: false,
            on_drag: None,
            style: HardwareStyle::default(),
        }
    }

    /// Sets the values at the two ends.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = if max > min { max } else { min + 1.0 };
        self
    }

    /// Sets the shape.
    #[must_use]
    pub fn kind(mut self, kind: KnobKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the metal of its metal parts.
    #[must_use]
    pub fn finish(mut self, finish: DeviceFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Sets the diameter in logical pixels. Ticks and marks come on top of it.
    #[must_use]
    pub fn size(mut self, diameter: f32) -> Self {
        self.size = diameter.clamp(24.0, 480.0);
        self
    }

    /// Makes it lower or taller than its kind normally is (`1.0`).
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.clamp(0.1, 2.0);
        self
    }

    /// Sets how many steps it clicks through from one end to the other; `0` turns smoothly.
    #[must_use]
    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = steps;
        self
    }

    /// Sets the angle between its ends in degrees (default `270`).
    #[must_use]
    pub fn sweep(mut self, degrees: f32) -> Self {
        self.sweep = degrees.clamp(30.0, 340.0);
        self
    }

    /// Takes the ends away: after the highest value comes the lowest.
    #[must_use]
    pub fn endless(mut self, endless: bool) -> Self {
        self.endless = endless;
        self
    }

    /// Turns by dragging up or to the right instead of around the knob, as audio software does.
    #[must_use]
    pub fn slide(mut self, slide: bool) -> Self {
        self.slide = slide;
        self
    }

    /// Sets what is printed around it.
    #[must_use]
    pub fn scale(mut self, scale: KnobScale) -> Self {
        self.scale = scale;
        self
    }

    /// Prints words or numbers around it, spread evenly from one end to the other.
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

    /// Shows the value under it. [`KnobKind::Halo`] always shows it on its face.
    #[must_use]
    pub fn readout(mut self, readout: bool) -> Self {
        self.readout = readout;
        self
    }

    /// Sets the side it is seen from.
    #[must_use]
    pub fn tilt(mut self, tilt: DeviceTilt) -> Self {
        self.tilt = tilt;
        self
    }

    /// Fades it and stops it from turning.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sends the position `0.0..=1.0` to `EayApp::on_drag` as `ratio_x` while it turns.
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

    /// Emits the knob into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let span = self.max - self.min;
        let mut ratio = ((self.value - self.min) / span).clamp(0.0, 1.0);
        if ratio.is_nan() {
            ratio = 0.0;
        }
        let seed = (
            "hardware-knob",
            &*self.label,
            self.kind.label(),
            self.min.to_bits(),
            self.max.to_bits(),
        );
        if self.disabled {
            self.on_drag = None;
        } else if crate::auto::is_auto(self.on_drag) {
            self.on_drag = Some(crate::auto::ratio(arena, &mut ratio, seed));
        }
        let key = self.on_drag.unwrap_or_else(|| {
            let mut h = DefaultHasher::new();
            seed.hash(&mut h);
            h.finish()
        }) ^ 0x4A0B_0000_0000_0000;

        let turned = self.position(arena, key, ratio);
        let sweep = if self.endless {
            TAU
        } else {
            self.sweep.to_radians()
        };
        let first = if self.endless {
            -FRAC_PI_2
        } else {
            -FRAC_PI_2 - sweep * 0.5
        };

        let s = resolve_hardware_style(theme, self.style);
        let r = self.size * 0.5;
        let tall = match self.kind {
            KnobKind::Machined => 0.34,
            KnobKind::Soft => 0.3,
            KnobKind::Skirted => 0.5,
            KnobKind::Pointer => 0.42,
            KnobKind::Halo => 0.24,
            KnobKind::Jog => 0.16,
        };
        // The hand circles around a knob. Leaning after it would make the whole knob sway.
        let turning = self.on_drag.is_some() && arena.active_action == self.on_drag;
        let (vx, vy) = view(arena, key, self.tilt, self.on_drag, turning);
        let pressed = held(arena, key, self.on_drag);
        let h = self.size * tall * self.height * (1.0 - 0.08 * pressed);
        // Room for what is printed around it.
        let ring = if !self.marks.is_empty() {
            0.62
        } else if self.scale != KnobScale::None || self.kind == KnobKind::Halo {
            0.3
        } else {
            0.18
        };
        let room = r + r * ring;
        // A tall knob may be drawn past that.
        let half = room.max(r + self.size * tall * self.height * 0.92);
        let metal = s.metal(self.finish);
        let body = match self.kind {
            KnobKind::Machined | KnobKind::Halo | KnobKind::Jog => metal,
            _ => Material::painted(s.plastic),
        };
        let dial = Dial {
            kind: self.kind,
            c: half,
            r,
            rise: (vx * h, vy * h),
            angle: first + turned * sweep,
            body,
            metal,
            glow: s.glow,
            dark: theme.is_dark(),
        };

        let mut layers = paint_scale(
            arena,
            theme,
            &dial,
            &s,
            super::knob_draw::Print {
                scale: self.scale,
                marks: &self.marks,
                steps: self.steps,
                first,
                sweep,
                endless: self.endless,
                ratio: turned,
            },
        );
        let falls = (
            half + r * 0.12 - vx * h * 0.7,
            half + r * 0.16 - vy * h * 0.7,
        );
        let alpha = if dial.dark { 0.85 } else { 0.5 };
        layers.push(super::shadow(falls, r * 1.36, alpha).build(arena));
        layers.push(
            super::disc((half, half + r * 0.04), r * 0.97)
                .bg(metal.deep)
                .box_shadow(eayui_core::BoxShadow::new(
                    0.0,
                    r * 0.03,
                    r * 0.08,
                    r * 0.02,
                    super::BLACK.with_alpha(0.5),
                ))
                .build(arena),
        );
        paint_wall(arena, &dial, &mut layers);
        paint_top(arena, &dial, &mut layers);

        let value = self.min + ratio * span;
        let shown = format!("{value:.*}{}", self.precision, self.unit);
        if self.kind == KnobKind::Halo {
            let (tx, ty) = dial.top();
            let digits = text_semibold(arena, &*shown, super::WHITE, r * 0.4);
            layers.push(
                super::disc((tx, ty), r * 0.8)
                    .row()
                    .items_center()
                    .justify_center()
                    .child(digits)
                    .build(arena),
            );
        }

        let drawing = div()
            .absolute()
            .inset(Some(room - half), None, None, Some(room - half))
            .w(half * 2.0)
            .h(half * 2.0)
            .children(layers)
            .build(arena);
        let name = if self.label.is_empty() {
            "Knob"
        } else {
            &self.label
        };
        let mut node = div()
            .w(room * 2.0)
            .h(room * 2.0)
            .shrink_0()
            .track_bounds(key)
            .child(drawing)
            .accessible(
                Accessible::new(AccessRole::Slider, name)
                    .value(shown.clone())
                    .numeric_range(f64::from(value), f64::from(self.min), f64::from(self.max))
                    .disabled(self.disabled),
            );
        if let Some(act) = self.on_drag {
            let step = if self.steps == 0 {
                0.01
            } else {
                1.0 / self.steps as f32
            };
            arena.bind_adjust(
                act,
                AdjustSpec {
                    ratio,
                    step,
                    page: step.max(0.1),
                    rtl: false,
                },
            );
            node = node.cursor(CursorStyle::Grab).on_drag(Action::from_id(act));
        } else {
            node = node.opacity(0.5);
        }

        let mut parts = vec![node.build(arena)];
        if !self.label.is_empty() {
            let size = theme.type_scale.small;
            parts.push(text_medium(arena, &*self.label, s.text, size));
        }
        if self.readout && self.kind != KnobKind::Halo {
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

    /// Where the knob stands now: what the hand does, felt through steps, ends and weight.
    /// An endless knob counts its turns, so it never spins back.
    fn position(&self, arena: &mut UiArena, key: u64, ratio: f32) -> f32 {
        let hand = self.on_drag.and_then(|act| {
            arena.bind_turn(
                act,
                TurnSpec {
                    ratio,
                    sweep: self.sweep.to_radians(),
                    steps: self.steps,
                    endless: self.endless,
                    slide: self.slide,
                },
            )
        });
        let mut to = match hand {
            Some(raw) => felt(raw, self.steps, self.endless),
            None => ratio,
        };
        let key = key ^ 0xB4;
        if self.endless
            && let Some(now) = arena.spring_values.get(&key)
        {
            to += (now.0 - to).round();
        }
        if arena.reduced_motion {
            return to;
        }
        let spring = match (hand, self.steps) {
            // Falls into the next step with a small knock.
            (Some(_), 1..) => Spring::new(1500.0, 56.0),
            (Some(_), 0) => Spring::new(1100.0, 60.0),
            _ => Spring::new(420.0, 24.0),
        };
        arena.animate_spring_with(key, to, spring)
    }
}

/// Where a knob held at `raw` stands. Between two steps it leans only a little towards the
/// hand, so that it jumps half way; past an end it gives like rubber.
fn felt(raw: f32, steps: u32, endless: bool) -> f32 {
    let inside = if endless { raw } else { raw.clamp(0.0, 1.0) };
    let on = if steps == 0 {
        inside
    } else {
        let at = inside * steps as f32;
        let step = at.round();
        (step + (at - step) * 0.3) / steps as f32
    };
    on + rubber_band(raw - inside, 0.045)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_holds_until_the_hand_is_half_way() {
        assert!((felt(0.24, 4, false) - 0.25).abs() < 0.01);
        assert!(felt(0.36, 4, false) < 0.29);
        assert!(felt(0.39, 4, false) > 0.46);
        assert_eq!(felt(0.36, 0, false), 0.36);
    }

    #[test]
    fn an_end_gives_a_little_and_an_endless_knob_has_none() {
        assert!(felt(1.5, 0, false) > 1.0 && felt(1.5, 0, false) < 1.05);
        assert_eq!(felt(2.5, 10, true), 2.5);
    }

    #[test]
    fn every_kind_builds_and_keeps_its_own_value() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        for kind in KnobKind::ALL {
            for scale in [KnobScale::None, KnobScale::Ticks, KnobScale::Lamps] {
                let knob = HardwareKnob::new(f32::NAN).kind(kind).scale(scale);
                let id = knob.marks(["Off", "On"]).build(&mut arena, &theme);
                let dial = arena.nodes[id].children[0];
                assert!(arena.nodes[dial].on_drag.is_some());
            }
        }
        let off = HardwareKnob::new(5.0)
            .disabled(true)
            .build(&mut arena, &theme);
        let dial = arena.nodes[off].children[0];
        assert!(arena.nodes[dial].on_drag.is_none());
    }
}
