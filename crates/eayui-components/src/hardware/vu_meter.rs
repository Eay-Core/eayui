//! [`VuMeter`]: how loud it is, on a dial with a needle or on a ladder of lamps.

use super::block::{AWAY, grow, rect};
use super::{BLACK, HardwareStyle, INK, Material, WHITE, resolve_hardware_style};
use crate::device_mockup::rgb;
use crate::thumb::tuned;
use eayui_core::{
    AccessRole, Accessible, BoxShadow, Canvas, EayTheme, Gradient, NodeId, Rgba, UiArena, div,
    text_medium, text_no_wrap, text_semibold,
};
use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Half the angle that the needle swings through, in radians.
const SWING: f32 = 0.82;

/// What a [`VuMeter`] shows the level with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VuKind {
    /// A needle over a lit paper dial.
    #[default]
    Needle,
    /// Lamps on top of each other: green, amber and red.
    Ladder,
}

impl VuKind {
    /// Both kinds in display order.
    pub const ALL: [Self; 2] = [Self::Needle, Self::Ladder];

    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Needle => "Needle",
            Self::Ladder => "Ladder",
        }
    }
}

/// A level meter. Give it the level of this moment in every frame; the needle has a weight, so
/// it swings after the sound as a real one does.
#[derive(Debug, Clone)]
pub struct VuMeter<'a> {
    level: f32,
    kind: VuKind,
    size: f32,
    peak: f32,
    lit: bool,
    marks: Vec<Cow<'a, str>>,
    label: Cow<'a, str>,
    style: HardwareStyle,
}

impl<'a> VuMeter<'a> {
    /// Creates a meter at `level`, `0.0..=1.0`.
    #[must_use]
    pub fn new(level: f32) -> Self {
        let marks = ["20", "10", "7", "5", "3", "0", "+3"];
        Self {
            level: if level.is_nan() {
                0.0
            } else {
                level.clamp(0.0, 1.0)
            },
            kind: VuKind::default(),
            size: 190.0,
            peak: 0.78,
            lit: true,
            marks: marks.map(Cow::Borrowed).into(),
            label: Cow::Borrowed("VU"),
            style: HardwareStyle::default(),
        }
    }

    /// Sets what it shows the level with.
    #[must_use]
    pub fn kind(mut self, kind: VuKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the width of a dial or the height of a ladder, in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(48.0, 640.0);
        self
    }

    /// Sets the level where the red part starts (default `0.78`).
    #[must_use]
    pub fn peak(mut self, peak: f32) -> Self {
        self.peak = peak.clamp(0.0, 1.0);
        self
    }

