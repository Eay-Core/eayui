use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text, text_semibold};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind, ToastTone};

/// A single notification entry inside a [`Sonner`] stacked toast viewport.
#[derive(Debug, Clone)]
pub struct SonnerItem<'a> {
    /// Toast heading.
    pub title: Cow<'a, str>,
    /// Optional supporting description.
    pub description: Option<Cow<'a, str>>,
    /// Semantic tone (`Neutral`, `Success`, `Warning`, `Danger`).
    pub tone: ToastTone,
    /// Optional action button label + action ID (e.g. `("Undo", ACT_UNDO)`).
    pub action: Option<(Cow<'a, str>, ActionId)>,
    /// Optional dismiss click action ID.
    pub on_dismiss: Option<ActionId>,
}

impl<'a> SonnerItem<'a> {
    /// Creates a new [`SonnerItem`] with `title`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: ToastTone::Info,
            action: None,
            on_dismiss: None,
        }
    }

    /// Sets a secondary description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attaches an inline action button (e.g. `"Undo"`).
    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'a, str>>, action: ActionId) -> Self {
        self.action = Some((label.into(), action));
        self
    }

    /// Attaches a dismiss action ID.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }
}

/// Stacked toast notification queue mirroring `sonner` in `shadcn/ui`.
#[derive(Debug, Clone)]
pub struct Sonner<'a> {
    items: Vec<SonnerItem<'a>>,
    width: f32,
}

impl<'a> Sonner<'a> {
    /// Creates a new [`Sonner`] stack from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = SonnerItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            width: 360.0,
        }
    }

    /// Sets the stack width in logical pixels (default `360.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(220.0);
        self
    }

    /// Emits the stacked toast queue into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let nodes: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                let dot_color = match item.tone {
                    ToastTone::Info => c.info,
                    ToastTone::Success => c.success,
                    ToastTone::Warning => c.warning,
                    ToastTone::Danger => c.danger,
                };
                let dot = div()
                    .w(8.0)
                    .h(8.0)
                    .bg(dot_color)
                    .rounded(theme.radius.full)
                    .build(arena);

                let mut text_col = vec![text_semibold(
                    arena,
                    item.title,
                    c.text,
                    theme.type_scale.small,
                )];
                if let Some(desc) = item.description {
                    text_col.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                let content = div()
                    .col()
                    .grow(1.0)
                    .gap(2.0)
                    .children(text_col)
                    .build(arena);

                let mut row_parts = vec![dot, content];
                if let Some((lbl, act)) = item.action {
                    row_parts.push(
                        Button::new(lbl)
                            .variant(ButtonVariant::Secondary)
                            .size(ControlSize::Sm)
                            .on_click(act)
                            .build(arena, theme),
                    );
                }
                if let Some(dismiss_act) = item.on_dismiss {
                    let x = Icon::new(IconKind::Close)
                        .size(12.0)
                        .color(c.text_muted)
                        .build(arena, theme);
                    row_parts.push(
                        div()
                            .row()
                            .p(4.0)
                            .rounded(theme.radius.sm)
                            .hover_bg(c.hover)
                            .on_click(dismiss_act)
                            .child(x)
                            .build(arena),
                    );
                }

                div()
                    .row()
                    .w(self.width)
                    .items_center()
                    .gap(theme.space.sm)
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .bg(c.surface)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.md)
                    .box_shadow(theme.shadow.md)
                    .children(row_parts)
                    .build(arena)
            })
            .collect();

        div().col().gap(theme.space.xs).children(nodes).build(arena)
    }
}
