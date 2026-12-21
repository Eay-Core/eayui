use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_no_wrap,
    text_semibold,
};

use crate::{BORDER_W, ControlSize, Icon, IconKind};

/// Visual style of a [`Toggle`] button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleVariant {
    /// Transparent resting fill, elevated when pressed.
    #[default]
    Default,
    /// Hairline bordered outline toggle.
    Outline,
}

/// Per-instance style overrides for [`Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ToggleStyle {
    /// Override pressed background colour.
    pub pressed_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Two-state pressable button (`pressed = true / false`) distinct from [`crate::Switch`].
#[derive(Debug, Clone)]
pub struct Toggle<'a> {
    label: Cow<'a, str>,
    pressed: bool,
    variant: ToggleVariant,
    size: ControlSize,
    icon: Option<IconKind>,
    disabled: bool,
    on_click: Option<ActionId>,
    a11y_label: Option<Cow<'a, str>>,
    style: ToggleStyle,
}

impl<'a> Toggle<'a> {
    /// Creates a new [`Toggle`] with `label` and `pressed` state.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, pressed: bool) -> Self {
        Self {
            label: label.into(),
            pressed,
            variant: ToggleVariant::Default,
            size: ControlSize::Md,
            icon: None,
            disabled: false,
            on_click: None,
            a11y_label: None,
            style: ToggleStyle::default(),
        }
    }

    /// Sets an explicit accessible label (recommended for icon-only toggles).
    #[must_use]
    pub fn a11y_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    /// Sets the visual variant (`Default` or `Outline`).
    #[must_use]
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Attaches a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables pointer interaction when `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a click action ID to toggle state.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ToggleStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the toggle button into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.disabled {
            let seed = ("toggle", &*self.label);
            crate::auto::bool_opt(arena, &mut self.on_click, &mut self.pressed, seed);
        }
        let a11y_label = self
            .a11y_label
            .map(Cow::into_owned)
            .filter(|s| !s.is_empty())
            .or_else(|| (!self.label.is_empty()).then(|| self.label.to_string()))
            .or_else(|| self.icon.map(|ic| format!("{ic:?}")))
            .unwrap_or_else(|| "Toggle".to_string());
        let c = &theme.colors;
        let (px, py, fs) = match self.size {
            ControlSize::Sm => (theme.space.sm, 4.0, theme.type_scale.caption),
            ControlSize::Md => (theme.space.md, 6.0, theme.type_scale.small),
            ControlSize::Lg => (theme.space.lg, 8.0, theme.type_scale.body),
        };
        let fg = if self.disabled {
            c.text_muted
        } else if self.pressed {
            c.text
        } else {
            c.text_secondary
        };
        let bg = if self.pressed {
            self.style.pressed_bg.unwrap_or(c.elevated)
        } else {
            Rgba::rgba8(0, 0, 0, 0)
        };

        let mut parts = Vec::new();
        if let Some(ic) = self.icon {
            parts.push(Icon::new(ic).size(13.0).color(fg).build(arena, theme));
        }
        if !self.label.is_empty() {
            let raw_lbl = if self.pressed {
                text_semibold(arena, self.label, fg, fs)
            } else {
                text_medium(arena, self.label, fg, fs)
            };
            parts.push(text_no_wrap(arena, raw_lbl));
        }

        let mut node = div()
            .row()
            .shrink_0()
            .items_center()
            .justify_center()
            .gap(6.0)
            .px(px)
            .py(py)
            .bg(bg)
            .rounded(self.style.radius.unwrap_or(theme.radius.sm))
            .children(parts);

        if self.variant == ToggleVariant::Outline || self.pressed {
            node = node.border(
                BORDER_W,
                self.style.border.unwrap_or(if self.pressed {
                    c.border_strong
                } else {
                    c.border
                }),
            );
        }
        if !self.disabled {
            node = node.hover_bg(c.hover);
            if let Some(act) = self.on_click {
                node = node.on_click(Action::from_id(act));
            }
        }
        node.accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::Button, a11y_label)
                .checked(self.pressed)
                .disabled(self.disabled),
        )
        .build(arena)
    }
}
