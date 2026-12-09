//! Data and display components: [`Avatar`], [`AvatarGroup`], [`AvatarDetailPopup`],
//! [`Skeleton`], and [`DataTable`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, ControlSize, Icon, IconKind, Kbd};

pub use crate::data_table::{
    ColumnAlign, DataTable, DataTableStyle, ResolvedDataTableStyle, SortDirection, TableColumn,
    TableRow, compare_cell_values, paginate_slice, resolve_column_widths, resolve_data_table_style,
    sort_table_rows,
};

/// Default diameter/side lengths for [`Avatar`] per [`ControlSize`].
const AVATAR_SIZE_SM: f32 = 28.0;
const AVATAR_SIZE_MD: f32 = 36.0;
const AVATAR_SIZE_LG: f32 = 48.0;

/// Z-index layer for [`AvatarDetailPopup`] overlays (above modals and popovers).
pub const AVATAR_POPUP_Z_INDEX: i32 = 275;

// ---------------------------------------------------------------------------
// Avatar Suite (Avatar, AvatarImage, AvatarFallback, AvatarBadge,
// AvatarGroup, AvatarGroupCount, AvatarDetailPopup)
// ---------------------------------------------------------------------------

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

/// Image descriptor (`AvatarImage`) supporting pure-Rust GPU portrait rendering
/// with automatic fallback to [`AvatarFallback`] when `loaded` is `false`.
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
fn portrait_seed_tint(seed: &str, theme: &EayTheme) -> Rgba {
    let hash = seed
        .bytes()
        .fold(2166136261u32, |acc, b| acc.wrapping_mul(16777619) ^ b as u32);
    let palette = [
        Rgba::rgba8(59, 130, 246, 255),  // sky/blue
        Rgba::rgba8(16, 185, 129, 255),  // emerald
        Rgba::rgba8(139, 92, 246, 255),  // violet
        Rgba::rgba8(244, 63, 94, 255),   // rose
        Rgba::rgba8(245, 158, 11, 255),  // amber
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

/// Circular or rounded-square user avatar with optional [`AvatarImage`], [`AvatarFallback`],
/// [`AvatarBadge`], RTL direction, ring highlight, disable toggle, and smooth click-to-popup trigger.
#[derive(Debug, Clone)]
pub struct Avatar<'a> {
    name: Cow<'a, str>,
    size: ControlSize,
    avatar_size: Option<AvatarSize>,
    shape: AvatarShape,
    status: Option<AvatarStatus>,
    image: Option<AvatarImage<'a>>,
    fallback: Option<AvatarFallback<'a>>,
    badge: Option<AvatarBadge>,
    direction: AvatarDirection,
    ring_enabled: bool,
    ring_color: Option<Rgba>,
    disabled: bool,
    popup_enabled: bool,
    on_click: Option<ActionId>,
    style: AvatarStyle,
}

impl<'a> Avatar<'a> {
    /// Creates a new [`Avatar`] deriving fallback initials from `name`.
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            size: ControlSize::Md,
            avatar_size: None,
            shape: AvatarShape::Circle,
            status: None,
            image: None,
            fallback: None,
            badge: None,
            direction: AvatarDirection::Ltr,
            ring_enabled: false,
            ring_color: None,
            disabled: false,
            popup_enabled: true,
            on_click: None,
            style: AvatarStyle::default(),
        }
    }

    /// Sets the avatar size tier via [`ControlSize`] (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the shadcn/ui [`AvatarSize`] token (`Sm` = 24px, `Default` = 32px, `Lg` = 40px).
    #[must_use]
    pub const fn avatar_size(mut self, size: AvatarSize) -> Self {
        self.avatar_size = Some(size);
        self
    }

    /// Overrides the avatar diameter in logical pixels (e.g. `64.0` for detail popups).
    #[must_use]
    pub fn custom_size(mut self, px: f32) -> Self {
        self.style.size = Some(px.max(16.0));
        self
    }

    /// Sets the avatar shape (`Circle` or `RoundedSquare`).
    #[must_use]
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Attaches a semantic status indicator dot.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Attaches an [`AvatarImage`] layer (falls back to [`AvatarFallback`] when `loaded == false`).
    #[must_use]
    pub fn image(mut self, image: AvatarImage<'a>) -> Self {
        self.image = Some(image);
        self
    }

    /// Configures an explicit [`AvatarFallback`] label and optional custom colours.
    #[must_use]
    pub fn fallback(mut self, fallback: AvatarFallback<'a>) -> Self {
        self.fallback = Some(fallback);
        self
    }

    /// Attaches a customizable [`AvatarBadge`] (supports custom colors and GPU vector icons).
    #[must_use]
    pub const fn badge(mut self, badge: AvatarBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// Sets layout direction (`Ltr` places badge bottom-right; `Rtl` places badge bottom-left).
    #[must_use]
    pub const fn direction(mut self, direction: AvatarDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Enables or disables an outer highlight ring (useful in groups or custom themes).
    #[must_use]
    pub const fn ring(mut self, enabled: bool) -> Self {
        self.ring_enabled = enabled;
        self
    }

    /// Sets a custom outer ring colour and enables the ring.
    #[must_use]
    pub const fn ring_color(mut self, color: Rgba) -> Self {
        self.ring_enabled = true;
        self.ring_color = Some(color);
        self
    }

    /// Sets a custom background fill colour.
    #[must_use]
    pub const fn bg(mut self, color: Rgba) -> Self {
        self.style.bg = Some(color);
        self
    }

    /// Sets a custom foreground text colour.
    #[must_use]
    pub const fn fg(mut self, color: Rgba) -> Self {
        self.style.fg = Some(color);
        self
    }

    /// Disables pointer interaction and dims the avatar when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables or disables click-to-view popup interaction while keeping full visual opacity.
    #[must_use]
    pub const fn popup_enabled(mut self, enabled: bool) -> Self {
        self.popup_enabled = enabled;
        self
    }

    /// Registers a click [`ActionId`] (for opening [`AvatarDetailPopup`] or dropdown menus).
    #[must_use]
    pub const fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AvatarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the avatar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut s = resolve_avatar_style(theme, self.size, self.shape, self.status, self.style);
        if let Some(av_sz) = self.avatar_size {
            if self.style.size.is_none() {
                s.size = av_sz.px();
            }
            if self.style.font_size.is_none() {
                s.font_size = av_sz.font_size(theme);
            }
            s.status_size = av_sz.badge_px();
        }
        if self.style.size.is_some() && self.style.font_size.is_none() {
            s.font_size = (s.size * 0.36).clamp(10.0, 26.0);
        }

        let interactive = !self.disabled && self.popup_enabled && self.on_click.is_some();
        let hover_t = if let Some(act) = self.on_click.filter(|_| interactive) {
            arena.hover_factor(act)
        } else {
            0.0
        };

        let border_w = if self.ring_enabled { 2.0 } else { BORDER_W };
        let border_col = if self.ring_enabled {
            self.ring_color.unwrap_or(theme.colors.canvas)
        } else if hover_t > 0.01 {
            theme.colors.accent.with_alpha(0.55 + 0.45 * hover_t)
        } else {
            s.border
        };

        // Inner visual disc (clipped to circle/rounded-square so portrait silhouette stays crisp).
        let inner_node = if let Some(img) = self.image.filter(|i| i.loaded) {
            let seed = if img.src.is_empty() {
                self.name.as_ref()
            } else {
                img.src.as_ref()
            };
            let accent = img
                .tint
                .or(self.style.bg)
                .unwrap_or_else(|| portrait_seed_tint(seed, theme));
            let bg_fill = Rgba {
                r: theme.colors.surface.r * 0.65 + accent.r * 0.35,
                g: theme.colors.surface.g * 0.65 + accent.g * 0.35,
                b: theme.colors.surface.b * 0.65 + accent.b * 0.35,
                a: 1.0,
            };
            let head_d = (s.size * 0.34).max(7.0);
            let head_top = s.size * 0.20;
            let head_left = (s.size - head_d) * 0.5;
            let body_w = (s.size * 0.68).max(14.0);
            let body_h = (s.size * 0.42).max(9.0);
            let body_left = (s.size - body_w) * 0.5;
            let body_top = s.size * 0.59;
            let figure_col = accent.with_alpha(0.88);
            let highlight_col = Rgba::rgba8(255, 255, 255, 255).with_alpha(0.22);

            let sheen = div()
                .absolute()
                .inset(Some(-s.size * 0.22), None, None, Some(-s.size * 0.14))
                .w(s.size * 0.72)
                .h(s.size * 0.72)
                .bg(highlight_col)
                .rounded(theme.radius.full)
                .build(arena);
            let head = div()
                .absolute()
                .inset(Some(head_top), None, None, Some(head_left))
                .w(head_d)
                .h(head_d)
                .bg(figure_col)
                .rounded(theme.radius.full)
                .build(arena);
            let shoulders = div()
                .absolute()
                .inset(Some(body_top), None, None, Some(body_left))
                .w(body_w)
                .h(body_h)
                .bg(figure_col)
                .rounded(theme.radius.full)
                .build(arena);

            div()
                .row()
                .w(s.size)
                .h(s.size)
                .bg(bg_fill)
                .border(border_w, border_col)
                .rounded(s.radius)
                .clip()
                .children([sheen, shoulders, head])
                .build(arena)
        } else {
            let (fb_text, fb_bg, fb_fg) = if let Some(fb) = self.fallback {
                (
                    fb.label.into_owned(),
                    fb.bg.unwrap_or(s.bg),
                    fb.fg.unwrap_or(s.fg),
                )
            } else {
                (avatar_initials(self.name.as_ref()), s.bg, s.fg)
            };
            let txt = text_medium(arena, fb_text, fb_fg, s.font_size);
            div()
                .row()
                .items_center()
                .justify_center()
                .w(s.size)
                .h(s.size)
                .bg(fb_bg)
                .border(border_w, border_col)
                .rounded(s.radius)
                .child(txt)
                .build(arena)
        };

        let mut wrapper = div()
            .row()
            .w(s.size)
            .h(s.size)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(s.radius)
            .opacity(if self.disabled { 0.45 } else { 1.0 })
            .child(inner_node);

        if hover_t > 0.01 {
            wrapper = wrapper.translate(0.0, -1.5 * hover_t);
        }

        if let Some(act) = self.on_click.filter(|_| interactive) {
            wrapper = wrapper.on_click(act);
        }

        // Badge layer (custom AvatarBadge takes precedence over AvatarStatus dot).
        let is_rtl = self.direction == AvatarDirection::Rtl;
        if let Some(badge) = self.badge {
            let has_icon = badge.icon.is_some();
            let b_size = badge.size.unwrap_or_else(|| {
                if has_icon {
                    (s.size * 0.38).clamp(13.0, 20.0)
                } else {
                    s.status_size.max(9.0)
                }
            });
            let b_bg = badge.bg.unwrap_or(theme.colors.accent);
            let b_fg = badge.fg.unwrap_or(theme.colors.on_accent);
            let b_ring = badge.ring_color.unwrap_or(theme.colors.canvas);
            let mut b_div = div()
                .row()
                .absolute()
                .inset(
                    None,
                    if is_rtl { None } else { Some(-1.0) },
                    Some(-1.0),
                    if is_rtl { Some(-1.0) } else { None },
                )
                .w(b_size)
                .h(b_size)
                .items_center()
                .justify_center()
                .bg(b_bg)
                .border(1.5, b_ring)
                .rounded(theme.radius.full);
            if let Some(ic) = badge.icon {
                let ic_node = Icon::new(ic)
                    .size((b_size * 0.58).max(8.0))
                    .color(b_fg)
                    .build(arena, theme);
                b_div = b_div.child(ic_node);
            }
            wrapper = wrapper.child(b_div.build(arena));
        } else if let Some(st_color) = s.status_color {
            let dot = div()
                .absolute()
                .inset(
                    None,
                    if is_rtl { None } else { Some(0.0) },
                    Some(0.0),
                    if is_rtl { Some(0.0) } else { None },
                )
                .w(s.status_size)
                .h(s.status_size)
                .bg(st_color)
                .border(1.5, theme.colors.canvas)
                .rounded(theme.radius.full)
                .build(arena);
            wrapper = wrapper.child(dot);
        }

        wrapper.build(arena)
    }
}

