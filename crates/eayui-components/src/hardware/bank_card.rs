//! [`BankCard`]: a payment card that leans to the pointer and turns over.

use super::block::{AWAY, rect};
use super::{BLACK, WHITE};
use crate::device_mockup::rgb;
use crate::glass_lens::is_dark;
use crate::thumb::tuned;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BoxShadow, Canvas, CursorStyle, EayTheme, Gradient,
    NodeId, Rgba, Spring, UiArena, div, text_medium, text_mono, text_no_wrap, text_semibold,
};
use std::borrow::Cow;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// Strips that the card is cut into while it turns over.
const STRIPS: usize = 40;
/// How far away the eye is, in widths of the card.
const EYE: f32 = 2.6;

/// Colour overrides for [`BankCard`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BankCardStyle {
    /// Colour of the card at its lit corner.
    pub from: Option<Rgba>,
    /// Colour of the card at the opposite corner.
    pub to: Option<Rgba>,
    /// Colour of everything printed on it.
    pub ink: Option<Rgba>,
}

/// Resolved colours for [`BankCard`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBankCardStyle {
    /// Colour of the card at its lit corner.
    pub from: Rgba,
    /// Colour of the card at the opposite corner.
    pub to: Rgba,
    /// Colour of everything printed on it.
    pub ink: Rgba,
}

/// Resolves the colours of a [`BankCard`] from `theme` and `overrides`.
#[must_use]
pub fn resolve_bank_card_style(
    theme: &EayTheme,
    overrides: BankCardStyle,
) -> ResolvedBankCardStyle {
    let from = overrides.from.unwrap_or(theme.colors.chart[0]);
    let to = overrides.to.unwrap_or(from.lerp(BLACK, 0.62));
    // Light on dark, dark on light, whatever the colours are.
    let ink = if is_dark(from.lerp(to, 0.5)) {
        WHITE.with_alpha(0.94)
    } else {
        rgb(24, 24, 28)
    };
    ResolvedBankCardStyle {
        from,
        to,
        ink: overrides.ink.unwrap_or(ink),
    }
}

/// A payment card. It leans to the pointer with a shine across it, and a tap turns it over to
/// the side with the security code.
///
/// Without [`Self::on_flip`] it keeps track of its side itself. It only draws what it is given:
/// for a card on file pass the last four digits, never the whole number.
#[derive(Debug, Clone)]
pub struct BankCard<'a> {
    number: Cow<'a, str>,
    holder: Cow<'a, str>,
    expires: Cow<'a, str>,
    code: Cow<'a, str>,
    bank: Cow<'a, str>,
    flipped: bool,
    size: f32,
    on_flip: Option<ActionId>,
    style: BankCardStyle,
}

impl<'a> BankCard<'a> {
    /// Creates a card. `number` is printed in fours, with dots for what is missing in front:
    /// `"4242"` becomes `•••• •••• •••• 4242`.
    #[must_use]
    pub fn new(number: impl Into<Cow<'a, str>>, holder: impl Into<Cow<'a, str>>) -> Self {
        Self {
            number: number.into(),
            holder: holder.into(),
            expires: Cow::Borrowed(""),
            code: Cow::Borrowed(""),
            bank: Cow::Borrowed(""),
            flipped: false,
            size: 340.0,
            on_flip: None,
            style: BankCardStyle::default(),
        }
    }

    /// Prints until when it is valid, such as `"09/29"`.
    #[must_use]
    pub fn expires(mut self, expires: impl Into<Cow<'a, str>>) -> Self {
        self.expires = expires.into();
        self
    }

    /// Prints the security code on the back; dots without one.
    #[must_use]
    pub fn code(mut self, code: impl Into<Cow<'a, str>>) -> Self {
        self.code = code.into();
        self
    }

    /// Prints the name of the bank.
    #[must_use]
    pub fn bank(mut self, bank: impl Into<Cow<'a, str>>) -> Self {
        self.bank = bank.into();
        self
    }

    /// Shows the back.
    #[must_use]
    pub fn flipped(mut self, flipped: bool) -> Self {
        self.flipped = flipped;
        self
    }

