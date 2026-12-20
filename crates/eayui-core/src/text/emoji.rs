//! Emoji shaping for builds without system fonts (WASM).
//!
//! A browser canvas has no system font fallback, so on WASM the emoji code points of a
//! text run are shaped with the bundled Noto Color Emoji face while the rest of the run
//! keeps its family. Native builds shape everything with one family: the system emoji
//! face is picked by fallback there. Caret geometry uses the same helper, so the caret
//! and the drawn glyphs agree.

#[cfg(target_arch = "wasm32")]
use cosmic_text::Family;
use cosmic_text::{Attrs, Buffer, FontSystem, Shaping};

/// Family name of the bundled colour emoji face (WASM builds only).
#[cfg(target_arch = "wasm32")]
pub(super) const EMOJI_FAMILY: &str = "Noto Color Emoji";

/// Zero-width joiner: keeps an emoji sequence together.
#[cfg(any(target_arch = "wasm32", test))]
const ZWJ: char = '\u{200D}';
/// Variation selector 16: requests emoji presentation.
#[cfg(any(target_arch = "wasm32", test))]
const VS16: char = '\u{FE0F}';

/// Code points that are emoji by default (`Emoji_Presentation`) below U+1F000.
#[cfg(any(target_arch = "wasm32", test))]
const DEFAULT_EMOJI: &[(u32, u32)] = &[
    (0x231A, 0x231B),
    (0x23E9, 0x23EC),
    (0x23F0, 0x23F0),
    (0x23F3, 0x23F3),
    (0x25FD, 0x25FE),
    (0x2614, 0x2615),
    (0x2648, 0x2653),
    (0x267F, 0x267F),
    (0x2693, 0x2693),
    (0x26A1, 0x26A1),
    (0x26AA, 0x26AB),
    (0x26BD, 0x26BE),
    (0x26C4, 0x26C5),
    (0x26CE, 0x26CE),
    (0x26D4, 0x26D4),
    (0x26EA, 0x26EA),
    (0x26F2, 0x26F3),
    (0x26F5, 0x26F5),
    (0x26FA, 0x26FA),
    (0x26FD, 0x26FD),
    (0x2705, 0x2705),
    (0x270A, 0x270B),
    (0x2728, 0x2728),
    (0x274C, 0x274C),
    (0x274E, 0x274E),
    (0x2753, 0x2755),
    (0x2757, 0x2757),
    (0x2795, 0x2797),
    (0x27B0, 0x27B0),
    (0x27BF, 0x27BF),
    (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50),
    (0x2B55, 0x2B55),
];

/// Whether `c` starts an emoji. Symbols that are text by default (for example `♥`) count
/// only when followed by [`VS16`], so plain symbols keep the text font.
#[cfg(any(target_arch = "wasm32", test))]
fn is_emoji_base(c: char, next: Option<char>) -> bool {
    let cp = c as u32;
    if (0x1F000..=0x1FAFF).contains(&cp) {
        return true;
    }
    if DEFAULT_EMOJI
        .iter()
        .any(|&(lo, hi)| (lo..=hi).contains(&cp))
    {
        return true;
    }
    let text_default = matches!(
        cp,
        0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199
            | 0x21A9..=0x21AA | 0x2328 | 0x23CF | 0x24C2 | 0x25AA..=0x25AB | 0x25B6
            | 0x25C0 | 0x2600..=0x2767 | 0x2934..=0x2935 | 0x2B05..=0x2B07 | 0x3030
            | 0x303D | 0x3297 | 0x3299
    );
    text_default && next == Some(VS16)
}

/// Splits `content` into alternating text and emoji runs. Returns `None` when it contains
/// no emoji, so plain text keeps the single-family path.
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn split_emoji(content: &str) -> Option<Vec<(&str, bool)>> {
    let mut runs: Vec<(&str, bool)> = Vec::new();
    let mut any = false;
    let mut prev_emoji = false;
    let mut start = 0;
    let mut current: Option<bool> = None;
    let mut chars = content.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next = chars.peek().map(|&(_, n)| n);
        // Joiners, selectors, keycaps, and tags extend an emoji that came before them.
        let joiner =
            c == ZWJ || c == VS16 || c == '\u{20E3}' || ('\u{E0020}'..='\u{E007F}').contains(&c);
        let emoji = is_emoji_base(c, next) || (prev_emoji && joiner);
        any |= emoji;
        if Some(emoji) != current {
            if let Some(kind) = current {
                runs.push((&content[start..i], kind));
            }
            start = i;
            current = Some(emoji);
        }
        prev_emoji = emoji;
    }
    if let Some(kind) = current {
        runs.push((&content[start..], kind));
    }
    any.then_some(runs)
}

/// Sets `content` on `buffer` with `attrs`, routing emoji runs to the bundled emoji face.
#[cfg(target_arch = "wasm32")]
pub(super) fn set_shaped_text(
    font_system: &mut FontSystem,
    buffer: &mut Buffer,
    content: &str,
    attrs: Attrs<'static>,
) {
    let Some(runs) = split_emoji(content) else {
        buffer.set_text(font_system, content, attrs, Shaping::Advanced);
        return;
    };
    let emoji = attrs.clone().family(Family::Name(EMOJI_FAMILY));
    let spans = runs.into_iter().map(|(text, is_emoji)| {
        let span = if is_emoji {
            emoji.clone()
        } else {
            attrs.clone()
        };
        (text, span)
    });
    buffer.set_rich_text(font_system, spans, attrs, Shaping::Advanced);
}

/// Sets `content` on `buffer` with `attrs` (native: the system fallback handles emoji).
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn set_shaped_text(
    font_system: &mut FontSystem,
    buffer: &mut Buffer,
    content: &str,
    attrs: Attrs<'static>,
) {
    buffer.set_text(font_system, content, attrs, Shaping::Advanced);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_and_text_symbols_should_not_split() {
        assert_eq!(split_emoji("Hello, world"), None);
        // ♥ without a selector stays in the text font, like ★ or ✦.
        assert_eq!(split_emoji("♥ ★ ✦"), None);
    }

    #[test]
    fn heart_with_selector_and_surrounding_text_should_split() {
        let runs = split_emoji("Hi ❤️ there").expect("emoji present");
        assert_eq!(runs, vec![("Hi ", false), ("❤️", true), (" there", false)]);
    }

    #[test]
    fn skin_tone_and_zwj_sequences_should_stay_together() {
        let runs = split_emoji("👍🏽x👨‍👩‍👧").expect("emoji present");
        assert_eq!(runs, vec![("👍🏽", true), ("x", false), ("👨‍👩‍👧", true)]);
    }

    #[test]
    fn default_emoji_need_no_selector() {
        let runs = split_emoji("ok✅").expect("emoji present");
        assert_eq!(runs, vec![("ok", false), ("✅", true)]);
    }
}
