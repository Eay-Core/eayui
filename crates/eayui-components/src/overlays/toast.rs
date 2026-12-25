use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BoxDecoration, CursorStyle, EayTheme, NodeId, Rgba,
    UiArena, div, text, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind, TINT_BANNER_BORDER};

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
        // Solid surface so floating toasts stay readable over page content.
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides
            .border
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER_BORDER)),
        accent,
        fg: overrides.fg.unwrap_or(c.text_secondary),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
    }
}

/// Semantic status notification with title, message, optional action, and GPU spring motion.
#[derive(Debug, Clone)]
pub struct Toast<'a> {
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    tone: ToastTone,
    action: Option<(Cow<'a, str>, ActionId)>,
    on_dismiss: Option<ActionId>,
    width: Option<f32>,
    animated: bool,
    anim_id: Option<u64>,
    style: ToastStyle,
    decoration: Option<BoxDecoration>,
}

/// The label of a message. Screen readers only announce the label, so it has the title and the text.
pub(crate) fn spoken_message(title: &str, text: &str) -> String {
    let gap = if title.is_empty() || text.is_empty() {
        ""
    } else if title.ends_with(['.', '!', '?', ':', '…']) {
        " "
    } else {
        ". "
    };
    format!("{title}{gap}{text}")
}

impl<'a> Toast<'a> {
    /// Creates a new informational [`Toast`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            tone: ToastTone::Info,
            action: None,
            on_dismiss: None,
            width: None,
            animated: true,
            anim_id: None,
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
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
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

    /// Attaches an inline action button (e.g. `"Undo"`) inside the toast.
    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'a, str>>, action: impl Into<Action>) -> Self {
        let action = action.into().id();
        self.action = Some((label.into(), action));
        self
    }

    /// Enables or disables GPU spring slide-in on mount (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit animation key for spring entrance transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Emits the toast notification into `arena` with smooth GPU spring slide-in.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let progress = if self.animated {
            let key = self.spring_key();
            arena.animate_spring_from(key, 0.0, 1.0).clamp(0.0, 1.04)
        } else {
            1.0
        };
        self.build_with_progress(arena, theme, progress, true)
    }

    /// Emits a spring-animated [`Toast`] that smoothly slides in and out (`None` when dismissed).
    pub fn build_animated(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        visible: bool,
        anim_id: u64,
    ) -> Option<NodeId> {
        let progress = arena.animate_spring(
            0x544F_5354_0000_0000 ^ anim_id,
            if visible { 1.0 } else { 0.0 },
        );
        if !visible && progress <= 0.015 {
            return None;
        }
        Some(self.build_with_progress(arena, theme, progress.clamp(0.0, 1.04), visible))
    }

    fn spring_key(&self) -> u64 {
        if let Some(id) = self.anim_id.or(self.on_dismiss) {
            return 0x544F_5354_0000_0000 ^ id;
        }
        let mut h: u64 = 0x544F_5354_9E37_79B9;
        for b in self.title.as_bytes().iter().chain(self.message.as_bytes()) {
            h = h.wrapping_mul(0x100_0000_01B3) ^ u64::from(*b);
        }
        h
    }

    fn build_with_progress(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        progress: f32,
        interactive: bool,
    ) -> NodeId {
        let s = resolve_toast_style(theme, self.tone, self.style);
        let t = progress.clamp(0.0, 1.0);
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

        // Errors interrupt the screen reader at once (`alert`); other tones are
        // announced politely (`status`).
        let role = if self.tone == ToastTone::Danger {
            AccessRole::Alert
        } else {
            AccessRole::Status
        };
        let alert_label = spoken_message(&self.title, &self.message);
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
        if let Some((lbl, act)) = self.action {
            row_children.push(
                Button::new(lbl)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(act))
                    .build(arena, theme),
            );
        }
        if let Some(dismiss_act) = self.on_dismiss {
            let mut dismiss_btn = div()
                .row()
                .items_center()
                .justify_center()
                .shrink_0()
                .w(26.0)
                .h(26.0)
                .rounded(theme.radius.sm)
                .hover_bg(theme.colors.hover)
                .cursor(CursorStyle::Pointer)
                .accessible(Accessible::new(
                    AccessRole::Button,
                    arena.locale.strings.dismiss.as_ref(),
                ))
                .child(
                    Icon::new(IconKind::Close)
                        .size(12.0)
                        .color(theme.colors.text_muted)
                        .build(arena, theme),
                );
            if interactive {
                dismiss_btn = dismiss_btn.on_click(Action::from_id(dismiss_act));
            }
            row_children.push(dismiss_btn.build(arena));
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
            .opacity(t)
            .scale(0.96 + 0.04 * progress)
            .translate(0.0, (1.0 - progress) * 14.0)
            .accessible(Accessible::new(role, alert_label).live(true))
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
