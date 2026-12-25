//! [`FlipBoard`]: letters on flaps that fall over, as on the board of a railway station.

use super::block::rect;
use super::{BLACK, WHITE};
use crate::device_mockup::rgb;
use eayui_core::{
    AccessRole, Accessible, BorderRadius, BoxShadow, Canvas, EayTheme, Gradient, NodeId, Rgba,
    UiArena, div, text_bold, text_no_wrap,
};
use std::borrow::Cow;
use std::f32::consts::{PI, TAU};

/// Strips that a half letter is cut into while its flap falls, to make it look shorter.
const STRIPS: usize = 9;

/// Colour overrides for [`FlipBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlipBoardStyle {
    /// Colour of the flaps.
    pub flap: Option<Rgba>,
    /// Colour of the letters.
    pub ink: Option<Rgba>,
}

/// Resolved colours for [`FlipBoard`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFlipBoardStyle {
    /// Colour of the flaps.
    pub flap: Rgba,
    /// Colour of the letters.
    pub ink: Rgba,
}

/// Resolves the colours of a [`FlipBoard`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_flip_board_style(
    theme: &EayTheme,
    overrides: FlipBoardStyle,
) -> ResolvedFlipBoardStyle {
    ResolvedFlipBoardStyle {
        flap: overrides.flap.unwrap_or(if theme.is_dark() {
            rgb(46, 47, 53)
        } else {
            rgb(38, 39, 44)
        }),
        ink: overrides.ink.unwrap_or(rgb(244, 243, 238)),
    }
}

/// Text on flaps. Give it a new text and every letter that differs falls over to the new one,
/// one after the other. Use it for clocks, scores and departures.
///
/// `:` takes a narrow place without a flap.
#[derive(Debug, Clone)]
pub struct FlipBoard<'a> {
    text: Cow<'a, str>,
    places: usize,
    size: f32,
    flip_ms: f32,
    style: FlipBoardStyle,
}

/// One place of the board during this frame.
struct Place {
    old: char,
    new: char,
    /// How far the flap has fallen, `1.0` when it lies.
    fallen: f32,
}

