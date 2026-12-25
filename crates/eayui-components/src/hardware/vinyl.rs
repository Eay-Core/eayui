//! [`VinylRecord`]: a record that spins under a tone arm.

use super::vinyl_draw::Look;
use super::{BLACK, Material, disc};
use crate::device_mockup::{DeviceFinish, rgb};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, AdjustSpec, BoxShadow, Canvas, CursorStyle, EayTheme,
    Gradient, NodeId, Rgba, Spring, TurnSpec, UiArena, div,
};
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Degrees of the tone arm on its rest, on the first groove and on the last one.
/// `90` points straight down.
const REST: f32 = 97.0;
const FIRST: f32 = 107.5;
const LAST: f32 = 129.0;
/// Turns by hand from the first groove to the last one.
const TURNS: f32 = 8.0;

/// What a [`VinylRecord`] is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VinylKind {
    /// Black, or any one colour, with a paper label.
    #[default]
    Classic,
    /// A picture disc: the cover fills the whole record.
    Picture,
    /// See-through, tinted.
    Clear,
    /// Splashes in the colour of the label.
    Splatter,
    /// A CD, which has no arm.
    CompactDisc,
}

impl VinylKind {
    /// Every kind, in the order of the docs.
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::Picture,
        Self::Clear,
        Self::Splatter,
        Self::CompactDisc,
    ];

    /// Its name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Picture => "Picture disc",
            Self::Clear => "Clear",
            Self::Splatter => "Splatter",
            Self::CompactDisc => "CD",
        }
    }

    /// Width of the picture given to [`VinylRecord::cover`], as a share of the record.
    #[must_use]
    pub const fn cover_share(self) -> f32 {
        match self {
            Self::Picture | Self::CompactDisc => 1.0,
            _ => 0.36,
        }
    }
}

/// Colour overrides for [`VinylRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VinylStyle {
    /// Colour of the record itself.
    pub record: Option<Rgba>,
    /// Colour of the paper label when there is no cover on it, and of the splashes.
    pub label: Option<Rgba>,
    /// Paint of the deck.
    pub deck: Option<Rgba>,
}

/// Resolved colours for [`VinylRecord`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedVinylStyle {
    /// Colour of the record itself.
    pub record: Rgba,
    /// Colour of the paper label when there is no cover on it, and of the splashes.
    pub label: Rgba,
    /// Paint of the deck.
    pub deck: Rgba,
}

/// Resolves the colours of a [`VinylRecord`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_vinyl_style(theme: &EayTheme, overrides: VinylStyle) -> ResolvedVinylStyle {
    ResolvedVinylStyle {
        record: overrides.record.unwrap_or(rgb(23, 23, 26)),
        label: overrides.label.unwrap_or(theme.colors.chart[0]),
        deck: overrides.deck.unwrap_or(if theme.is_dark() {
            rgb(44, 45, 50)
        } else {
            rgb(232, 232, 236)
        }),
    }
}

/// A record that picks up speed when it plays and runs out when it stops, with a tone arm that
/// lifts, swings over and follows the grooves inwards.
///
/// A tap plays or stops it ([`Self::on_toggle`]) and a drag turns it by hand. With
/// [`Self::on_drag`] turning looks for a place in the song. Without `on_toggle` it keeps track
/// of playing itself.
#[derive(Debug, Clone)]
pub struct VinylRecord<'a> {
    playing: bool,
    progress: f32,
    kind: VinylKind,
    size: f32,
    rpm: f32,
    cover: Option<NodeId>,
    sleeve: Option<NodeId>,
    deck: bool,
    arm: bool,
    finish: DeviceFinish,
    label: Cow<'a, str>,
    on_toggle: Option<ActionId>,
    on_drag: Option<ActionId>,
    style: VinylStyle,
}

