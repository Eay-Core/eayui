use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_weighted};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, MODAL_Z_INDEX};

/// Per-instance style overrides for [`AlertDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AlertDialogStyle {
    /// Override dialog surface background.
    pub bg: Option<Rgba>,
    /// Override dialog border colour.
    pub border: Option<Rgba>,
    /// Override dialog width in logical pixels.
    pub width: Option<f32>,
}

/// Fully resolved visual properties for [`AlertDialog`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAlertDialogStyle {
    /// Dialog background colour.
    pub bg: Rgba,
    /// Dialog border colour.
    pub border: Rgba,
    /// Dialog width in logical pixels.
    pub width: f32,
}

/// Pure style-resolution function for [`AlertDialog`].
#[must_use]
pub fn resolve_alert_dialog_style(
    theme: &EayTheme,
    overrides: AlertDialogStyle,
) -> ResolvedAlertDialogStyle {
    ResolvedAlertDialogStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border_strong),
        width: overrides.width.unwrap_or(440.0).max(260.0),
    }
}

/// High-emphasis confirmation dialog requiring an explicit Cancel or Confirm action.
#[derive(Debug, Clone)]
pub struct AlertDialog<'a> {
    title: Cow<'a, str>,
    description: Cow<'a, str>,
    cancel_label: Cow<'a, str>,
    confirm_label: Cow<'a, str>,
    destructive: bool,
    on_cancel: ActionId,
    on_confirm: ActionId,
    style: AlertDialogStyle,
}

impl<'a> AlertDialog<'a> {
    /// Creates a new [`AlertDialog`].
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        description: impl Into<Cow<'a, str>>,
        on_cancel: ActionId,
        on_confirm: ActionId,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            cancel_label: Cow::Borrowed("Cancel"),
            confirm_label: Cow::Borrowed("Continue"),
            destructive: true,
            on_cancel,
            on_confirm,
            style: AlertDialogStyle::default(),
        }
    }

    /// Sets custom labels for Cancel and Confirm buttons.
    #[must_use]
    pub fn labels(
        mut self,
        cancel: impl Into<Cow<'a, str>>,
        confirm: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.cancel_label = cancel.into();
        self.confirm_label = confirm.into();
        self
    }

    /// Uses `ButtonVariant::Danger` for the confirm button when `true`.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AlertDialogStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the alert dialog overlay into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_alert_dialog_style(theme, self.style);
        let c = &theme.colors;
        let cancel_btn = Button::new(self.cancel_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(self.on_cancel)
            .build(arena, theme);
        let confirm_btn = Button::new(self.confirm_label)
            .variant(if self.destructive {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Primary
            })
            .size(ControlSize::Sm)
            .on_click(self.on_confirm)
            .build(arena, theme);

        let footer = div()
            .row()
            .w_full()
            .justify_end()
            .gap(theme.space.sm)
            .children([cancel_btn, confirm_btn])
            .build(arena);

        let dialog = div()
            .col()
            .w(arena.fit_width(s.width, 16.0))
            .gap(theme.space.md)
            .p(theme.space.lg)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .z_index(MODAL_Z_INDEX + 1)
            .blocks_pointer()
            .children([
                text_weighted(
                    arena,
                    self.title,
                    c.text,
                    theme.type_scale.heading,
                    theme.font.heading_weight,
                ),
                text(
                    arena,
                    self.description,
                    c.text_muted,
                    theme.type_scale.small,
                ),
                footer,
            ])
            .build(arena);
        arena.set_focus_trap(dialog);
        arena.set_modal_dismiss(self.on_cancel);

        let centered = div()
            .row()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .px(theme.space.xl)
            .py(theme.space.lg)
            .z_index(MODAL_Z_INDEX + 1)
            .child(dialog)
            .build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(c.canvas.with_alpha(0.62))
            .z_index(MODAL_Z_INDEX)
            .blocks_pointer()
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(MODAL_Z_INDEX)
            .children([scrim, centered])
            .build(arena)
    }
}
