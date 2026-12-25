//! [`CassetteTape`]: a tape with two reels that turn, one growing while the other shrinks.

use super::block::{AWAY, grow, rect};
use super::{BLACK, Material, WHITE, disc};
use crate::device_mockup::rgb;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BoxShadow, Canvas, CursorStyle, EayTheme, Gradient,
    NodeId, Rgba, Spring, UiArena, div, text_no_wrap, text_semibold,
};
use std::borrow::Cow;
use std::f32::consts::TAU;

/// Radius of an empty and of a full reel, as parts of the width.
const EMPTY: f32 = 0.075;
const FULL: f32 = 0.172;
/// Middle of the two reels.
const REELS: [(f32, f32); 2] = [(0.31, 0.335), (0.69, 0.335)];

/// Shell of a [`CassetteTape`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CassetteKind {
    /// Solid plastic with a paper label and a small window.
    #[default]
    Classic,
    /// See-through, with all of the tape in view.
    Clear,
}

impl CassetteKind {
    /// Both kinds in display order.
    pub const ALL: [Self; 2] = [Self::Classic, Self::Clear];

    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Clear => "Clear",
        }
    }
}

/// Colour overrides for [`CassetteTape`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CassetteStyle {
    /// Colour of the shell, or its tint when it is clear.
    pub shell: Option<Rgba>,
    /// Colour of the paper.
    pub paper: Option<Rgba>,
    /// Colour of the stripes on the paper.
    pub stripe: Option<Rgba>,
}

/// Resolved colours for [`CassetteTape`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCassetteStyle {
    /// Colour of the shell, or its tint when it is clear.
    pub shell: Rgba,
    /// Colour of the paper.
    pub paper: Rgba,
    /// Colour of the stripes on the paper.
    pub stripe: Rgba,
}

/// Resolves the colours of a [`CassetteTape`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_cassette_style(theme: &EayTheme, overrides: CassetteStyle) -> ResolvedCassetteStyle {
    ResolvedCassetteStyle {
        shell: overrides.shell.unwrap_or(rgb(50, 51, 57)),
        paper: overrides.paper.unwrap_or(rgb(243, 236, 219)),
        stripe: overrides.stripe.unwrap_or(theme.colors.chart[0]),
    }
}

/// A cassette. While it plays both reels turn, the thin one faster, and the tape goes from the
/// left one to the right one with [`Self::progress`].
///
/// A tap plays or stops it. Without [`Self::on_toggle`] it keeps track of that itself.
#[derive(Debug, Clone)]
pub struct CassetteTape<'a> {
    playing: bool,
    progress: f32,
    kind: CassetteKind,
    size: f32,
    title: Cow<'a, str>,
    side: Cow<'a, str>,
    on_toggle: Option<ActionId>,
    style: CassetteStyle,
}

impl<'a> CassetteTape<'a> {
    /// Creates a tape that runs or stands still.
    #[must_use]
    pub fn new(playing: bool) -> Self {
        Self {
            playing,
            progress: 0.0,
            kind: CassetteKind::default(),
            size: 280.0,
            title: Cow::Borrowed(""),
            side: Cow::Borrowed("A"),
            on_toggle: None,
            style: CassetteStyle::default(),
        }
    }