/// Trailing count or icon circle (`AvatarGroupCount`) displayed at the end of an [`AvatarGroup`].
#[derive(Debug, Clone)]
pub struct AvatarGroupCount<'a> {
    label: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    size: AvatarSize,
    custom_size: Option<f32>,
    bg: Option<Rgba>,
    fg: Option<Rgba>,
    ring_color: Option<Rgba>,
    on_click: Option<ActionId>,
}

impl<'a> AvatarGroupCount<'a> {
    /// Creates a numeric/text count indicator (e.g. `"+3"`).
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            size: AvatarSize::Default,
            custom_size: None,
            bg: None,
            fg: None,
            ring_color: None,
            on_click: None,
        }
    }

    /// Creates an icon-based group overflow indicator (e.g. `IconKind::Plus`).
    #[must_use]
    pub const fn icon(icon: IconKind) -> Self {
        Self {
            label: None,
            icon: Some(icon),
            size: AvatarSize::Default,
            custom_size: None,
            bg: None,
            fg: None,
            ring_color: None,
            on_click: None,
        }
    }

    /// Matches the diameter of the group's [`AvatarSize`].
    #[must_use]
    pub const fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the count circle diameter in logical pixels.
    #[must_use]
    pub fn custom_size(mut self, px: f32) -> Self {
        self.custom_size = Some(px.max(16.0));
        self
    }

    /// Sets custom fill colour.
    #[must_use]
    pub const fn bg(mut self, color: Rgba) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets custom text/icon colour.
    #[must_use]
    pub const fn fg(mut self, color: Rgba) -> Self {
        self.fg = Some(color);
        self
    }

    /// Sets the cutout border ring colour.
    #[must_use]
    pub const fn ring_color(mut self, color: Rgba) -> Self {
        self.ring_color = Some(color);
        self
    }

    /// Registers a click [`ActionId`].
    #[must_use]
    pub const fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Emits the count circle node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let d = self.custom_size.unwrap_or_else(|| self.size.px());
        let bg = self.bg.unwrap_or(c.elevated);
        let fg = self.fg.unwrap_or(c.text_muted);
        let ring = self.ring_color.unwrap_or(c.canvas);

        let content = if let Some(ic) = self.icon {
            Icon::new(ic)
                .size((d * 0.45).clamp(10.0, 18.0))
                .color(fg)
                .build(arena, theme)
        } else {
            let lbl = self.label.unwrap_or_else(|| Cow::Borrowed("+"));
            text_medium(arena, lbl, fg, self.size.font_size(theme))
        };

        let mut pill = div()
            .row()
            .w(d)
            .h(d)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(bg)
            .border(2.0, ring)
            .rounded(theme.radius.full)
            .child(content);
        if let Some(act) = self.on_click {
            pill = pill.hover_bg(c.hover).on_click(act);
        }
        pill.build(arena)
    }
}