    /// Switches the light behind the dial, and all lamps, on (default) or off.
    #[must_use]
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Prints words or numbers on the dial, spread evenly over the swing.
    #[must_use]
    pub fn marks(mut self, marks: impl IntoIterator<Item = impl Into<Cow<'a, str>>>) -> Self {
        self.marks = marks.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the word on the dial or under the ladder, such as `"L"` (default `"VU"`).
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Overrides its colours: `body` paints the frame, `glow` is the light behind the dial and
    /// the colour of the lower lamps.
    #[must_use]
    pub fn style(mut self, style: HardwareStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the meter into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = crate::auto::key(arena, ("vu-meter", &*self.label));
        // A real one takes a third of a second to the mark and passes it a little.
        let spring = match self.kind {
            VuKind::Needle => tuned(0.42, 0.78),
            VuKind::Ladder => tuned(0.14, 1.0),
        };
        let at = arena.animate_spring_with(key ^ 0xD1, self.level, spring);
        let level = f64::from((self.level * 100.0).round());
        let info = Accessible::new(AccessRole::Progress, &*self.label)
            .value(format!("{level}%"))
            .numeric_range(level, 0.0, 100.0);
        match self.kind {
            VuKind::Needle => self.dial(arena, at, info),
            VuKind::Ladder => self.ladder(arena, theme, at, info),
        }
    }

    fn dial(&self, arena: &mut UiArena, at: f32, info: Accessible) -> NodeId {
        let (w, h) = (self.size, self.size * 0.66);
        let frame = self.style.body.map_or(INK, Material::painted);
        let window = grow([0.0, 0.0, w, h], -w * 0.055);
        let [x, y, ww, wh] = window;
        // The needle turns on a pin below the window.
        let pin = (w * 0.5, y + wh * 1.12);
        let reach = wh * 0.9;
        let to = |ratio: f32, r: f32| {
            let a = -FRAC_PI_2 + (ratio * 2.0 - 1.0) * SWING;
            (pin.0 + a.cos() * r, pin.1 + a.sin() * r)
        };
        let paper = rgb(247, 236, 206);
        let warm = self.style.glow.unwrap_or(rgb(255, 196, 110));
        let (bright, dim) = if self.lit {
            (paper.lerp(WHITE, 0.35), paper.lerp(warm, 0.62))
        } else {
            (paper.lerp(BLACK, 0.42), paper.lerp(BLACK, 0.6))
        };
        let ink = rgb(36, 30, 26);
        let red = rgb(200, 44, 34);
        let mut kids = vec![
            rect([0.0, 0.0, w, h], w * 0.045)
                .bg_gradient(Gradient::linear_3(AWAY, frame.light, frame.mid, frame.deep))
                .box_shadow(BoxShadow::new(
                    0.0,
                    w * 0.02,
                    w * 0.07,
                    -w * 0.01,
                    BLACK.with_alpha(0.45),
                ))
                .build(arena),
            rect(grow([0.0, 0.0, w, h], -1.2), w * 0.042)
                .bg_gradient(Gradient::linear(AWAY, frame.mid, frame.dark))
                .build(arena),
            rect(window, w * 0.02)
                .bg_gradient(Gradient::radial_at([0.5, 0.95], 0.95, bright, dim))
                .shadow_inset(0.0, w * 0.02, w * 0.05, 0.0, BLACK.with_alpha(0.5))
                .build(arena),
        ];
        kids.push(
            Canvas::new(w, h)
                .paint(|c| {
                    let angle = |ratio: f32| -FRAC_PI_2 + (ratio * 2.0 - 1.0) * SWING;
                    let r = reach * 0.88;
                    let thin = w * 0.006;
                    c.arc(pin, r, r - thin, angle(0.0), angle(self.peak), ink);
                    let wide = w * 0.022;
                    c.arc(pin, r, r - wide, angle(self.peak), angle(1.0), red);
                    let last = self.marks.len().max(2) - 1;
                    for i in 0..=last * 4 {
                        let ratio = i as f32 / (last * 4) as f32;
                        let long = i % 4 == 0;
                        let color = if ratio >= self.peak { red } else { ink };
                        let out = r + reach * if long { 0.075 } else { 0.04 };
                        let thick = w * if long { 0.009 } else { 0.005 };
                        c.line(to(ratio, r), to(ratio, out), thick.max(1.0), color);
                    }
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
        // Everything printed goes under the needle, which is painted a layer higher.
        let size = w * 0.052;
        let last = (self.marks.len().max(2) - 1) as f32;
        for (i, word) in self.marks.iter().enumerate() {
            let ratio = i as f32 / last;
            let (cx, cy) = to(ratio, reach * 1.04);
            let color = if ratio >= self.peak { red } else { ink };
            let word = text_semibold(arena, &**word, color, size);
            kids.push(centred(arena, (cx, cy), size * 3.0, word));
        }
        if !self.label.is_empty() {
            let word = text_semibold(arena, &*self.label, ink, w * 0.075);
            kids.push(centred(arena, (w * 0.5, y + wh * 0.66), ww * 0.8, word));
        }
        let shown = at.clamp(-0.04, 1.05);
        let over = self.lit && self.level >= self.peak;
        let needle = Canvas::new(w, h).paint(|c| {
            let down = |p: (f32, f32)| (p.0 + w * 0.012, p.1 + w * 0.016);
            let (from, tip) = (to(shown, wh * 0.14), to(shown, reach));
            c.line(down(from), down(tip), w * 0.009, BLACK.with_alpha(0.2));
            c.line(from, tip, (w * 0.0085).max(1.2), rgb(20, 18, 18));
            // A lamp for what is too loud.
            let lamp = (x + ww - w * 0.06, y + wh - w * 0.06);
            let color = if over {
                rgb(255, 70, 48)
            } else {
                rgb(96, 34, 28)
            };
            if over {
                c.arc(lamp, w * 0.045, 0.0, 0.0, TAU, color.with_alpha(0.28));
            }
            c.arc(lamp, w * 0.024, 0.0, 0.0, TAU, rgb(40, 34, 30));
            c.arc(lamp, w * 0.018, 0.0, 0.0, TAU, color);
        });
        let needle = needle
            .style(|d| d.absolute().inset(Some(-y), None, None, Some(-x)))
            .build(arena);
        // The hood over the pin, and the glass over it all.
        let hood = rect([ww * 0.36, wh * 0.88, ww * 0.28, wh * 0.4], w * 0.04)
            .bg_gradient(Gradient::linear(180.0, frame.mid, frame.deep))
            .build(arena);
        let clear = WHITE.with_alpha(0.0);
        let sheen = [WHITE.with_alpha(0.26), WHITE.with_alpha(0.05), clear, clear];
        let glass = rect([0.0, 0.0, ww, wh], w * 0.02)
            .bg_gradient(Gradient::linear_stops(155.0, &sheen))
            .build(arena);
        kids.push(
            rect(window, w * 0.02)
                .clip()
                .z_index(1)
                .children([needle, hood, glass])
                .build(arena),
        );
        div()
            .w(w)
            .h(h)
            .shrink_0()
            .children(kids)
            .accessible(info)
            .build(arena)
    }

    fn ladder(&self, arena: &mut UiArena, theme: &EayTheme, at: f32, info: Accessible) -> NodeId {
        const LAMPS: usize = 14;
        let s = resolve_hardware_style(theme, self.style);
        let frame = self.style.body.map_or(INK, Material::painted);
        let h = self.size;
        let pitch = h / (LAMPS as f32 + 0.6);
        let w = pitch * 2.6;
        let green = self.style.glow.unwrap_or(rgb(72, 214, 122));
        let color = |ratio: f32| match ratio {
            r if r >= self.peak => rgb(255, 72, 56),
            r if r >= self.peak - 0.18 => rgb(255, 190, 56),
            _ => green,
        };
        let mut kids = vec![
            rect([0.0, 0.0, w, h], pitch * 0.4)
                .bg_gradient(Gradient::linear(AWAY, frame.mid, frame.deep))
                .border(1.0, frame.light.with_alpha(0.5))
                .shadow_inset(0.0, 1.0, 3.0, 0.0, BLACK.with_alpha(0.7))
                .build(arena),
        ];
        for i in 0..LAMPS {
            let ratio = i as f32 / LAMPS as f32;
            // The top one fades in, so the ladder does not flicker.
            let on: Rgba = color(ratio);
            let lit = ((at - ratio) * LAMPS as f32).clamp(0.0, 1.0);
            let lit = if self.lit { lit } else { 0.0 };
            let y = h - pitch * (i as f32 + 1.18);
            let lamp = [w * 0.2, y, w * 0.6, pitch * 0.66];
            let mut lamp = rect(lamp, pitch * 0.16).bg(on.lerp(BLACK, 0.78).lerp(on, lit));
            if lit > 0.02 {
                let glow = on.with_alpha(0.5 * lit);
                lamp = lamp.box_shadow(BoxShadow::new(0.0, 0.0, pitch * 0.7, 0.0, glow));
            }
            kids.push(lamp.build(arena));
        }
        let ladder = div()
            .w(w)
            .h(h)
            .shrink_0()
            .children(kids)
            .accessible(info)
            .build(arena);
        if self.label.is_empty() {
            return ladder;
        }
        let label = text_medium(arena, &*self.label, s.text, theme.type_scale.small);
        div()
            .col()
            .shrink_0()
            .items_center()
            .gap(theme.space.xs)
            .children([ladder, label])
            .build(arena)
    }
}

/// `node` in the middle of a box `wide` around `(x, y)`.
fn centred(arena: &mut UiArena, (x, y): (f32, f32), wide: f32, node: NodeId) -> NodeId {
    let node = text_no_wrap(arena, node);
    rect([x - wide * 0.5, y - wide * 0.5, wide, wide], 0.0)
        .row()
        .items_center()
        .justify_center()
        .child(node)
        .build(arena)
}
