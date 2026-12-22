//! Interactive drag-and-drop file [`Dropzone`] card.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Interactive drag-and-drop file dropzone card with dashed-look border and browse CTA.
#[derive(Debug, Clone)]
pub struct Dropzone<'a> {
    title: Cow<'a, str>,
    subtitle: Cow<'a, str>,
    on_browse: ActionId,
}

impl<'a> Dropzone<'a> {
    /// Creates a new [`Dropzone`] card.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_browse: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            subtitle: Cow::Borrowed("PNG, JPG, WGSL, or JSON up to 25 MB"),
            on_browse: on_browse.into().id(),
        }
    }

    /// Sets the supported-formats hint below `title`.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// Emits the dropzone card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let emblem = div()
            .row()
            .w(40.0)
            .h(40.0)
            .items_center()
            .justify_center()
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .child(
                Icon::new(IconKind::Plus)
                    .size(16.0)
                    .color(c.text_secondary)
                    .build(arena, theme),
            )
            .build(arena);
        let btn = Button::new("Browse Files")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_browse))
            .build(arena, theme);

        // Highlight while files dragged from the OS hover over the window.
        let (bg, border) = if arena.files_hovering {
            (c.accent.with_alpha(0.08), c.accent)
        } else {
            (c.surface, c.border_strong)
        };
        div()
            .col()
            .w_full()
            .items_center()
            .justify_center()
            .gap(theme.space.xs)
            .p(theme.space.xl)
            .bg(bg)
            .hover_bg(c.elevated)
            .border(BORDER_W, border)
            .rounded(theme.radius.lg)
            .on_click(Action::from_id(self.on_browse))
            .accessible(Accessible::new(AccessRole::Region, self.title.as_ref()))
            .children([
                emblem,
                text_semibold(arena, self.title, c.text, theme.type_scale.small),
                text(arena, self.subtitle, c.text_muted, theme.type_scale.caption),
                btn,
            ])
            .build(arena)
    }
}