/// Overlapping horizontal stack of [`Avatar`] items with optional trailing [`AvatarGroupCount`].
#[derive(Debug, Clone)]
pub struct AvatarGroup {
    items: Vec<NodeId>,
    count: Option<NodeId>,
    item_size: f32,
    overlap: f32,
    direction: AvatarDirection,
}

impl AvatarGroup {
    /// Creates an [`AvatarGroup`] from pre-built [`Avatar`] nodes.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
            count: None,
            item_size: AvatarSize::Default.px(),
            overlap: 8.0,
            direction: AvatarDirection::Ltr,
        }
    }

    /// Sets the diameter matching the member avatars (default `32px`).
    #[must_use]
    pub fn item_size(mut self, px: f32) -> Self {
        self.item_size = px.max(16.0);
        self
    }

    /// Sets the overlap offset in logical pixels between consecutive avatars (default `8px`).
    #[must_use]
    pub fn overlap(mut self, px: f32) -> Self {
        self.overlap = px.max(0.0);
        self
    }

    /// Appends a trailing [`AvatarGroupCount`] node to the group.
    #[must_use]
    pub const fn count(mut self, count_node: NodeId) -> Self {
        self.count = Some(count_node);
        self
    }

    /// Sets layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: AvatarDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the overlapping avatar group into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut all = self.items;
        if let Some(cnt) = self.count {
            all.push(cnt);
        }
        if all.is_empty() {
            return div().row().build(arena);
        }

        let n = all.len();
        let step = (self.item_size - self.overlap).max(8.0);
        let total_w = self.item_size + (n.saturating_sub(1) as f32) * step;
        let is_rtl = self.direction == AvatarDirection::Rtl;

        let mut slots = Vec::with_capacity(n);
        for (idx, child) in all.into_iter().enumerate() {
            let visual_idx = if is_rtl { n - 1 - idx } else { idx };
            let left = visual_idx as f32 * step;
            let slot = div()
                .row()
                .absolute()
                .inset(Some(0.0), None, None, Some(left))
                .w(self.item_size)
                .h(self.item_size)
                .z_index((idx as i32) + 1)
                .child(child)
                .build(arena);
            slots.push(slot);
        }

        div()
            .row()
            .w(total_w)
            .min_w(total_w)
            .h(self.item_size)
            .min_h(self.item_size)
            .shrink_0()
            .children(slots)
            .build(arena)
    }
}

