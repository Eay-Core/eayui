//! Actions, full-card trigger, and horizontally snapping [`AttachmentGroup`].

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, Gradient, NodeId, Rgba, UiArena, decorate_node, div,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Trailing container for one or more [`AttachmentAction`] buttons.
#[derive(Debug, Clone, Default)]
pub struct AttachmentActions {
    children: Vec<NodeId>,
    gap: f32,
}

impl AttachmentActions {
    /// Creates an [`AttachmentActions`] container from child action nodes.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            gap: 4.0,
        }
    }

    /// Sets horizontal spacing between action buttons.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Emits the actions container into `arena`.
    pub fn build(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        div()
            .row()
            .shrink_0()
            .items_center()
            .gap(self.gap)
            .children(self.children)
            .build(arena)
    }
}

/// Compact action button inside [`AttachmentActions`] (defaults to `icon-xs` ghost button).
#[derive(Debug, Clone)]
pub struct AttachmentAction<'a> {
    icon: Option<IconKind>,
    label: Option<Cow<'a, str>>,
    aria_label: Option<Cow<'a, str>>,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    on_click: ActionId,
}

impl<'a> AttachmentAction<'a> {
    /// Creates an icon-only [`AttachmentAction`] (default `icon-xs` ghost style).
    #[must_use]
    pub fn icon(icon: IconKind, on_click: impl Into<Action>) -> Self {
        Self {
            icon: Some(icon),
            label: None,
            aria_label: None,
            variant: ButtonVariant::Ghost,
            size: ControlSize::Sm,
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Creates a labeled [`AttachmentAction`] button.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            icon: None,
            label: Some(label.into()),
            aria_label: None,
            variant: ButtonVariant::Ghost,
            size: ControlSize::Sm,
            disabled: false,
            on_click: on_click.into().id(),
        }
    }