impl<'a> FlipBoard<'a> {
    /// Creates a board that shows `text`.
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            places: 0,
            size: 72.0,
            flip_ms: 420.0,
            style: FlipBoardStyle::default(),
        }
    }

    /// Keeps at least this many places, empty ones after the text.
    #[must_use]
    pub fn places(mut self, places: usize) -> Self {
        self.places = places.min(128);
        self
    }

    /// Sets the height of a flap pair in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(16.0, 400.0);
        self
    }

    /// Sets how long one flap takes to fall, in milliseconds.
    #[must_use]
    pub fn flip_ms(mut self, ms: f32) -> Self {
        self.flip_ms = ms.clamp(60.0, 3000.0);
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: FlipBoardStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the board into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_flip_board_style(theme, self.style);
        let key = crate::auto::key(arena, "flip-board");
        let mut letters: Vec<char> = self.text.chars().collect();
        letters.resize(letters.len().max(self.places), ' ');
        let mut kids = Vec::with_capacity(letters.len());
        for (i, &c) in letters.iter().enumerate() {
            kids.push(if c == ':' {
                self.colon(arena, &s)
            } else {
                // Its own keys, far from those of the next board.
                let key = key ^ ((i as u64 + 1) << 40);
                let place = self.place(arena, key, i, c);
                self.flaps(arena, &s, &place)
            });
        }
        div()
            .row()
            .shrink_0()
            .gap(self.size * 0.06)
            .children(kids)
            .accessible(Accessible::new(AccessRole::Label, self.text.trim_end()))
            .build(arena)
    }

    /// What place `i` shows now that it should show `c`.
    fn place(&self, arena: &mut UiArena, key: u64, i: usize, c: char) -> Place {
        let [old, new, since] = [key ^ 1, key ^ 2, key ^ 3];
        let code = c as u32 as f32;
        let now = arena.elapsed_secs;
        let shown = arena.auto_f32(new, code);
        if shown != code {
            arena.set_auto_f32(old, shown);
            arena.set_auto_f32(new, code);
            arena.set_auto_f32(since, now + i as f32 * 0.035);
        }
        let start = arena.auto_f32(since, f32::MIN);
        let fallen = ((now - start) * 1000.0 / self.flip_ms).clamp(0.0, 1.0);
        let done = fallen >= 1.0 || arena.reduced_motion;
        if !done {
            arena.wants_continuous_frame = true;
        }
        let before = arena.auto_f32(old, code) as u32;
        Place {
            old: char::from_u32(before).unwrap_or(' '),
            new: c,
            // It falls faster and faster.
            fallen: if done { 1.0 } else { fallen.powf(1.6) },
        }
    }

    fn colon(&self, arena: &mut UiArena, s: &ResolvedFlipBoardStyle) -> NodeId {
        let (w, h) = (self.size * 0.2, self.size);
        // The ink is made for a flap; next to it the flap colour is what stands out.
        Canvas::new(w, h)
            .paint(|c| {
                for y in [0.36, 0.64] {
                    c.arc((w * 0.5, h * y), h * 0.055, 0.0, 0.0, TAU, s.flap);
                }
            })
            .build(arena)
    }

    fn flaps(&self, arena: &mut UiArena, s: &ResolvedFlipBoardStyle, p: &Place) -> NodeId {
        let (w, h) = (self.size * 0.68, self.size);
        let r = h * 0.075;
        let half = h * 0.5;
        let mut out = vec![
            rect([0.0, 0.0, w, h], r)
                .bg(s.flap.lerp(BLACK, 0.6))
                .box_shadow(BoxShadow::new(
                    0.0,
                    h * 0.03,
                    h * 0.08,
                    0.0,
                    BLACK.with_alpha(0.35),
                ))
                .build(arena),
        ];
        let falling = p.fallen < 1.0;
        let below = if falling { p.old } else { p.new };
        out.push(self.half(arena, s, p.new, true, 1.0, 0.0));
        out.push(self.half(arena, s, below, false, 1.0, 0.0));
        if falling {
            let turned = (p.fallen * PI).cos();
            // The falling flap throws its shadow on the half it is going to cover.
            let over = 1.0 - turned.max(0.0);
            let dim = rect([0.0, half, w, half], 0.0)
                .rounded_corners(BorderRadius::bottom(r))
                .z_index(1)
                .bg(BLACK.with_alpha(0.42 * over));
            out.push(dim.build(arena));
            let (letter, up) = if turned > 0.0 {
                (p.old, true)
            } else {
                (p.new, false)
            };
            let open = turned.abs().max(0.02);
            let shade = if up { 0.55 } else { 0.25 } * (1.0 - open);
            let flap = self.half(arena, s, letter, up, open, shade);
            out.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(2)
                    .child(flap)
                    .build(arena),
            );
        }
        // The gap between the two halves, and the pins that they hang on.
        let gap = (h * 0.014).max(1.0);
        out.push(
            Canvas::new(w, h)
                .paint(|c| {
                    let middle = |x: f32| (x, half);
                    c.line(middle(0.0), middle(w), gap, BLACK.with_alpha(0.75));
                    for x in [0.0, w - h * 0.035] {
                        let pin = [x, half - h * 0.05, h * 0.035, h * 0.1];
                        c.fill_rounded_rect(pin, h * 0.01, s.flap.lerp(WHITE, 0.22));
                    }
                })
                .style(|d| d.absolute().inset_all(0.0).z_index(3))
                .build(arena),
        );
        div().w(w).h(h).shrink_0().children(out).build(arena)
    }

    /// Upper or lower half of `letter`, `open` of its height and darker by `shade`.
    fn half(
        &self,
        arena: &mut UiArena,
        s: &ResolvedFlipBoardStyle,
        letter: char,
        up: bool,
        open: f32,
        shade: f32,
    ) -> NodeId {
        let (w, h) = (self.size * 0.68, self.size);
        let (r, half) = (h * 0.075, h * 0.5);
        let tall = half * open;
        let y = if up { half - tall } else { half };
        // It comes towards you on its way.
        let out = w * 0.05 * (1.0 - open);
        let light = |by: f32| s.flap.lerp(WHITE, by).lerp(BLACK, shade);
        let (corners, tones) = if up {
            (BorderRadius::top(r), [light(0.1), light(0.03)])
        } else {
            (BorderRadius::bottom(r), [light(0.0), light(0.05)])
        };
        let mut kids = vec![
            rect([-out, y, w + out * 2.0, tall], 0.0)
                .rounded_corners(corners)
                .bg_gradient(Gradient::linear(180.0, tones[0], tones[1]))
                .build(arena),
        ];
        let strips = if open >= 1.0 { 1 } else { STRIPS };
        let from = half / strips as f32;
        let to = tall / strips as f32;
        let ink = s.ink.lerp(BLACK, shade);
        let first = if up { 0.0 } else { half };
        for i in 0..strips {
            if letter == ' ' {
                break;
            }
            // Each strip shows the middle of its part of the letter.
            let part = first + i as f32 * from + (from - to) * 0.5;
            let glyph = text_bold(arena, letter.to_string(), ink, h * 0.76);
            let glyph = text_no_wrap(arena, glyph);
            let whole = rect([0.0, -part, w, h], 0.0)
                .row()
                .items_center()
                .justify_center()
                .child(glyph)
                .build(arena);
            kids.push(
                rect([0.0, y + i as f32 * to, w, to], 0.0)
                    .clip()
                    .child(whole)
                    .build(arena),
            );
        }
        div().absolute().inset_all(0.0).children(kids).build(arena)
    }
}