/// Smooth GPU spring-animated detail popup card launched when clicking an interactive [`Avatar`].
///
/// Always pass `open` every frame so both opening and closing transitions animate seamlessly
/// via `arena.animate_spring`. Returns `None` once fully closed (`progress < 0.01`).
#[derive(Debug, Clone)]
pub struct AvatarDetailPopup<'a> {
    id: u64,
    open: bool,
    name: Cow<'a, str>,
    handle: Cow<'a, str>,
    role: Cow<'a, str>,
    bio: Cow<'a, str>,
    status_label: Cow<'a, str>,
    status_tone: BadgeTone,
    avatar_preview: NodeId,
    properties: Vec<(Cow<'a, str>, Cow<'a, str>)>,
    footer_actions: Vec<NodeId>,
    on_dismiss: ActionId,
    dismiss_on_scrim: bool,
}

impl<'a> AvatarDetailPopup<'a> {
    /// Creates a new [`AvatarDetailPopup`] displaying `avatar_preview` and profile details.
    #[must_use]
    pub fn new(
        open: bool,
        name: impl Into<Cow<'a, str>>,
        handle: impl Into<Cow<'a, str>>,
        avatar_preview: NodeId,
        on_dismiss: ActionId,
    ) -> Self {
        Self {
            id: 0xA7A7_0001,
            open,
            name: name.into(),
            handle: handle.into(),
            role: Cow::Borrowed("Member"),
            bio: Cow::Borrowed(""),
            status_label: Cow::Borrowed("Active"),
            status_tone: BadgeTone::Success,
            avatar_preview,
            properties: Vec::new(),
            footer_actions: Vec::new(),
            on_dismiss,
            dismiss_on_scrim: true,
        }
    }

