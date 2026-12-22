use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_weighted,
};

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
    animated: bool,
    anim_id: Option<u64>,
    style: AlertDialogStyle,
}

impl<'a> AlertDialog<'a> {
    /// Creates a new [`AlertDialog`].
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        description: impl Into<Cow<'a, str>>,
        on_cancel: impl Into<Action>,
        on_confirm: impl Into<Action>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            cancel_label: Cow::Borrowed("Cancel"),
            confirm_label: Cow::Borrowed("Continue"),
            destructive: true,
            on_cancel: on_cancel.into().id(),
            on_confirm: on_confirm.into().id(),
            animated: true,
            anim_id: None,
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

    /// Enables or disables GPU spring zoom reveal when built directly (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit animation key for spring reveal transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Emits the alert dialog overlay into `arena` with smooth GPU spring zoom reveal.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let progress = if self.animated {
            let key = 0x414C_444C_0000_0000 ^ self.anim_id.unwrap_or(self.on_cancel);
            arena.animate_spring_from(key, 0.0, 1.0).clamp(0.0, 1.05)
        } else {
            1.0
        };
        self.build_with_progress(arena, theme, progress, true)
    }

    /// Emits a spring-animated [`AlertDialog`] that smoothly zooms in and out (`None` when settled closed).
    pub fn build_animated(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        open: bool,
        anim_id: u64,
    ) -> Option<NodeId> {
        let progress = arena.animate_spring(
            0x414C_444C_0000_0000 ^ anim_id,
            if open { 1.0 } else { 0.0 },
        );
        if !open && progress <= 0.01 {
            return None;
        }
        Some(self.build_with_progress(arena, theme, progress.clamp(0.0, 1.05), open))
    }

    fn build_with_progress(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        progress: f32,
        interactive: bool,
    ) -> NodeId {
        let title_label = self.title.to_string();
        let s = resolve_alert_dialog_style(theme, self.style);
        let c = &theme.colors;
        let t = progress.clamp(0.0, 1.0);
        let lift_y = (1.0 - progress) * 14.0;
        let scale = 0.93 + 0.07 * progress;

        let cancel_btn = Button::new(self.cancel_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_cancel))
            .build(arena, theme);
        let confirm_btn = Button::new(self.confirm_label)
            .variant(if self.destructive {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Primary
            })
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_confirm))
            .build(arena, theme);

        let footer = div()
            .row()
            .w_full()
            .justify_end()
            .gap(theme.space.sm)
            .children([cancel_btn, confirm_btn])
            .build(arena);

        let body_scroll = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll_y(self.on_cancel ^ 0x414C_5254_444C_4753)
            .child(text(
                arena,
                self.description,
                c.text_muted,
                theme.type_scale.small,
            ))
            .build(arena);

        let mut dialog_b = div()
            .col()
            .w(arena.fit_width(s.width, 16.0))
            .max_h_percent(100.0)
            .gap(theme.space.md)
            .p(theme.space.lg)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .opacity(t)
            .scale(scale)
            .translate(0.0, lift_y)
            .accessible(Accessible::new(AccessRole::AlertDialog, title_label).modal(interactive))
            .children([
                div()
                    .w_full()
                    .shrink_0()
                    .child(text_weighted(
                        arena,
                        self.title,
                        c.text,
                        theme.type_scale.heading,
                        theme.font.heading_weight,
                    ))
                    .build(arena),
                body_scroll,
                div().w_full().shrink_0().child(footer).build(arena),
            ]);
        if interactive {
            dialog_b = dialog_b.blocks_pointer();
        }
        let dialog = dialog_b.build(arena);
        if interactive {
            arena.set_focus_trap(dialog);
            arena.set_modal_dismiss(Action::from_id(self.on_cancel));
        }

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
            .z_index(1)
            .child(dialog)
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(c.canvas.with_alpha(0.62 * t));
        if interactive {
            scrim = scrim.blocks_pointer().tab_stop(false);
        }

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(MODAL_Z_INDEX)
            .children([scrim.build(arena), centered])
            .build(arena)
    }
}
