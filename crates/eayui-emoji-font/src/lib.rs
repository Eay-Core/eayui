//! Noto Color Emoji for web builds of `eayui`, used through its `color-emoji` feature.
#![deny(missing_docs)]

/// The complete font file (CBDT bitmaps). Its family name is `Noto Color Emoji`.
pub const NOTO_COLOR_EMOJI: &[u8] = include_bytes!("NotoColorEmoji.ttf");