    /// Sets the width in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32) -> Self {
        self.size = width.clamp(120.0, 800.0);
        self
    }

    /// Attaches the action of a tap: turn it over.
    #[must_use]
    pub fn on_flip(mut self, action: impl Into<Action>) -> Self {
        self.on_flip = Some(action.into().id());
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: BankCardStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the card into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let seed = ("bank-card", &*self.number, &*self.holder);
        let key = crate::auto::key(arena, seed);
        crate::auto::bool_opt(arena, &mut self.on_flip, &mut self.flipped, seed);
        let s = resolve_bank_card_style(theme, self.style);
        let (w, h) = (self.size, self.size * 0.63);

        let to = if self.flipped { 1.0 } else { 0.0 };
        let turn = if arena.reduced_motion {
            to
        } else {
            arena.animate_spring_with(key ^ 0x91, to, tuned(0.62, 0.82))
        };
        // Where the pointer is on it, `-1.0..=1.0` both ways.
        let over = if arena.reduced_motion {
            None
        } else {
            arena.pointer_in(key)
        };
        let aim = over.map_or((0.0, 0.0), |(x, y, b)| {
            (
                (x / b.width * 2.0 - 1.0).clamp(-1.0, 1.0),
                (y / b.height * 2.0 - 1.0).clamp(-1.0, 1.0),
            )
        });
        let soft = Spring::new(170.0, 20.0);
        let lean = (
            arena.animate_spring_with(key ^ 0x92, aim.0, soft),
            arena.animate_spring_with(key ^ 0x93, aim.1, soft),
        );
        let up = if over.is_some() { 1.0 } else { 0.0 };
        let up = arena.animate_spring_with(key ^ 0x94, up, soft);

        let angle = turn * PI;
        let front = angle.cos() >= 0.0;
        // Counted from the side that faces you.
        let angle = if front { angle } else { angle - PI };
        let face = Face {
            card: &self,
            s,
            front,
            lean,
        };
        let mut kids = Vec::new();
        let shadow = w * (0.045 + 0.02 * up);
        let wide = w * angle.cos().abs();
        // No taller than the side that is furthest away, or it would stick out there.
        let tall = h * EYE / (EYE + 0.5 * angle.sin().abs());
        kids.push(
            rect([(w - wide) * 0.5, (h - tall) * 0.5, wide, tall], w * 0.045)
                .box_shadow(BoxShadow::new(
                    -lean.0 * w * 0.02,
                    shadow * 0.55 - lean.1 * w * 0.012,
                    shadow * 1.7,
                    // Its full strength stays under the card: only the soft part shows.
                    -shadow * 0.55,
                    BLACK.with_alpha(0.5),
                ))
                .build(arena),
        );
        if angle.abs() < 0.012 {
            // The edge of the plastic, on the side that leans away.
            let edge = (lean.0 * -w * 0.006, lean.1 * -w * 0.006);
            let side = s.to.lerp(BLACK, 0.45);
            kids.push(
                rect([edge.0, edge.1, w, h], w * 0.045)
                    .bg(side)
                    .build(arena),
            );
            kids.push(face.build(arena));
        } else {
            turned(arena, &face, (w, h), angle, &mut kids);
        }
        let shift = (lean.0 * w * 0.008, lean.1 * w * 0.008 - up * w * 0.008);
        let moving = div()
            .absolute()
            .inset_all(0.0)
            .translate(shift.0, shift.1)
            .rotate(lean.0 * lean.1 * 1.6)
            .children(kids)
            .build(arena);

        let digits: String = self.number.chars().filter(char::is_ascii_digit).collect();
        let last = &digits[digits.len().saturating_sub(4)..];
        let side = if self.flipped { "back" } else { "front" };
        let name = format!("{} card ending in {last}, {side}", self.bank);
        let mut node = div()
            .w(w)
            .h(h)
            .shrink_0()
            .rounded(w * 0.045)
            .track_bounds(key)
            .child(moving)
            .accessible(Accessible::new(AccessRole::Button, name.trim()));
        if let Some(act) = self.on_flip {
            node = node
                .cursor(CursorStyle::Pointer)
                .on_click(Action::from_id(act));
        }
        node.build(arena)
    }

    /// The number in fours, with dots for the digits in front that were not given.
    fn printed(&self) -> String {
        let digits: Vec<char> = self.number.chars().filter(|c| !c.is_whitespace()).collect();
        let missing = 16_usize.saturating_sub(digits.len());
        let all = std::iter::repeat_n('•', missing).chain(digits);
        let mut out = String::with_capacity(24);
        for (i, c) in all.enumerate() {
            if i > 0 && i % 4 == 0 {
                out.push(' ');
            }
            out.push(c);
        }
        out
    }
}