impl<'a> VinylRecord<'a> {
    /// Creates a record that spins while `playing`.
    #[must_use]
    pub fn new(playing: bool) -> Self {
        Self {
            playing,
            progress: 0.0,
            kind: VinylKind::default(),
            size: 240.0,
            rpm: 100.0 / 3.0,
            cover: None,
            sleeve: None,
            deck: false,
            arm: true,
            finish: DeviceFinish::Silver,
            label: Cow::Borrowed("Record"),
            on_toggle: None,
            on_drag: None,
            style: VinylStyle::default(),
        }
    }

    /// Sets how much of the song is over, `0.0..=1.0`: where the arm is.
    #[must_use]
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// Sets the diameter of the record in logical pixels. The arm needs a fifth more width.
    #[must_use]
    pub fn size(mut self, diameter: f32) -> Self {
        self.size = diameter.clamp(48.0, 720.0);
        self
    }

    /// Sets the turns a minute (default `33⅓`).
    #[must_use]
    pub fn rpm(mut self, rpm: f32) -> Self {
        self.rpm = rpm.clamp(0.0, 120.0);
        self
    }

    /// Sets what it is made of.
    #[must_use]
    pub fn kind(mut self, kind: VinylKind) -> Self {
        self.kind = kind;
        self
    }

    /// Slides it out of a sleeve with `front` on it while it plays, and back in when it stops.
    /// Make `front` a square of `1.04` times the size. There is no arm or deck then.
    #[must_use]
    pub fn sleeve(mut self, front: NodeId) -> Self {
        self.sleeve = Some(front);
        self
    }

    /// Puts it on a record player, with a lamp that lights up while it plays.
    #[must_use]
    pub fn deck(mut self, deck: bool) -> Self {
        self.deck = deck;
        self
    }

    /// Puts a picture on it, which is cut to a circle and turns with the record. Make it a
    /// square of [`VinylKind::cover_share`] times the size.
    #[must_use]
    pub fn cover(mut self, cover: NodeId) -> Self {
        self.cover = Some(cover);
        self
    }

    /// Shows the tone arm (default `true`).
    #[must_use]
    pub fn arm(mut self, arm: bool) -> Self {
        self.arm = arm;
        self
    }

    /// Sets the metal of the arm.
    #[must_use]
    pub fn finish(mut self, finish: DeviceFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Names the song for screen readers, and tells two records in one place apart.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Sent when it is tapped: play or stop.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Sent while a hand turns it. `EayApp::on_drag` gets the new [`Self::progress`] as
    /// `ratio_x`; eight turns go through the whole song.
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: VinylStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the record into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.progress = if self.progress.is_nan() {
            0.0
        } else {
            self.progress.clamp(0.0, 1.0)
        };
        let seed = ("vinyl-record", &*self.label);
        crate::auto::bool_opt(arena, &mut self.on_toggle, &mut self.playing, seed);
        let seeks = self.on_drag.filter(|&a| a != eayui_core::AUTO_ACTION);
        let turn = seeks.unwrap_or_else(|| {
            // Nobody listens, but it still turns under a hand.
            crate::auto::ratio(arena, &mut 0.0, ("vinyl-turn", &*self.label))
        });
        let mut h = DefaultHasher::new();
        (seed, self.on_toggle, turn).hash(&mut h);
        let key = h.finish();

        let s = self.size;
        let on_deck = self.deck && self.sleeve.is_none();
        self.arm &= self.sleeve.is_none() && self.kind != VinylKind::CompactDisc;
        let wide = if self.arm { s * 1.22 } else { s };
        let colors = resolve_vinyl_style(theme, self.style);
        let look = Look {
            s,
            kind: self.kind,
            record: self.style.record.unwrap_or(match self.kind {
                VinylKind::Clear => theme.colors.chart[1],
                _ => colors.record,
            }),
            label: colors.label,
            angle: self.angle(arena, key, turn),
            dark: theme.is_dark(),
        };

        // Width and height of everything, and where the record lies in it.
        let (w, h, x, y) = if self.sleeve.is_some() {
            let to = if self.playing { 0.5 } else { 0.08 };
            let out = arena.animate_spring_with(key ^ 0xC6, to, Spring::new(70.0, 14.0));
            (s * 1.56, s * 1.04, s * (0.02 + out), s * 0.02)
        } else if on_deck {
            let pad = s * 0.1;
            (wide + pad * 2.0, s + pad * 2.0, pad, pad)
        } else {
            (wide, s, 0.0, 0.0)
        };
        let mut kids = Vec::with_capacity(4);
        if on_deck {
            kids.push(look.deck(arena, (w, h), (x, y), colors.deck, self.playing));
        }
        kids.push(self.record(arena, &look, turn, seeks, (x, y)));
        if let Some(front) = self.sleeve {
            kids.push(look.sleeve(arena, front));
        }
        if self.arm {
            let arm = self.paint_arm(arena, key, wide);
            kids.push(
                div()
                    .absolute()
                    .inset(Some(y), None, None, Some(x))
                    .w(wide)
                    .h(s)
                    .child(arm)
                    .build(arena),
            );
        }
        if let Some(act) = self.on_toggle {
            // The arm and the sleeve can be tapped too. The keyboard gets there by the record.
            let (left, wide) = if self.sleeve.is_some() {
                (0.0, s * 1.04)
            } else {
                (x + s, wide - s)
            };
            let area = div()
                .absolute()
                .inset(Some(y), None, None, Some(left))
                .w(wide)
                .h(s)
                .on_click(Action::from_id(act))
                .tab_stop(false)
                .accessible(self.button());
            kids.push(area.build(arena));
        }
        div().w(w).h(h).shrink_0().children(kids).build(arena)
    }