    /// Sets the animation spring identity key.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sets the user's role badge text.
    #[must_use]
    pub fn role(mut self, role: impl Into<Cow<'a, str>>) -> Self {
        self.role = role.into();
        self
    }

    /// Sets the short bio or description text.
    #[must_use]
    pub fn bio(mut self, bio: impl Into<Cow<'a, str>>) -> Self {
        self.bio = bio.into();
        self
    }

    /// Sets the status pill text and semantic [`BadgeTone`].
    #[must_use]
    pub fn status(mut self, label: impl Into<Cow<'a, str>>, tone: BadgeTone) -> Self {
        self.status_label = label.into();
        self.status_tone = tone;
        self
    }

    /// Adds a key-value custom property pill displayed in the detail grid.
    #[must_use]
    pub fn property(
        mut self,
        key: impl Into<Cow<'a, str>>,
        value: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.properties.push((key.into(), value.into()));
        self
    }

    /// Appends interactive footer buttons/toggles inside the popup.
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer_actions.extend(actions);
        self
    }

    /// Controls whether clicking the dimmed backdrop dismisses the popup (default `true`).
    #[must_use]
    pub const fn dismiss_on_scrim(mut self, enabled: bool) -> Self {
        self.dismiss_on_scrim = enabled;
        self
    }

    /// Emits the spring-animated popup overlay if open or still animating out; returns `None` when settled closed.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
        let target = if self.open { 1.0 } else { 0.0 };
        let anim_key = 0xA7A7_9000_0000_0000 ^ self.id;
        let t = arena.animate_spring(anim_key, target).clamp(0.0, 1.0);
        if !self.open && t < 0.015 {
            return None;
        }

        let c = &theme.colors;
        let close_btn = div()
            .row()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(self.on_dismiss)
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            )
            .build(arena);

        let name_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([
                text_semibold(arena, self.name, c.text, theme.type_scale.heading),
                Badge::new(self.role)
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
            ])
            .build(arena);

        let handle_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([
                text_mono(arena, self.handle, c.text_muted, theme.type_scale.caption),
                Badge::new(self.status_label)
                    .tone(self.status_tone)
                    .build(arena, theme),
            ])
            .build(arena);

        let title_col = div()
            .col()
            .grow(1.0)
            .gap(4.0)
            .children([name_row, handle_row])
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.md)
            .children([self.avatar_preview, title_col, close_btn])
            .build(arena);

        let mut card_children = vec![header];
        if !self.bio.is_empty() {
            card_children.push(text(arena, self.bio, c.text_muted, theme.type_scale.small));
        }

        if !self.properties.is_empty() {
            card_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
            let mut prop_rows = Vec::new();
            for chunk in self.properties.chunks(2) {
                let mut row_items = Vec::new();
                for (k, v) in chunk {
                    let cell = div()
                        .col()
                        .grow(1.0)
                        .gap(2.0)
                        .px(10.0)
                        .py(8.0)
                        .bg(c.canvas)
                        .border(BORDER_W, c.border)
                        .rounded(theme.radius.sm)
                        .children([
                            text(arena, k.clone(), c.text_muted, theme.type_scale.caption),
                            text_medium(arena, v.clone(), c.text, theme.type_scale.small),
                        ])
                        .build(arena);
                    row_items.push(cell);
                }
                prop_rows.push(
                    div()
                        .row()
                        .w_full()
                        .gap(theme.space.xs)
                        .children(row_items)
                        .build(arena),
                );
            }
            card_children.push(
                div()
                    .col()
                    .w_full()
                    .gap(theme.space.xs)
                    .children(prop_rows)
                    .build(arena),
            );
        }

        card_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
        let esc_hint = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Kbd::new("Esc").build(arena, theme),
                text(arena, "to close", c.text_muted, theme.type_scale.caption),
            ])
            .build(arena);
        let right_actions = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(self.footer_actions)
            .build(arena);
        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([esc_hint, right_actions])
            .build(arena);
        card_children.push(footer);

        let slide_y = (1.0 - t) * 18.0;
        let card = div()
            .col()
            .w(420.0)
            .gap(theme.space.md)
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .shadow_lg()
            .opacity(t)
            .translate(0.0, slide_y)
            .z_index(AVATAR_POPUP_Z_INDEX + 1)
            .children(card_children)
            .build(arena);

        let centered = div()
            .row()
            .absolute()
            .inset(Some(110.0), Some(0.0), None, Some(0.0))
            .px(theme.space.xl)
            .z_index(AVATAR_POPUP_Z_INDEX + 1)
            .child(div().grow(1.0).build(arena))
            .child(card)
            .child(div().grow(1.0).build(arena))
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(Rgba::rgba8(0, 0, 0, 255).with_alpha(0.56 * t))
            .z_index(AVATAR_POPUP_Z_INDEX);
        if self.dismiss_on_scrim && self.open {
            scrim = scrim.on_click(self.on_dismiss);
        }

        Some(
            div()
                .absolute()
                .inset_all(0.0)
                .z_index(AVATAR_POPUP_Z_INDEX)
                .children([scrim.build(arena), centered])
                .build(arena),
        )
    }
}

