use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_semibold};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, DRAWER_Z_INDEX};


/// Bottom-anchored interactive [`Drawer`] sheet with drag-handle pill, header,
/// body content, and optional footer actions.
#[derive(Debug, Clone)]
pub struct Drawer<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    children: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    max_width: f32,
}

impl<'a> Drawer<'a> {
    /// Creates a new bottom [`Drawer`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: ActionId) -> Self {
        Self {
            title: title.into(),
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
            on_dismiss,
            max_width: 520.0,
        }
    }

    /// Sets an optional description below the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a child node to the drawer body.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends footer action buttons (e.g. Submit / Cancel).
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(actions);
        self
    }

    /// Sets maximum width of the centered bottom sheet in logical pixels.
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.max(280.0);
        self
    }

    /// Emits the bottom drawer (inline or overlay) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let handle = div()
            .w(44.0)
            .h(4.0)
            .bg(c.border_strong)
            .rounded(theme.radius.full)
            .build(arena);
        let handle_row = div()
            .row()
            .w_full()
            .justify_center()
            .child(handle)
            .build(arena);

        let close_btn = Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(self.on_dismiss)
            .build(arena, theme);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, self.title, c.text, theme.type_scale.heading),
                close_btn,
            ])
            .build(arena);

        let mut sheet_children = vec![handle_row, hdr];
        if let Some(desc) = self.description {
            sheet_children.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        sheet_children.extend(self.children);
        if !self.footer.is_empty() {
            sheet_children.push(
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .gap(theme.space.sm)
                    .children(self.footer)
                    .build(arena),
            );
        }

        let sheet = div()
            .col()
            .w_full()
            .max_w(self.max_width)
            .gap(theme.space.sm)
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .shadow_lg()
            .z_index(DRAWER_Z_INDEX)
            .children(sheet_children)
            .build(arena);

        div()
            .col()
            .w_full()
            .items_center()
            .justify_end()
            .p(theme.space.md)
            .bg(Rgba::rgba8(0, 0, 0, 110))
            .rounded(theme.radius.lg)
            .child(sheet)
            .build(arena)
    }
}