    /// Sets how much of the tape has been played, `0.0..=1.0`.
    #[must_use]
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = if progress.is_nan() {
            0.0
        } else {
            progress.clamp(0.0, 1.0)
        };
        self
    }

    /// Sets the shell.
    #[must_use]
    pub fn kind(mut self, kind: CassetteKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the width in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32) -> Self {
        self.size = width.clamp(80.0, 800.0);
        self
    }

    /// Writes a title on the paper. Assistive technology reads it too.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the letter of the side (default `"A"`).
    #[must_use]
    pub fn side(mut self, side: impl Into<Cow<'a, str>>) -> Self {
        self.side = side.into();
        self
    }

    /// Attaches the action of a tap: play or stop.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: CassetteStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tape into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let seed = ("cassette", &*self.title);
        let key = crate::auto::key(arena, seed);
        crate::auto::bool_opt(arena, &mut self.on_toggle, &mut self.playing, seed);
        let s = resolve_cassette_style(theme, self.style);
        let radii = [1.0 - self.progress, self.progress].map(reel);
        let turned = self.turn(arena, key, radii);

        let (w, h) = (self.size, self.size * 0.635);
        let clear = self.kind == CassetteKind::Clear;
        let mut kids = Vec::with_capacity(32);
        self.shell(arena, &s, &mut kids);
        if clear {
            self.packs(arena, radii, (0.0, 0.0), &mut kids);
        } else {
            self.paper(arena, &s, &mut kids);
        }
        // The window between the reels. In a solid shell it is all you see of the tape.
        let window = [w * 0.215, w * 0.25, w * 0.57, w * 0.17];
        if !clear {
            let mut inside = Vec::new();
            self.packs(arena, radii, (-window[0], -window[1]), &mut inside);
            kids.push(
                rect(window, w * 0.085)
                    .clip()
                    .bg(rgb(24, 22, 22))
                    .children(inside)
                    .build(arena),
            );
            kids.push(
                rect(window, w * 0.085)
                    .shadow_inset(0.0, w * 0.006, w * 0.02, 0.0, BLACK.with_alpha(0.8))
                    .border(1.0, BLACK.with_alpha(0.45))
                    .build(arena),
            );
        }
        kids.push(self.hubs(arena, turned));
        if clear {
            self.words(arena, WHITE.with_alpha(0.9), &mut kids);
        }
        let sheen =
            [0.2, 0.03, 0.0, 0.0].map(|a| WHITE.with_alpha(if clear { a * 1.4 } else { a }));
        kids.push(
            rect([0.0, 0.0, w, h], w * 0.03)
                .bg_gradient(Gradient::linear_stops(AWAY, &sheen))
                .build(arena),
        );
        let verb = if self.playing { "Stop" } else { "Play" };
        let name = if self.title.is_empty() {
            "tape"
        } else {
            &self.title
        };
        let info = Accessible::new(AccessRole::Button, format!("{verb} {name}"));
        let mut node = div()
            .w(w)
            .h(h)
            .shrink_0()
            .rounded(w * 0.03)
            .children(kids)
            .accessible(info);
        if let Some(act) = self.on_toggle {
            node = node
                .cursor(CursorStyle::Pointer)
                .on_click(Action::from_id(act));
        }
        node.build(arena)
    }

    /// Degrees both reels have turned. The tape has one speed, so a thin reel turns faster.
    fn turn(&self, arena: &mut UiArena, key: u64, radii: [f32; 2]) -> [f32; 2] {
        let seen = key ^ 0xA1;
        let now = arena.elapsed_secs;
        let step = (now - arena.auto_f32(seen, now)).clamp(0.0, 0.1);
        arena.set_auto_f32(seen, now);
        let to = if self.playing { 1.0 } else { 0.0 };
        let speed = arena.animate_spring_with(key ^ 0xA2, to, Spring::new(60.0, 15.0));
        let runs = !arena.reduced_motion && speed > 0.002;
        if runs {
            arena.wants_continuous_frame = true;
        }
        [(0xA3, radii[0]), (0xA4, radii[1])].map(|(slot, r)| {
            let mut angle = arena.auto_f32(key ^ slot, 0.0);
            if runs {
                // Slower than life would be too slow to see.
                angle = (angle - speed * step * 13.0 / r).rem_euclid(360.0);
                arena.set_auto_f32(key ^ slot, angle);
            }
            angle
        })
    }

    fn shell(&self, arena: &mut UiArena, s: &ResolvedCassetteStyle, out: &mut Vec<NodeId>) {
        let (w, h) = (self.size, self.size * 0.635);
        let r = w * 0.03;
        let m = Material::painted(s.shell);
        let clear = self.kind == CassetteKind::Clear;
        let see = |c: Rgba, a: f32| if clear { c.with_alpha(a) } else { c };
        out.push(
            rect([0.0, 0.0, w, h], r)
                .bg_gradient(Gradient::linear_3(
                    AWAY,
                    see(m.light, 0.72),
                    see(m.mid, 0.5),
                    see(m.deep, 0.72),
                ))
                .box_shadow(BoxShadow::new(
                    0.0,
                    w * 0.025,
                    w * 0.07,
                    -w * 0.015,
                    BLACK.with_alpha(0.42),
                ))
                .build(arena),
        );
        out.push(
            rect(grow([0.0, 0.0, w, h], -w * 0.007), r * 0.85)
                .bg_gradient(Gradient::linear(
                    AWAY,
                    see(m.mid.lerp(m.light, 0.25), 0.35),
                    see(m.mid.lerp(m.dark, 0.35), 0.35),
                ))
                .build(arena),
        );
        // The thicker foot with the holes for the machine, and the screws.
        out.push(
            Canvas::new(w, h)
                .paint(|c| {
                    let (top, foot) = (h * 0.79, h);
                    let [a, b, d, e] = [
                        (w * 0.2, top),
                        (w * 0.8, top),
                        (w * 0.85, foot),
                        (w * 0.15, foot),
                    ];
                    let face = see(m.mid.lerp(m.light, 0.16), 0.5);
                    c.triangle(a, b, d, face);
                    c.triangle(a, d, e, face);
                    c.line(a, b, w * 0.005, m.light.with_alpha(0.7));
                    c.line(e, a, w * 0.004, m.light.with_alpha(0.45));
                    c.line(b, d, w * 0.004, m.deep.with_alpha(0.6));
                    for (x, r) in [(0.3, 0.017), (0.7, 0.017), (0.4, 0.012), (0.6, 0.012)] {
                        let at = (w * x, h * 0.91);
                        c.arc(at, w * r + 1.0, 0.0, 0.0, TAU, m.light.with_alpha(0.35));
                        c.arc(at, w * r, 0.0, 0.0, TAU, rgb(12, 12, 14));
                    }
                    let screws = [
                        (0.04, 0.065),
                        (0.96, 0.065),
                        (0.04, 0.935),
                        (0.96, 0.935),
                        (0.5, 0.86),
                    ];
                    for (i, (x, y)) in screws.into_iter().enumerate() {
                        let (at, r) = ((w * x, h * y), w * 0.0135);
                        c.arc(at, r + 0.8, 0.0, 0.0, TAU, m.deep);
                        c.arc(at, r, 0.0, 0.0, TAU, rgb(168, 170, 178));
                        let a = 0.6 + i as f32 * 1.1;
                        for a in [a, a + TAU * 0.25] {
                            let (dx, dy) = (a.cos() * r * 0.7, a.sin() * r * 0.7);
                            let ends = ((at.0 - dx, at.1 - dy), (at.0 + dx, at.1 + dy));
                            c.line(ends.0, ends.1, r * 0.3, rgb(60, 62, 68));
                        }
                    }
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
    }

    /// The paper with its stripes, title and side.
    fn paper(&self, arena: &mut UiArena, s: &ResolvedCassetteStyle, out: &mut Vec<NodeId>) {
        let w = self.size;
        let paper = [w * 0.075, w * 0.045, w * 0.85, w * 0.435];
        out.push(
            rect(paper, w * 0.018)
                .bg_gradient(Gradient::linear(
                    170.0,
                    s.paper.lerp(WHITE, 0.25),
                    s.paper.lerp(BLACK, 0.06),
                ))
                .box_shadow(BoxShadow::new(0.0, 1.0, 1.5, 0.0, BLACK.with_alpha(0.35)))
                .build(arena),
        );
        // Three stripes, each a little lighter.
        for i in 0..3 {
            let y = paper[1] + w * (0.19 + 0.066 * i as f32);
            let color = s.stripe.lerp(s.paper, 0.28 * i as f32);
            out.push(
                rect([paper[0], y, paper[2], w * 0.066], 0.0)
                    .bg(color)
                    .build(arena),
            );
        }
        out.push(
            rect([w * 0.17, w * 0.152, w * 0.7, 1.0], 0.0)
                .bg(BLACK.with_alpha(0.28))
                .build(arena),
        );
        self.words(arena, rgb(34, 32, 36), out);
    }

    fn words(&self, arena: &mut UiArena, ink: Rgba, out: &mut Vec<NodeId>) {
        let w = self.size;
        let side = text_semibold(arena, &*self.side, ink, w * 0.07);
        let title = text_semibold(arena, &*self.title, ink, w * 0.052);
        let title = text_no_wrap(arena, title);
        for (x, wide, word) in [(0.1, 0.08, side), (0.18, 0.7, title)] {
            out.push(
                rect([w * x, w * 0.062, w * wide, w * 0.088], 0.0)
                    .row()
                    .items_center()
                    .clip()
                    .child(word)
                    .build(arena),
            );
        }
    }

    /// The tape wound up on both reels, moved by `(dx, dy)`.
    fn packs(
        &self,
        arena: &mut UiArena,
        radii: [f32; 2],
        (dx, dy): (f32, f32),
        out: &mut Vec<NodeId>,
    ) {
        let w = self.size;
        let brown = rgb(62, 42, 34);
        for ((x, y), r) in REELS.into_iter().zip(radii) {
            let at = (w * x + dx, w * y + dy);
            // Wound tape shines like a record.
            let shine = [0.0, 0.24, 0.0, 0.1, 0.0, 0.24, 0.0, 0.1].map(|t| brown.lerp(WHITE, t));
            out.push(
                disc(at, w * r)
                    .bg_gradient(Gradient::conic_stops(20.0, &shine))
                    .border(1.0, BLACK.with_alpha(0.5))
                    .build(arena),
            );
        }
    }

    /// The two toothed hubs that the machine turns.
    fn hubs(&self, arena: &mut UiArena, turned: [f32; 2]) -> NodeId {
        let (w, h) = (self.size, self.size * 0.635);
        Canvas::new(w, h)
            .paint(|c| {
                for ((x, y), turned) in REELS.into_iter().zip(turned) {
                    let at = (w * x, w * y);
                    let r = w * 0.062;
                    c.arc(at, r + w * 0.004, 0.0, 0.0, TAU, BLACK.with_alpha(0.4));
                    c.arc(at, r, r * 0.66, 0.0, TAU, rgb(238, 238, 240));
                    c.arc(at, r * 0.68, 0.0, 0.0, TAU, rgb(16, 16, 18));
                    for k in 0..6 {
                        let a = turned.to_radians() + k as f32 / 6.0 * TAU;
                        let to = |by: f32| (at.0 + a.cos() * r * by, at.1 + a.sin() * r * by);
                        c.line(to(0.74), to(0.4), r * 0.17, rgb(238, 238, 240));
                    }
                    // One mark on the rim, to see it turn.
                    let a = turned.to_radians() + 0.5;
                    let to = |by: f32| (at.0 + a.cos() * r * by, at.1 + a.sin() * r * by);
                    c.line(to(0.74), to(0.93), r * 0.09, rgb(150, 152, 160));
                }
            })
            .style(|d| d.absolute().inset_all(0.0))
            .build(arena)
    }
}

/// Radius of a reel with `share` of the tape on it: the area grows evenly, not the radius.
fn reel(share: f32) -> f32 {
    let (a, b) = (EMPTY * EMPTY, FULL * FULL);
    (a + (b - a) * share).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tape_moves_from_one_reel_to_the_other() {
        assert!((reel(0.0) - EMPTY).abs() < 1e-6 && (reel(1.0) - FULL).abs() < 1e-6);
        let area = |r: f32| r * r;
        let (start, later) = (area(reel(1.0)) + area(reel(0.0)), 2.0 * area(reel(0.5)));
        assert!((start - later).abs() < 1e-5, "no tape gets lost");
        // Full reels do not run into each other.
        assert!(FULL + EMPTY < REELS[1].0 - REELS[0].0);
    }
}
