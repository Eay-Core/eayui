use std::borrow::Cow;

use eayui_core::{
    ActionId, BoxDecoration, EayTheme, NodeId, Rgba, UiArena, div, text, text_semibold,
};

use crate::{BORDER_W, Icon, IconKind, TINT_BANNER, TINT_BANNER_BORDER};

/// Semantic severity tone for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastTone {
    /// Informational notification using theme accent.
    #[default]
    Info,
    /// Positive / completed action notification.
    Success,
    /// Cautionary notification.
    Warning,
    /// Error / destructive notification.
    Danger,
}

/// Per-instance style overrides for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ToastStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override accent indicator / title colour.
    pub accent: Option<Rgba>,
    /// Override message body text colour.
    pub fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Fully resolved visual properties for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedToastStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Semantic accent bar & title colour.
    pub accent: Rgba,
    /// Message text colour.
    pub fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Pure style-resolution function for [`Toast`].
#[must_use]
pub fn resolve_toast_style(
    theme: &EayTheme,
    tone: ToastTone,
    overrides: ToastStyle,
) -> ResolvedToastStyle {
    let c = &theme.colors;
    let base_accent = match tone {
        ToastTone::Info => c.info,
        ToastTone::Success => c.success,
        ToastTone::Warning => c.warning,
        ToastTone::Danger => c.danger,
    };
    let accent = overrides.accent.unwrap_or(base_accent);

    ResolvedToastStyle {
        bg: overrides
            .bg
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER)),
        border: overrides
            .border
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER_BORDER)),
        accent,
        fg: overrides.fg.unwrap_or(c.text_secondary),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
    }
}

/// Semantic status notification with title, message, and optional dismiss button.
#[derive(Debug, Clone)]
pub struct Toast<'a> {
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    tone: ToastTone,
    on_dismiss: Option<ActionId>,
    width: Option<f32>,
    style: ToastStyle,
    decoration: Option<BoxDecoration>,
}

impl<'a> Toast<'a> {
    /// Creates a new informational [`Toast`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            tone: ToastTone::Info,
            on_dismiss: None,
            width: None,
            style: ToastStyle::default(),
            decoration: None,
        }
    }

    /// Sets the semantic [`ToastTone`] (`Info`, `Success`, `Warning`, `Danger`).
    #[must_use]
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attaches an optional dismiss action button.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Sets an explicit width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ToastStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a CSS/Flutter-style [`BoxDecoration`] on top of the toast surface.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Emits the toast notification into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_toast_style(theme, self.tone, self.style);
        let icon_kind = match self.tone {
            ToastTone::Info => IconKind::Info,
            ToastTone::Success => IconKind::Check,
            ToastTone::Warning | ToastTone::Danger => IconKind::AlertTriangle,
        };
        let icon_badge = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .w(24.0)
            .h(24.0)
            .bg(s.accent.with_alpha(0.14))
            .rounded(theme.radius.full)
            .child(
                Icon::new(icon_kind)
                    .size(13.0)
                    .color(s.accent)
                    .build(arena, theme),
            )
            .build(arena);

        let title_node = text_semibold(arena, self.title, s.accent, theme.type_scale.body);
        let msg_node = text(arena, self.message, s.fg, theme.type_scale.small);
        let copy = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .children([title_node, msg_node])
            .build(arena);

        let mut row_children = vec![icon_badge, copy];
        if let Some(dismiss_act) = self.on_dismiss {
            let dismiss_btn = div()
                .row()
                .items_center()
                .justify_center()
                .shrink_0()
                .w(26.0)
                .h(26.0)
                .rounded(theme.radius.sm)
                .hover_bg(theme.colors.hover)
                .on_click(dismiss_act)
                .child(
                    Icon::new(IconKind::Close)
                        .size(12.0)
                        .color(theme.colors.text_muted)
                        .build(arena, theme),
                )
                .build(arena);
            row_children.push(dismiss_btn);
        }

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.sm + 2.0)
            .p(s.padding)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.md)
            .children(row_children);

        if let Some(w) = self.width {
            root = root.w(w);
        }
        if let Some(deco) = self.decoration {
            root = root.decoration(deco);
        }

        root.build(arena)
    }
}