    /// Sets an accessible label describing the action and its target.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Overrides the underlying [`ButtonVariant`].
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides the underlying [`ControlSize`].
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Disables pointer activation when `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Emits the action button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        if let (Some(ic), None) = (self.icon, &self.label) {
            let fg = match self.variant {
                ButtonVariant::Danger => c.danger,
                ButtonVariant::Primary => c.on_accent,
                _ => c.text_muted,
            };
            let bg = match self.variant {
                ButtonVariant::Primary => Some(c.accent),
                ButtonVariant::Secondary => Some(c.elevated),
                ButtonVariant::Outline => Some(c.surface),
                _ => None,
            };
            let glyph = Icon::new(ic).size(12.0).color(fg).build(arena, theme);
            let mut btn = div()
                .row()
                .w(24.0)
                .h(24.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .child(glyph);
            if let Some(fill) = bg {
                btn = btn.bg(fill);
            }
            if self.variant == ButtonVariant::Outline {
                btn = btn.border(BORDER_W, c.border);
            }
            let a11y = self
                .aria_label
                .as_deref()
                .or(self.label.as_deref())
                .filter(|s| !s.is_empty())
                .unwrap_or("Attachment action");
            btn = btn.accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Button, a11y)
                    .disabled(self.disabled),
            );
            if !self.disabled {
                btn = btn
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(self.on_click));
            }
            return btn.build(arena);
        }

        let mut btn = Button::new(self.label.unwrap_or(Cow::Borrowed("")))
            .variant(self.variant)
            .size(self.size)
            .disabled(self.disabled)
            .on_click(Action::from_id(self.on_click));
        if let Some(a11y) = self.aria_label {
            btn = btn.a11y_label(a11y);
        }
        if let Some(ic) = self.icon {
            btn = btn.leading_icon(ic);
        }
        btn.build(arena, theme)
    }
}

/// Full-card activation trigger attached to an [`super::Attachment`].
#[derive(Debug, Clone)]
pub struct AttachmentTrigger<'a> {
    on_click: ActionId,
    aria_label: Option<Cow<'a, str>>,
}

impl<'a> AttachmentTrigger<'a> {
    /// Creates a new [`AttachmentTrigger`] dispatching `on_click`.
    #[must_use]
    pub fn new(on_click: impl Into<Action>) -> Self {
        Self {
            on_click: on_click.into().id(),
            aria_label: None,
        }
    }

    /// Sets an accessible label describing what activating the attachment does.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Returns the configured activation [`ActionId`].
    #[must_use]
    pub const fn action(&self) -> ActionId {
        self.on_click
    }

    /// Returns the accessible label, if provided.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        self.aria_label.as_deref()
    }
}

/// Horizontally scrollable, snapping row of [`super::Attachment`] cards with GPU edge fades.
#[derive(Debug, Clone)]
pub struct AttachmentGroup {
    items: Vec<NodeId>,
    scroll_index: usize,
    step_px: f32,
    gap: f32,
    max_width: Option<f32>,
    fade_bg: Option<Rgba>,
    on_prev: Option<ActionId>,
    on_next: Option<ActionId>,
    anim_id: u64,
    decoration: Option<BoxDecoration>,
}

impl AttachmentGroup {
    /// Creates a new [`AttachmentGroup`] containing `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
            scroll_index: 0,
            step_px: 210.0,
            gap: 8.0,
            max_width: None,
            fade_bg: None,
            on_prev: None,
            on_next: None,
            anim_id: 0x4154_5447_0001,
            decoration: None,
        }
    }

    /// Sets the active snap index (`0..items.len()`).
    #[must_use]
    pub fn scroll_index(mut self, index: usize) -> Self {
        self.scroll_index = index;
        self
    }

    /// Sets the horizontal snap distance per step in logical pixels (default `210.0`).
    #[must_use]
    pub fn step_px(mut self, step: f32) -> Self {
        self.step_px = step.max(60.0);
        self
    }

    /// Sets horizontal spacing between attachments (default `8.0`).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Constrains the visible viewport width in logical pixels.
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(160.0));
        self
    }

    /// Overrides the background colour blended into the left/right edge fade gradients.
    #[must_use]
    pub fn fade_bg(mut self, color: Rgba) -> Self {
        self.fade_bg = Some(color);
        self
    }

    /// Enables interactive left/right snap scroll buttons dispatching `on_prev` / `on_next`.
    #[must_use]
    pub fn on_scroll(mut self, on_prev: impl Into<Action>, on_next: impl Into<Action>) -> Self {
        let on_prev = on_prev.into().id();
        let on_next = on_next.into().id();
        self.on_prev = Some(on_prev);
        self.on_next = Some(on_next);
        self
    }

    /// Sets a unique spring animation ID when multiple groups appear on screen.
    #[must_use]
    pub fn anim_id(mut self, id: u64) -> Self {
        self.anim_id = id;
        self
    }

    /// Applies a custom GPU [`BoxDecoration`] to the group frame.
    #[must_use]
    pub fn decoration(mut self, dec: BoxDecoration) -> Self {
        self.decoration = Some(dec);
        self
    }

    /// Emits the scrollable snapping attachment group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let max_idx = self.items.len().saturating_sub(1);
        let idx = self.scroll_index.min(max_idx);
        let offset_x = arena.animate_spring(self.anim_id, -(idx as f32) * self.step_px);

        let track = div()
            .row()
            .items_center()
            .gap(self.gap)
            .translate(offset_x, 0.0)
            .children(self.items)
            .build(arena);

        let fade_col = self.fade_bg.unwrap_or(c.surface);
        let transparent = fade_col.with_alpha(0.0);

        let mut viewport_kids = vec![track];
        if idx > 0 {
            viewport_kids.push(
                div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(0.0))
                    .w(28.0)
                    .bg_gradient(Gradient::linear(90.0, fade_col, transparent))
                    .build(arena),
            );
        }
        if idx < max_idx {
            viewport_kids.push(
                div()
                    .absolute()
                    .inset(Some(0.0), Some(0.0), Some(0.0), None)
                    .w(32.0)
                    .bg_gradient(Gradient::linear(90.0, transparent, fade_col))
                    .build(arena),
            );
        }

        let mut viewport = div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .items_center()
            .py(2.0)
            .clip()
            .children(viewport_kids);
        if let Some(mw) = self.max_width {
            viewport = viewport.max_w(mw);
        }
        let vp_node = viewport.build(arena);

        let mut shell_kids = Vec::with_capacity(3);
        if let Some(prev_act) = self.on_prev {
            shell_kids.push(nav_button(
                arena,
                theme,
                IconKind::ChevronLeft,
                idx == 0,
                prev_act,
            ));
        }
        shell_kids.push(vp_node);
        if let Some(next_act) = self.on_next {
            shell_kids.push(nav_button(
                arena,
                theme,
                IconKind::ChevronRight,
                idx >= max_idx,
                next_act,
            ));
        }

        let mut root = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(shell_kids);
        if let Some(mw) = self.max_width {
            root = root.max_w(mw + 68.0);
        }
        let id = root.build(arena);
        match self.decoration {
            Some(dec) => decorate_node(arena, id, dec),
            None => id,
        }
    }
}