    fn button(&self) -> Accessible {
        let verb = if self.playing { "Stop" } else { "Play" };
        Accessible::new(AccessRole::Button, format!("{verb} {}", self.label))
    }

    /// The part that turns: a click plays or stops it, a drag turns it.
    fn record(
        &self,
        arena: &mut UiArena,
        look: &Look,
        turn: ActionId,
        seeks: Option<ActionId>,
        (x, y): (f32, f32),
    ) -> NodeId {
        let layers = look.record(arena, self.cover);
        let mut node = div()
            .absolute()
            .inset(Some(y), None, None, Some(x))
            .w(self.size)
            .h(self.size)
            .rounded(self.size * 0.5)
            .cursor(CursorStyle::Grab)
            .on_drag(Action::from_id(turn))
            .children(layers);
        if let Some(act) = self.on_toggle {
            node = node.on_click(Action::from_id(act));
        }
        let info = if let Some(act) = seeks {
            arena.bind_adjust(
                act,
                AdjustSpec {
                    ratio: self.progress,
                    step: 0.02,
                    page: 0.1,
                    rtl: false,
                },
            );
            let now = f64::from((self.progress * 100.0).round());
            let state = if self.playing { "playing" } else { "stopped" };
            Accessible::new(AccessRole::Slider, &*self.label)
                .value(format!("{now}%, {state}"))
                .numeric_range(now, 0.0, 100.0)
        } else {
            self.button()
        };
        node.accessible(info).build(arena)
    }

    /// Degrees the record has turned: by its motor, or by the hand that holds it.
    fn angle(&self, arena: &mut UiArena, key: u64, turn: ActionId) -> f32 {
        let (at, seen, last) = (key ^ 0xC1, key ^ 0xC2, key ^ 0xC3);
        // Without a song to move through there are no ends either.
        let seeks = self.on_drag.is_some();
        let spec = TurnSpec {
            ratio: if seeks { self.progress } else { 0.0 },
            sweep: TURNS * std::f32::consts::TAU,
            steps: 0,
            endless: !seeks,
            slide: false,
        };
        let hand = arena.bind_turn(turn, spec);
        let now = arena.elapsed_secs;
        let step = (now - arena.auto_f32(seen, now)).clamp(0.0, 0.1);
        let mut angle = arena.auto_f32(at, 0.0);
        let to = if self.playing { 1.0 } else { 0.0 };
        let speed = arena.animate_spring_with(key ^ 0xC4, to, Spring::new(14.0, 7.5));
        if let Some(raw) = hand {
            angle +=
                (raw - arena.auto_f32(last, spec.ratio)) * 360.0 * if seeks { TURNS } else { 1.0 };
            arena.set_auto_f32(last, raw);
        } else {
            if !arena.reduced_motion && speed > 0.002 {
                angle += speed * self.rpm * 6.0 * step;
                arena.wants_continuous_frame = true;
            }
            arena.auto_f32(last, spec.ratio);
            arena.set_auto_f32(last, spec.ratio);
        }
        let angle = angle.rem_euclid(360.0);
        arena.set_auto_f32(seen, now);
        arena.set_auto_f32(at, angle);
        angle
    }