/// Draws `face` turned round its middle by `angle`: upright strips, each as large as it looks
/// from where the eye is.
fn turned(
    arena: &mut UiArena,
    face: &Face<'_>,
    (w, h): (f32, f32),
    angle: f32,
    out: &mut Vec<NodeId>,
) {
    let place = |x: f32| {
        let from = x - w * 0.5;
        let near = EYE * w / (EYE * w + from * angle.sin());
        (w * 0.5 + from * angle.cos() * near, near)
    };
    let part = w / STRIPS as f32;
    for i in 0..STRIPS {
        let x = i as f32 * part;
        let ((left, _), (right, _)) = (place(x), place(x + part));
        let (middle, near) = place(x + part * 0.5);
        // It turns out of the light.
        let dark = 0.42 * angle.sin().abs();
        let whole = face.build(arena);
        let shade = rect([0.0, 0.0, w, h], w * 0.045).bg(BLACK.with_alpha(dark));
        let shade = shade.z_index(1).build(arena);
        let at = middle - left - (x + part * 0.5 - w * 0.5) * near - w * 0.5;
        let tall = h * near;
        let sheet = rect([at, (tall - h) * 0.5, w, h], 0.0)
            .scale(near)
            .children([whole, shade])
            .build(arena);
        out.push(
            // Neighbours overlap by a pixel; every other strip covers both of them, so that
            // the shade never lands twice on the same pixel.
            rect([left, (h - tall) * 0.5, right - left + 0.6, tall], 0.0)
                .z_index((i as i32 % 2) * 2)
                .clip()
                .child(sheet)
                .build(arena),
        );
    }
}

/// One side of the card as it is drawn this frame.
struct Face<'c> {
    card: &'c BankCard<'c>,
    s: ResolvedBankCardStyle,
    front: bool,
    lean: (f32, f32),
}