fn nav_button(
    arena: &mut UiArena,
    theme: &EayTheme,
    icon: IconKind,
    disabled: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let ic = Icon::new(icon)
        .size(13.0)
        .color(if disabled {
            c.text_muted.with_alpha(0.4)
        } else {
            c.text_secondary
        })
        .build(arena, theme);
    let nav_lbl = match icon {
        IconKind::ChevronLeft | IconKind::ArrowLeft => "Previous attachments",
        _ => "Next attachments",
    };
    let mut btn = div()
        .row()
        .w(26.0)
        .h(26.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.full)
        .accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::Button, nav_lbl).disabled(disabled),
        )
        .child(ic);
    if !disabled {
        btn = btn.hover_bg(c.hover).on_click(Action::from_id(action));
    }
    btn.build(arena)
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn resolve_attachment_style_should_distinguish_states_and_sizes() {
        let t = EayTheme::dark();
        let def = resolve_attachment_style(
            &t,
            AttachmentState::Done,
            AttachmentSize::Default,
            AttachmentOrientation::Horizontal,
            AttachmentStyle::default(),
        );
        let xs = resolve_attachment_style(
            &t,
            AttachmentState::Done,
            AttachmentSize::Xs,
            AttachmentOrientation::Horizontal,
            AttachmentStyle::default(),
        );
        let err = resolve_attachment_style(
            &t,
            AttachmentState::Error,
            AttachmentSize::Default,
            AttachmentOrientation::Horizontal,
            AttachmentStyle::default(),
        );
        assert!(def.media_size > xs.media_size);
        assert!(def.pad_x > xs.pad_x);
        assert_ne!(def.border, err.border);
        assert!(AttachmentState::Uploading.is_loading());
        assert!(AttachmentState::Processing.is_loading());
        assert!(!AttachmentState::Done.is_loading());
    }

    #[test]
    fn composable_and_shorthand_attachments_should_build_cleanly() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let short = Attachment::new("sales-dashboard.pdf")
            .meta("PDF · 2.4 MB")
            .on_remove(Action::from_id(10))
            .build(&mut arena, &t);

        let media = AttachmentMedia::icon(IconKind::File).build(&mut arena, &t);
        let title = AttachmentTitle::new("release-notes.md")
            .state(AttachmentState::Uploading)
            .build(&mut arena, &t);
        let desc = AttachmentDescription::new("Uploading · 64%")
            .state(AttachmentState::Uploading)
            .build(&mut arena, &t);
        let content = AttachmentContent::new()
            .children([title, desc])
            .build(&mut arena, &t);
        let act =
            AttachmentAction::icon(IconKind::Close, Action::from_id(11)).build(&mut arena, &t);
        let actions = AttachmentActions::new([act]).build(&mut arena, &t);
        let full = Attachment::compose()
            .state(AttachmentState::Uploading)
            .media(media)
            .content(content)
            .actions(actions)
            .trigger(
                AttachmentTrigger::new(Action::from_id(12)).aria_label("Preview release-notes.md"),
            )
            .build(&mut arena, &t);

        let group = AttachmentGroup::new([short, full])
            .scroll_index(0)
            .on_scroll(Action::from_id(20), Action::from_id(21))
            .build(&mut arena, &t);

        assert!(!arena.nodes[short].children.is_empty());
        assert!(!arena.nodes[full].children.is_empty());
        assert!(!arena.nodes[group].children.is_empty());
    }
}