    fn paint_arm(&self, arena: &mut UiArena, key: u64, wide: f32) -> NodeId {
        let s = self.size;
        let to = if self.playing {
            FIRST + (LAST - FIRST) * self.progress
        } else {
            REST
        };
        let at = arena.animate_spring_with(key ^ 0xC5, to, Spring::new(46.0, 12.5));
        // It is up while it has a way to go, and comes down on the groove.
        let lift = ((to - at).abs() / 4.0).min(1.0);
        let metal = Material::metal(self.finish);
        let foot = (s * 1.08, s * 0.14);
        let along = |deg: f32, by: f32| {
            let a = deg.to_radians();
            (a.cos() * by * s, a.sin() * by * s)
        };
        let add = |a: (f32, f32), b: (f32, f32)| (a.0 + b.0, a.1 + b.1);
        let tip = add(foot, along(at, 0.62));
        let neck = add(tip, along(at + 24.0, -0.1));
        let back = |by: f32| add(foot, along(at, -by));
        let plate = disc(foot, s * 0.075)
            .bg_gradient(Gradient::linear(150.0, metal.mid, metal.deep))
            .box_shadow(BoxShadow::new(
                0.0,
                s * 0.01,
                s * 0.03,
                0.0,
                BLACK.with_alpha(0.4),
            ))
            .build(arena);
        let hub = disc(foot, s * 0.046)
            .bg_gradient(Gradient::linear(150.0, metal.light, metal.dark))
            .build(arena);
        let layer = |arena: &mut UiArena, paint: &dyn Fn(&mut eayui_core::CanvasPainter)| {
            Canvas::new(wide, s)
                .paint(paint)
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena)
        };
        let under = layer(arena, &|c| {
            let stand = add(foot, along(REST, 0.4));
            c.arc(stand, s * 0.02, 0.0, 0.0, std::f32::consts::TAU, metal.deep);
            let fall = s * (0.012 + 0.03 * lift);
            let shade = BLACK.with_alpha(0.32 - 0.14 * lift);
            let down = |p: (f32, f32)| (p.0 + fall * 0.5, p.1 + fall);
            c.line(down(foot), down(neck), s * 0.022, shade);
            c.line(down(neck), down(tip), s * 0.042, shade);
        });
        let up = |p: (f32, f32)| (p.0, p.1 - s * 0.012 * lift);
        let tube = layer(arena, &|c| {
            c.line(up(back(0.06)), up(neck), s * 0.02, metal.dark);
            let glint = |p: (f32, f32)| (p.0 - s * 0.003, p.1);
            c.line(
                up(glint(back(0.06))),
                up(glint(neck)),
                s * 0.009,
                metal.light,
            );
            c.line(up(back(0.045)), up(back(0.1)), s * 0.06, metal.deep);
            c.line(up(back(0.055)), up(back(0.068)), s * 0.06, metal.mid);
            c.line(up(neck), up(tip), s * 0.04, metal.deep);
            c.line(
                up(neck),
                up(add(neck, along(at + 24.0, 0.02))),
                s * 0.04,
                metal.mid,
            );
        });
        div()
            .absolute()
            .inset_all(0.0)
            .children([under, plate, tube, hub])
            .build(arena)
    }
}
