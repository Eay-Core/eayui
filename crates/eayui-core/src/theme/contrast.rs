//! Pure colour math: WCAG contrast, mixing, and the rules the theme builder
//! uses to derive accent companions.
//!
//! Channels are treated as sRGB-encoded values exactly as written in a hex
//! code (`#808080` → `0.502`). Alpha is ignored by the contrast helpers, so
//! pass opaque colours when checking legibility.

use super::Rgba;

/// How far `accent_hover` moves from `accent` toward `on_accent`.
///
/// Moving toward the foreground makes a light accent darker and a dark accent
/// lighter on hover, which is the convention users expect from both.
pub const HOVER_MIX: f32 = 0.12;

/// Alpha of the `accent_subtle` wash (matches the original default theme).
pub const SUBTLE_ALPHA: f32 = 0.14;

/// WCAG 2.x relative luminance of an sRGB colour, in `0.0..=1.0`.
pub fn relative_luminance(c: Rgba) -> f32 {
    fn linearize(channel: f32) -> f32 {
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linearize(c.r) + 0.7152 * linearize(c.g) + 0.0722 * linearize(c.b)
}

/// WCAG contrast ratio between two colours, from `1.0` (identical) to `21.0`
/// (black on white). The argument order does not matter.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Linear interpolation from `a` (`t = 0`) to `b` (`t = 1`), alpha included.
/// `t` is clamped to `0.0..=1.0`.
pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: lerp(a.r, b.r),
        g: lerp(a.g, b.g),
        b: lerp(a.b, b.b),
        a: lerp(a.a, b.a),
    }
}

/// Picks whichever of `canvas` / `text` is more legible on a solid `accent`.
/// Ties go to `canvas`.
pub fn derive_on_accent(accent: Rgba, canvas: Rgba, text: Rgba) -> Rgba {
    if contrast_ratio(accent, canvas) >= contrast_ratio(accent, text) {
        canvas
    } else {
        text
    }
}

/// `accent` nudged [`HOVER_MIX`] of the way toward `on_accent`, keeping the
/// accent's own alpha.
pub fn derive_accent_hover(accent: Rgba, on_accent: Rgba) -> Rgba {
    mix(accent, on_accent, HOVER_MIX).with_alpha(accent.a)
}

/// Translucent wash of `accent` for tinted backgrounds.
pub fn derive_accent_subtle(accent: Rgba) -> Rgba {
    accent.with_alpha(SUBTLE_ALPHA)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Rgba = Rgba::hex(0x000000);
    const WHITE: Rgba = Rgba::hex(0xFFFFFF);

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn contrast_black_on_white_should_be_21() {
        assert!(approx(contrast_ratio(BLACK, WHITE), 21.0));
    }

    #[test]
    fn contrast_should_be_symmetric() {
        let a = Rgba::hex(0x3E63DD);
        let b = Rgba::hex(0xF4F4F5);
        assert_eq!(contrast_ratio(a, b), contrast_ratio(b, a));
    }

    #[test]
    fn contrast_of_identical_colours_should_be_1() {
        assert!(approx(contrast_ratio(WHITE, WHITE), 1.0));
    }

    #[test]
    fn contrast_mid_grey_on_white_should_match_wcag_reference() {
        // #767676 is the classic lightest grey that passes AA on white (4.54:1).
        assert!(approx(contrast_ratio(Rgba::hex(0x767676), WHITE), 4.54));
    }

    #[test]
    fn mix_should_return_endpoints_at_0_and_1() {
        let a = Rgba::hex(0x102030);
        assert_eq!((mix(a, WHITE, 0.0), mix(a, WHITE, 1.0)), (a, WHITE));
    }

    #[test]
    fn mix_should_clamp_t() {
        assert_eq!(mix(BLACK, WHITE, 3.0), WHITE);
    }

    #[test]
    fn derive_on_accent_should_pick_dark_canvas_for_light_accent() {
        let canvas = Rgba::hex(0x0A0A0B);
        let text = Rgba::hex(0xF4F4F5);
        assert_eq!(derive_on_accent(Rgba::hex(0xF4F4F5), canvas, text), canvas);
    }

    #[test]
    fn derive_on_accent_should_pick_light_text_for_dark_accent() {
        let canvas = Rgba::hex(0x0A0A0B);
        let text = Rgba::hex(0xF4F4F5);
        assert_eq!(derive_on_accent(Rgba::hex(0x1E3A8A), canvas, text), text);
    }

    #[test]
    fn derive_accent_hover_should_darken_light_accent() {
        let accent = Rgba::hex(0xF4F4F5);
        let hover = derive_accent_hover(accent, Rgba::hex(0x0A0A0B));
        assert!(relative_luminance(hover) < relative_luminance(accent));
    }

    #[test]
    fn derive_accent_hover_should_lighten_dark_accent() {
        let accent = Rgba::hex(0x1E3A8A);
        let hover = derive_accent_hover(accent, Rgba::hex(0xF4F4F5));
        assert!(relative_luminance(hover) > relative_luminance(accent));
    }

    #[test]
    fn derive_accent_hover_should_keep_accent_alpha() {
        let accent = Rgba::hex(0x1E3A8A).with_alpha(0.5);
        assert_eq!(derive_accent_hover(accent, WHITE).a, 0.5);
    }

    #[test]
    fn derive_accent_subtle_should_only_change_alpha() {
        let accent = Rgba::hex(0x3E63DD);
        assert_eq!(
            derive_accent_subtle(accent),
            accent.with_alpha(SUBTLE_ALPHA)
        );
    }
}