// ---------------------------------------------------------------------------
// Skeleton
// ---------------------------------------------------------------------------

/// Preset shape for a [`Skeleton`] loading placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkeletonShape {
    /// Rectangular content block (`radius.md`).
    #[default]
    Block,
    /// Thin text-line placeholder (`radius.sm`).
    Line,
    /// Circular avatar/icon placeholder (`radius.full`).
    Circle,
}

/// Per-instance style overrides for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SkeletonStyle {
    /// Override placeholder fill colour (defaults to `theme.colors.elevated`).
    pub bg: Option<Rgba>,
    /// Override optional subtle border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSkeletonStyle {
    /// Placeholder fill colour.
    pub bg: Rgba,
    /// Optional subtle border colour.
    pub border: Option<Rgba>,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Skeleton`].
#[must_use]
pub fn resolve_skeleton_style(
    theme: &EayTheme,
    shape: SkeletonShape,
    overrides: SkeletonStyle,
) -> ResolvedSkeletonStyle {
    let default_radius = match shape {
        SkeletonShape::Block => theme.radius.md,
        SkeletonShape::Line => theme.radius.sm,
        SkeletonShape::Circle => theme.radius.full,
    };
    ResolvedSkeletonStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border,
        radius: overrides.radius.unwrap_or(default_radius),
    }
}

/// Loading placeholder block, line, or circle using `theme.colors.elevated`.
#[derive(Debug, Clone, Copy)]
pub struct Skeleton {
    shape: SkeletonShape,
    width: f32,
    height: f32,
    style: SkeletonStyle,
}

impl Skeleton {
    /// Creates a rectangular block [`Skeleton`] with explicit `width` and `height`.
    #[must_use]
    pub fn block(width: f32, height: f32) -> Self {
        Self {
            shape: SkeletonShape::Block,
            width: width.max(4.0),
            height: height.max(4.0),
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a text-line [`Skeleton`] with `width` and default `12px` height.
    #[must_use]
    pub fn line(width: f32) -> Self {
        Self {
            shape: SkeletonShape::Line,
            width: width.max(8.0),
            height: 12.0,
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a circular [`Skeleton`] with `diameter`.
    #[must_use]
    pub fn circle(diameter: f32) -> Self {
        let d = diameter.max(8.0);
        Self {
            shape: SkeletonShape::Circle,
            width: d,
            height: d,
            style: SkeletonStyle::default(),
        }
    }

    /// Overrides the placeholder height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(4.0);
        self
    }

    /// Overrides the corner radius in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.style.radius = Some(radius);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SkeletonStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the skeleton node into `arena` with subtle live shimmer modulation.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_skeleton_style(theme, self.shape, self.style);
        arena.wants_continuous_frame = true;
        // Smooth sine shimmer between `bg` and `theme.colors.hover` (inspired by eay-workspace Shimmer).
        let pulse = ((arena.elapsed_secs * 2.6).sin() * 0.5 + 0.5) * 0.55;
        let hi = theme.colors.hover;
        let shimmer_bg = Rgba {
            r: s.bg.r + (hi.r - s.bg.r) * pulse,
            g: s.bg.g + (hi.g - s.bg.g) * pulse,
            b: s.bg.b + (hi.b - s.bg.b) * pulse,
            a: s.bg.a,
        };
        let mut node = div()
            .w(self.width)
            .h(self.height)
            .bg(shimmer_bg)
            .rounded(s.radius);
        if let Some(border) = s.border {
            node = node.border(BORDER_W, border);
        }
        node.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_initials_should_handle_single_multi_and_empty_names() {
        assert_eq!(avatar_initials("Ada Lovelace"), "AL");
        assert_eq!(avatar_initials("Grace Brewster Hopper"), "GH");
        assert_eq!(avatar_initials("rust"), "RU");
        assert_eq!(avatar_initials("   "), "?");
    }

    #[test]
    fn avatar_style_should_resolve_shape_and_status_dot() {
        let t = EayTheme::dark();
        let circle = resolve_avatar_style(
            &t,
            ControlSize::Md,
            AvatarShape::Circle,
            Some(AvatarStatus::Online),
            AvatarStyle::default(),
        );
        assert_eq!(circle.radius, t.radius.full);
        assert_eq!(circle.status_color, Some(t.colors.success));

        let square = resolve_avatar_style(
            &t,
            ControlSize::Lg,
            AvatarShape::RoundedSquare,
            Some(AvatarStatus::Busy),
            AvatarStyle::default(),
        );
        assert_eq!(square.radius, t.radius.md);
        assert_eq!(square.status_color, Some(t.colors.danger));
    }

    #[test]
    fn skeleton_should_use_elevated_fill_and_shape_radii() {
        let t = EayTheme::dark();
        let circle = resolve_skeleton_style(&t, SkeletonShape::Circle, SkeletonStyle::default());
        assert_eq!(circle.bg, t.colors.elevated);
        assert_eq!(circle.radius, t.radius.full);

        let line = resolve_skeleton_style(&t, SkeletonShape::Line, SkeletonStyle::default());
        assert_eq!(line.radius, t.radius.sm);
    }
}
