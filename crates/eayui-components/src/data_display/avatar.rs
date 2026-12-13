use std::borrow::Cow;

use eayui_core::{EayTheme, Rgba};

#[cfg(doc)]
use super::{Avatar, AvatarGroup};
use crate::{ControlSize, IconKind};

/// Default diameter/side lengths for [`super::Avatar`] per [`ControlSize`].
const AVATAR_SIZE_SM: f32 = 28.0;
const AVATAR_SIZE_MD: f32 = 36.0;
const AVATAR_SIZE_LG: f32 = 48.0;

/// Official shadcn/ui Avatar size tokens (`"sm" | "default" | "lg"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    /// Small avatar (`24px`).
    Sm,
    /// Default avatar (`32px`).
    #[default]
    Default,
    /// Large avatar (`40px`).
    Lg,
}

impl AvatarSize {
    /// Returns the diameter in logical pixels for this size tier.
    #[must_use]
    pub const fn px(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Default => 32.0,
            Self::Lg => 40.0,
        }
    }

    /// Returns the badge diameter in logical pixels paired with this avatar size.
    #[must_use]
    pub const fn badge_px(self) -> f32 {
        match self {
            Self::Sm => 9.0,
            Self::Default => 11.0,
            Self::Lg => 13.0,
        }
    }

    /// Returns the fallback initials font size for this tier.
    #[must_use]
    pub fn font_size(self, theme: &EayTheme) -> f32 {
        match self {
            Self::Sm => (theme.type_scale.caption - 1.0).max(9.0),
            Self::Default => theme.type_scale.caption,
            Self::Lg => theme.type_scale.small,
        }
    }
}

/// Reading/layout direction for [`Avatar`] badges and [`AvatarGroup`] stacking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarDirection {
    /// Left-to-right layout (`dir="ltr"`): badge at bottom-right.
    #[default]
    Ltr,
    /// Right-to-left layout (`dir="rtl"`): badge at bottom-left and mirrored group order.
    Rtl,
}

/// Shape of an [`Avatar`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarShape {
    /// Circular badge (`radius.full`).
    #[default]
    Circle,
    /// Rounded-square badge (`radius.md`).
    RoundedSquare,
}

/// Optional presence/status dot rendered on the corner of an [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarStatus {
    /// Active / online (`theme.colors.success`).
    Online,
    /// Idle / away (`theme.colors.warning`).
    Away,
    /// Busy / do not disturb (`theme.colors.danger`).
    Busy,
    /// Offline / inactive (`theme.colors.text_muted`).
    Offline,
}

/// Image descriptor (`AvatarImage`) supporting GPU texture portraits or procedural
/// silhouettes, with automatic fallback to [`AvatarFallback`] when `loaded` is `false`.
#[derive(Debug, Clone)]
pub struct AvatarImage<'a> {
    /// Source identifier or URL (used as semantic seed for procedural portrait tone).
    pub src: Cow<'a, str>,
    /// Accessible alt label describing the avatar subject.
    pub alt: Cow<'a, str>,
    /// When `false`, simulates an unloaded/failed image so [`AvatarFallback`] renders instead.
    pub loaded: bool,
    /// Optional custom accent tint behind the procedural GPU portrait.
    pub tint: Option<Rgba>,
    /// Optional registered [`eayui_core::ImageId`] (PNG/JPEG decoded via [`eayui_core::decode_rgba8`]).
    pub texture: Option<eayui_core::ImageId>,
}

impl<'a> AvatarImage<'a> {
    /// Creates an [`AvatarImage`] with `src` and `alt`, defaulting to `loaded: true`.
    #[must_use]
    pub fn new(src: impl Into<Cow<'a, str>>, alt: impl Into<Cow<'a, str>>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            loaded: true,
            tint: None,
            texture: None,
        }
    }

    /// Sets whether the image is loaded (`true`) or should fall back to [`AvatarFallback`] (`false`).
    #[must_use]
    pub const fn loaded(mut self, loaded: bool) -> Self {
        self.loaded = loaded;
        self
    }

    /// Overrides the portrait backdrop accent tint.
    #[must_use]
    pub const fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Binds a GPU texture already registered in [`eayui_core::UiArena::images`].
    #[must_use]
    pub const fn texture(mut self, id: eayui_core::ImageId) -> Self {
        self.texture = Some(id);
        self
    }

    /// Decodes `bytes` (PNG/JPEG), registers under `id`, and returns a textured avatar image.
    pub fn from_encoded(
        arena: &mut eayui_core::UiArena,
        id: eayui_core::ImageId,
        bytes: &[u8],
        alt: impl Into<Cow<'a, str>>,
    ) -> Result<Self, eayui_core::ImageDecodeError> {
        let (w, h, pixels) = eayui_core::decode_rgba8(bytes)?;
        arena.images.insert(id, w, h, pixels);
        Ok(Self {
            src: Cow::Borrowed(""),
            alt: alt.into(),
            loaded: true,
            tint: None,
            texture: Some(id),
        })
    }
}

/// Fallback text container (`AvatarFallback`) rendered when no loaded [`AvatarImage`] is shown.
#[derive(Debug, Clone)]
pub struct AvatarFallback<'a> {
    /// Explicit initials or short text (e.g. `"CN"`).
    pub label: Cow<'a, str>,
    /// Optional custom fallback background colour.
    pub bg: Option<Rgba>,
    /// Optional custom fallback foreground colour.
    pub fg: Option<Rgba>,
}

