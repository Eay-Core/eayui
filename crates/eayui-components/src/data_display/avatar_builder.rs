use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium};

#[cfg(doc)]
use super::AvatarDetailPopup;
use super::avatar::{
    AvatarBadge, AvatarDirection, AvatarFallback, AvatarImage, AvatarShape, AvatarSize,
    AvatarStatus, AvatarStyle, avatar_initials, portrait_seed_tint, resolve_avatar_style,
};
use crate::{BORDER_W, ControlSize, Icon};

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
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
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
            arena.hover_factor(Action::from_id(act))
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

        // Inner visual disc: real GPU texture when registered, else procedural silhouette.
        let inner_node = if let Some(img) = self.image.filter(|i| i.loaded) {
            if let Some(tex) = img.texture {
                use eayui_core::{BoxDecoration, DecorationImage, ImageFit};
                div()
                    .row()
                    .w(s.size)
                    .h(s.size)
                    .border(border_w, border_col)
                    .rounded(s.radius)
                    .clip()
                    .decoration(
                        BoxDecoration::new()
                            .image(DecorationImage::new(tex, ImageFit::Cover))
                            .border_radius(eayui_core::BorderRadius::all(s.radius)),
                    )
                    .build(arena)
            } else {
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
            }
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
            let lbl = if self.name.is_empty() {
                "Avatar"
            } else {
                self.name.as_ref()
            };
            wrapper =
                wrapper
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        lbl,
                    ));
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