impl Face<'_> {
    fn build(&self, arena: &mut UiArena) -> NodeId {
        let (w, h) = (self.card.size, self.card.size * 0.63);
        let r = w * 0.045;
        let s = &self.s;
        let mut kids = vec![
            rect([0.0, 0.0, w, h], r)
                .bg_gradient(Gradient::linear_3(
                    135.0,
                    s.from.lerp(WHITE, 0.08),
                    s.from.lerp(s.to, 0.5),
                    s.to,
                ))
                .border(1.0, WHITE.with_alpha(0.16))
                .build(arena),
        ];
        // Wide rings, pressed into the plastic.
        let rings = Canvas::new(w, h).paint(|c| {
            for k in 0..5 {
                let r = w * (0.24 + 0.13 * k as f32);
                let at = (w * 0.98, h * 0.02);
                c.arc(at, r, r - w * 0.05, 0.0, TAU, WHITE.with_alpha(0.035));
            }
        });
        let rings = rings.style(|d| d.absolute().inset_all(0.0)).build(arena);
        kids.push(rect([0.0, 0.0, w, h], r).clip().child(rings).build(arena));
        if self.front {
            self.front(arena, &mut kids);
        } else {
            self.back(arena, &mut kids);
        }
        // The shine follows the pointer.
        let at = [0.5 + self.lean.0 * 0.45, 0.35 + self.lean.1 * 0.45];
        let strong = 0.1 + 0.14 * self.lean.0.hypot(self.lean.1).min(1.0);
        kids.push(
            rect([0.0, 0.0, w, h], r)
                .bg_gradient(Gradient::radial_at(
                    at,
                    0.75,
                    WHITE.with_alpha(strong),
                    WHITE.with_alpha(0.0),
                ))
                .build(arena),
        );
        div().absolute().inset_all(0.0).children(kids).build(arena)
    }

    /// `node` with its upper left corner at `(x, y)`, or its right one with `right`.
    fn put(arena: &mut UiArena, node: NodeId, (x, y): (f32, f32), right: bool) -> NodeId {
        let node = text_no_wrap(arena, node);
        let (left, right) = if right {
            (None, Some(x))
        } else {
            (Some(x), None)
        };
        div()
            .absolute()
            .inset(Some(y), right, None, left)
            .child(node)
            .build(arena)
    }

    fn front(&self, arena: &mut UiArena, out: &mut Vec<NodeId>) {
        let (w, h) = (self.card.size, self.card.size * 0.63);
        let (c, ink) = (self.card, self.s.ink);
        let pad = w * 0.07;
        let quiet = ink.with_alpha(ink.a * 0.62);
        // What is on top moves a little more than the card.
        let near = (self.lean.0 * w * 0.005, self.lean.1 * w * 0.005);
        let chip = [pad + near.0, h * 0.32 + near.1, w * 0.125, w * 0.095];
        let gold = [
            rgb(250, 232, 176),
            rgb(214, 174, 96),
            rgb(246, 222, 150),
            rgb(176, 132, 62),
        ];
        out.push(
            rect(chip, w * 0.018)
                .bg_gradient(Gradient::linear_stops(AWAY, &gold))
                .box_shadow(BoxShadow::new(0.0, 1.0, 2.0, 0.0, BLACK.with_alpha(0.35)))
                .build(arena),
        );
        out.push(
            Canvas::new(w, h)
                .paint(|p| {
                    let [x, y, cw, ch] = chip;
                    let line = rgb(120, 86, 38).with_alpha(0.75);
                    let thin = (w * 0.0028).max(0.8);
                    let at = |a: f32, b: f32| (x + cw * a, y + ch * b);
                    let core = [x + cw * 0.33, y + ch * 0.26, cw * 0.34, ch * 0.48];
                    p.stroke_rounded_rect(core, w * 0.008, thin, line);
                    for y in [0.33, 0.67] {
                        p.line(at(0.0, y), at(0.33, y), thin, line);
                        p.line(at(0.67, y), at(1.0, y), thin, line);
                    }
                    p.line(at(0.5, 0.0), at(0.5, 0.26), thin, line);
                    p.line(at(0.5, 0.74), at(0.5, 1.0), thin, line);
                    // Waves: it can be held against the reader.
                    let from = (x + cw * 1.28, y + ch * 0.5);
                    for k in 0..4 {
                        let r = w * (0.012 + 0.013 * k as f32);
                        let arc = (-FRAC_PI_4, FRAC_PI_4);
                        p.arc(from, r + w * 0.0055, r, arc.0, arc.1, ink);
                    }
                    // Two rings that cross: a sign that belongs to nobody.
                    let r = w * 0.042;
                    let at = (w - pad - r * 2.5, h - pad - r * 0.9);
                    p.arc(at, r, 0.0, 0.0, TAU, ink.with_alpha(0.42));
                    let at = (at.0 + r * 1.25, at.1);
                    p.arc(at, r, 0.0, 0.0, TAU, ink.with_alpha(0.6));
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
        if !c.bank.is_empty() {
            let bank = text_semibold(arena, &*c.bank, ink, w * 0.056);
            out.push(Self::put(arena, bank, (pad, w * 0.052), false));
        }
        // Pressed out of the plastic: a dark copy under the light one.
        let number = c.printed();
        let size = w * 0.063;
        for (by, color) in [(w * 0.003, BLACK.with_alpha(0.3)), (0.0, ink)] {
            let number = text_mono(arena, &*number, color, size);
            let at = (pad + near.0, h * 0.585 + near.1 + by);
            out.push(Self::put(arena, number, at, false));
        }
        let mut x = pad;
        for (head, word) in [("Card holder", &c.holder), ("Expires", &c.expires)] {
            if !word.is_empty() {
                let head = text_medium(arena, head, quiet, w * 0.028);
                out.push(Self::put(arena, head, (x, h * 0.775), false));
                let word = text_semibold(arena, &**word, ink, w * 0.042);
                out.push(Self::put(arena, word, (x, h * 0.835), false));
            }
            x += w * 0.42;
        }
    }

    fn back(&self, arena: &mut UiArena, out: &mut Vec<NodeId>) {
        let (w, h) = (self.card.size, self.card.size * 0.63);
        let (c, ink) = (self.card, self.s.ink);
        let pad = w * 0.07;
        out.push(
            rect([0.0, h * 0.12, w, h * 0.2], 0.0)
                .bg_gradient(Gradient::linear_3(
                    90.0,
                    rgb(22, 21, 22),
                    rgb(48, 45, 46),
                    rgb(18, 17, 18),
                ))
                .build(arena),
        );
        // The strip to sign on, with the code at its end.
        let strip = [pad, h * 0.43, w * 0.62, h * 0.165];
        out.push(rect(strip, w * 0.008).bg(rgb(236, 233, 224)).build(arena));
        out.push(
            Canvas::new(w, h)
                .paint(|p| {
                    let [x, y, sw, sh] = strip;
                    for k in 0..7 {
                        let y = y + sh * (0.5 + k as f32) / 7.0;
                        let line = rgb(170, 178, 200).with_alpha(0.55);
                        p.line((x, y), (x + sw, y), 1.0, line);
                    }
                })
                .style(|d| d.absolute().inset_all(0.0))
                .build(arena),
        );
        let code = [strip[0] + strip[2] + w * 0.02, strip[1], w * 0.15, strip[3]];
        let word = if c.code.is_empty() {
            "•••"
        } else {
            &c.code
        };
        let word = text_mono(arena, word, rgb(24, 24, 28), w * 0.05);
        out.push(
            rect(code, w * 0.008)
                .row()
                .items_center()
                .justify_center()
                .bg(WHITE)
                .child(word)
                .build(arena),
        );
        let quiet = ink.with_alpha(ink.a * 0.62);
        let head = text_medium(arena, "Security code", quiet, w * 0.028);
        out.push(Self::put(arena, head, (code[0], h * 0.62), false));
        if !c.bank.is_empty() {
            let bank = text_semibold(arena, &*c.bank, ink, w * 0.045);
            out.push(Self::put(arena, bank, (pad, h * 0.82), true));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_that_are_not_given_are_dots() {
        let shown = |n: &'static str| BankCard::new(n, "").printed();
        assert_eq!(shown("4242"), "•••• •••• •••• 4242");
        assert_eq!(shown("4242 4242 4242 4242"), "4242 4242 4242 4242");
        assert_eq!(shown("4242424242424242424"), "4242 4242 4242 4242 424");
    }
}