impl<'a> AvatarFallback<'a> {
    /// Creates an [`AvatarFallback`] with explicit `label` initials.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            bg: None,
            fg: None,
        }
    }

    /// Sets a custom background fill colour for the fallback surface.
    #[must_use]
    pub const fn bg(mut self, bg: Rgba) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Sets a custom text foreground colour for the fallback initials.
    #[must_use]
    pub const fn fg(mut self, fg: Rgba) -> Self {
        self.fg = Some(fg);
        self
    }
}

/// Corner badge indicator (`AvatarBadge`) positioned at bottom-right (LTR) or bottom-left (RTL),
/// supporting custom colors, custom diameter, and optional GPU vector [`IconKind`].
#[derive(Debug, Clone, Copy, Default)]
pub struct AvatarBadge {
    /// Custom fill colour (defaults to `theme.colors.accent`).
    pub bg: Option<Rgba>,
    /// Custom icon foreground colour (defaults to `theme.colors.on_accent`).
    pub fg: Option<Rgba>,
    /// Optional GPU vector icon rendered inside the badge (e.g. `IconKind::Plus`).
    pub icon: Option<IconKind>,
    /// Optional custom badge diameter in logical pixels.
    pub size: Option<f32>,
    /// Optional cutout ring colour around the badge (defaults to `theme.colors.canvas`).
    pub ring_color: Option<Rgba>,
}

impl AvatarBadge {
    /// Creates a new solid [`AvatarBadge`] using the theme accent colour.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bg: None,
            fg: None,
            icon: None,
            size: None,
            ring_color: None,
        }
    }

    /// Creates an [`AvatarBadge`] displaying a crisp GPU vector `icon`.
    #[must_use]
    pub const fn with_icon(icon: IconKind) -> Self {
        Self {
            bg: None,
            fg: None,
            icon: Some(icon),
            size: None,
            ring_color: None,
        }
    }

    /// Sets a custom background fill colour (e.g. emerald green for online).
    #[must_use]
    pub const fn bg(mut self, color: Rgba) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets a custom icon foreground colour.
    #[must_use]
    pub const fn fg(mut self, color: Rgba) -> Self {
        self.fg = Some(color);
        self
    }

    /// Sets an optional GPU vector icon inside the badge.
    #[must_use]
    pub const fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Overrides the badge diameter in logical pixels.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// Overrides the outer cutout ring colour around the badge.
    #[must_use]
    pub const fn ring_color(mut self, color: Rgba) -> Self {
        self.ring_color = Some(color);
        self
    }
}

/// Extracts up to two uppercase initials from a display name or handle.
#[must_use]
pub fn avatar_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.is_empty()).collect();
    match words.as_slice() {
        [] => "?".to_string(),
        [single] => single
            .chars()
            .take(2)
            .flat_map(char::to_uppercase)
            .collect(),
        [first, .., last] => {
            let mut out = String::with_capacity(2);
            if let Some(c) = first.chars().next() {
                out.extend(c.to_uppercase());
            }
            if let Some(c) = last.chars().next() {
                out.extend(c.to_uppercase());
            }
            out
        }
    }
}

/// Deterministically derives a clean monochrome/slate portrait tint from a seed string.
pub(super) fn portrait_seed_tint(seed: &str, theme: &EayTheme) -> Rgba {
    let hash = seed.bytes().fold(2166136261u32, |acc, b| {
        acc.wrapping_mul(16777619) ^ b as u32
    });
    let palette = [
        Rgba::rgba8(59, 130, 246, 255), // sky/blue
        Rgba::rgba8(16, 185, 129, 255), // emerald
        Rgba::rgba8(139, 92, 246, 255), // violet
        Rgba::rgba8(244, 63, 94, 255),  // rose
        Rgba::rgba8(245, 158, 11, 255), // amber
        theme.colors.accent,
    ];
    palette[(hash as usize) % palette.len()]
}

/// Per-instance style overrides for [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AvatarStyle {
    /// Override avatar background colour.
    pub bg: Option<Rgba>,
    /// Override initials text colour.
    pub fg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override side length in logical pixels.
    pub size: Option<f32>,
    /// Override initials font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAvatarStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Initials text colour.
    pub fg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Side length in logical pixels.
    pub size: f32,
    /// Initials font size in logical pixels.
    pub font_size: f32,
    /// Status dot colour when `status` is `Some(_)`.
    pub status_color: Option<Rgba>,
    /// Status dot diameter in logical pixels.
    pub status_size: f32,
}

/// Pure style-resolution function for [`Avatar`].
#[must_use]
pub fn resolve_avatar_style(
    theme: &EayTheme,
    size: ControlSize,
    shape: AvatarShape,
    status: Option<AvatarStatus>,
    overrides: AvatarStyle,
) -> ResolvedAvatarStyle {
    let c = &theme.colors;
    let (default_size, default_font, status_size) = match size {
        ControlSize::Sm => (AVATAR_SIZE_SM, theme.type_scale.caption, 8.0),
        ControlSize::Md => (AVATAR_SIZE_MD, theme.type_scale.small, 10.0),
        ControlSize::Lg => (AVATAR_SIZE_LG, theme.type_scale.label, 12.0),
    };

    let default_radius = match shape {
        AvatarShape::Circle => theme.radius.full,
        AvatarShape::RoundedSquare => theme.radius.md,
    };

    let status_color = status.map(|st| match st {
        AvatarStatus::Online => c.success,
        AvatarStatus::Away => c.warning,
        AvatarStatus::Busy => c.danger,
        AvatarStatus::Offline => c.text_muted,
    });

    ResolvedAvatarStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        fg: overrides.fg.unwrap_or(c.text),
        border: overrides.border.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(default_radius),
        size: overrides.size.unwrap_or(default_size),
        font_size: overrides.font_size.unwrap_or(default_font),
        status_color,
        status_size,
    }
}
