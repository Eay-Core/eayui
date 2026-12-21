//! AI & Messaging chat primitives inspired by `rust-ui/ui` and `shadcn` chat rules:
//! [`ChatBubble`], [`ChatMessage`], [`Attachment`], [`ChatMarker`], and [`InputPrompt`].

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold,
};

use crate::{
    Avatar, AvatarShape, AvatarStatus, BORDER_W, Badge, BadgeTone, Button, ButtonVariant,
    ControlSize, IconKind,
};

pub use crate::attachment::Attachment;

// ---------------------------------------------------------------------------
// ChatMarker
// ---------------------------------------------------------------------------

/// Centered system/date divider inside a conversation thread (e.g. `"Today"`).
#[derive(Debug, Clone)]
pub struct ChatMarker<'a> {
    label: Cow<'a, str>,
}

impl<'a> ChatMarker<'a> {
    /// Creates a new [`ChatMarker`] with `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Emits the divider marker into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let left_line = div().grow(1.0).h(1.0).bg(c.border).build(arena);
        let right_line = div().grow(1.0).h(1.0).bg(c.border).build(arena);
        let pill = div()
            .row()
            .px(theme.space.sm)
            .py(2.0)
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .child(text_medium(arena, self.label, c.text_muted, 11.0))
            .build(arena);

        div()
            .row()
            .w_full()
            .items_center()
            .gap(theme.space.sm)
            .children([left_line, pill, right_line])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// ChatBubble & ChatMessage
// ---------------------------------------------------------------------------

/// Author role of a [`ChatBubble`] / [`ChatMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatRole {
    /// Outgoing user message (accent-tinted, right-aligned).
    User,
    /// Incoming AI / assistant message (surface-styled, left-aligned).
    #[default]
    Assistant,
    /// Subtle system note.
    System,
}

/// Styled message surface with optional spawn animation ID and timestamp.
#[derive(Debug, Clone)]
pub struct ChatBubble<'a> {
    content: Cow<'a, str>,
    role: ChatRole,
    timestamp: Option<Cow<'a, str>>,
    anim_id: Option<u64>,
}

impl<'a> ChatBubble<'a> {
    /// Creates a new [`ChatBubble`] with `content` and `role`.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>, role: ChatRole) -> Self {
        Self {
            content: content.into(),
            role,
            timestamp: None,
            anim_id: None,
        }
    }

    /// Sets an optional timestamp caption (e.g. `"17:42"`).
    #[must_use]
    pub fn timestamp(mut self, ts: impl Into<Cow<'a, str>>) -> Self {
        self.timestamp = Some(ts.into());
        self
    }

    /// Assigns a spawn animation ID so newly appeared bubbles fade/pop in smoothly.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Emits the chat bubble into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let alpha = match self.anim_id {
            Some(id) => arena.animate_from(0x4348_4154_0000_0000 ^ id, 0.05, 1.0),
            None => 1.0,
        };
        let (bg, fg, border) = match self.role {
            ChatRole::User => (
                c.accent.with_alpha(alpha),
                c.on_accent.with_alpha(alpha),
                c.accent.with_alpha(alpha),
            ),
            ChatRole::Assistant => (
                c.surface.with_alpha(alpha),
                c.text.with_alpha(alpha),
                c.border.with_alpha(alpha),
            ),
            ChatRole::System => (
                c.elevated.with_alpha(alpha),
                c.text_muted.with_alpha(alpha),
                c.border.with_alpha(alpha),
            ),
        };

        let content_txt = text(arena, self.content, fg, theme.type_scale.small);
        arena.nodes[content_txt].style.min_width = Some(0.0);
        let mut inner = vec![content_txt];
        if let Some(ts) = self.timestamp {
            let ts_col = match self.role {
                ChatRole::User => c.on_accent.with_alpha(0.75 * alpha),
                _ => c.text_muted.with_alpha(alpha),
            };
            inner.push(text_mono(arena, ts, ts_col, 10.0));
        }

        div()
            .col()
            .max_w(440.0)
            .min_w(0.0)
            .clip()
            .gap(4.0)
            .px(theme.space.md)
            .py(theme.space.sm)
            .bg(bg)
            .border(BORDER_W, border)
            .rounded(theme.radius.lg)
            .children(inner)
            .build(arena)
    }
}

/// Complete conversation row combining [`Avatar`], author label, [`ChatBubble`],
/// and optional [`Attachment`] chips.
#[derive(Debug, Clone)]
pub struct ChatMessage<'a> {
    author: Cow<'a, str>,
    content: Cow<'a, str>,
    role: ChatRole,
    timestamp: Option<Cow<'a, str>>,
    attachments: Vec<NodeId>,
    anim_id: Option<u64>,
}

impl<'a> ChatMessage<'a> {
    /// Creates a new [`ChatMessage`].
    #[must_use]
    pub fn new(
        author: impl Into<Cow<'a, str>>,
        content: impl Into<Cow<'a, str>>,
        role: ChatRole,
    ) -> Self {
        Self {
            author: author.into(),
            content: content.into(),
            role,
            timestamp: None,
            attachments: Vec::new(),
            anim_id: None,
        }
    }

    /// Sets an optional timestamp caption.
    #[must_use]
    pub fn timestamp(mut self, ts: impl Into<Cow<'a, str>>) -> Self {
        self.timestamp = Some(ts.into());
        self
    }

    /// Attaches pre-built [`Attachment`] chip nodes below the bubble.
    #[must_use]
    pub fn attachments(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.attachments.extend(nodes);
        self
    }

    /// Assigns a spawn animation ID for smooth entrance.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Emits the message row into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let av = Avatar::new(self.author.as_ref())
            .size(ControlSize::Sm)
            .shape(AvatarShape::Circle)
            .status(if self.role == ChatRole::Assistant {
                AvatarStatus::Online
            } else {
                AvatarStatus::Away
            })
            .build(arena, theme);

        let mut bubble = ChatBubble::new(self.content, self.role);
        if let Some(ts) = self.timestamp {
            bubble = bubble.timestamp(ts);
        }
        if let Some(id) = self.anim_id {
            bubble = bubble.id(id);
        }
        let bubble_node = bubble.build(arena, theme);

        let mut col_children = vec![
            text_semibold(arena, self.author, c.text_muted, 11.0),
            bubble_node,
        ];
        if !self.attachments.is_empty() {
            col_children.push(
                div()
                    .row()
                    .gap(theme.space.xs)
                    .children(self.attachments)
                    .build(arena),
            );
        }

        let body_col = div()
            .col()
            .gap(4.0)
            .items_start()
            .children(col_children)
            .build(arena);

        if self.role == ChatRole::User {
            div()
                .row()
                .w_full()
                .justify_end()
                .items_start()
                .gap(theme.space.sm)
                .children([body_col, av])
                .build(arena)
        } else {
            div()
                .row()
                .w_full()
                .justify_start()
                .items_start()
                .gap(theme.space.sm)
                .children([av, body_col])
                .build(arena)
        }
    }
}

// ---------------------------------------------------------------------------
// InputPrompt (AI Prompt Composer)
// ---------------------------------------------------------------------------

/// Modern AI prompt composer box with optional attachment chips, model badge,
/// attach action, and primary send button.
#[derive(Debug, Clone)]
pub struct InputPrompt<'a> {
    value: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    model_badge: Option<Cow<'a, str>>,
    attachments: Vec<NodeId>,
    on_send: ActionId,
    on_attach: Option<ActionId>,
    field_id: Option<u64>,
}

impl<'a> InputPrompt<'a> {
    /// Creates a new [`InputPrompt`] composer.
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>, on_send: impl Into<Action>) -> Self {
        Self {
            value: value.into(),
            placeholder: Cow::Borrowed("Ask anything about your Rust workspace..."),
            model_badge: None,
            attachments: Vec::new(),
            on_send: on_send.into().id(),
            on_attach: None,
            field_id: None,
        }
    }

    /// Sets the placeholder text when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Displays an active model badge in the composer footer (e.g. `"Gemini 2.5 Pro"`).
    #[must_use]
    pub fn model_badge(mut self, model: impl Into<Cow<'a, str>>) -> Self {
        self.model_badge = Some(model.into());
        self
    }

    /// Displays attached file chips above the prompt text.
    #[must_use]
    pub fn attachments(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.attachments.extend(nodes);
        self
    }

    /// Adds a leading attach (`+`) button dispatching `action`.
    #[must_use]
    pub fn on_attach(mut self, action: impl Into<Action>) -> Self {
        self.on_attach = Some(action.into().id());
        self
    }

    /// Makes the prompt a controlled built-in field with app-chosen `id` (low 48
    /// bits): the app owns the text via `EayApp::on_field_change` and can clear it
    /// after sending by passing an empty value.
    #[must_use]
    pub fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Emits the prompt composer into `arena`. The prompt is a built-in multi-line
    /// text field: Enter sends (dispatches `on_send`), Shift+Enter adds a newline.
    /// Without [`Self::field_id`] it is uncontrolled, seeded with `value`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let a11y_label = self.placeholder.to_string();
        let a11y_val = self.value.to_string();
        let auto_key = crate::text_input::field_text(
            arena,
            self.field_id,
            &mut None,
            &mut self.value,
            &mut false,
            [Some(&self.placeholder), Some("input_prompt")],
            Some(|_| true),
        );
        if let Some(k) = auto_key {
            arena.set_auto_field_submit(k, true, Some(self.on_send));
        }
        let c = &theme.colors;
        let mut rows = Vec::new();
        if !self.attachments.is_empty() {
            rows.push(
                div()
                    .row()
                    .w_full()
                    .gap(theme.space.xs)
                    .children(self.attachments)
                    .build(arena),
            );
        }

        let is_empty = self.value.is_empty();
        let prompt_txt = if is_empty {
            text(
                arena,
                self.placeholder,
                c.text_muted,
                theme.type_scale.small,
            )
        } else {
            text(arena, self.value, c.text, theme.type_scale.small)
        };
        arena.nodes[prompt_txt].style.min_width = Some(0.0);
        arena.nodes[prompt_txt].style.flex_grow = 1.0;
        arena.nodes[prompt_txt].style.flex_basis = Some(0.0);
        let mut prompt_row = div()
            .row()
            .w_full()
            .min_w(0.0)
            .min_h(36.0)
            .items_start()
            .gap(1.0)
            .py(6.0)
            .clip();
        if let Some(k) = auto_key {
            prompt_row = prompt_row
                .on_click(Action::from_id(eayui_core::auto_field_action(k)))
                .accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::MultilineTextInput,
                        a11y_label.clone(),
                    )
                    .value(a11y_val.clone()),
                )
                .cursor(eayui_core::CursorStyle::Text);
            if is_empty {
                if arena.focused_auto_field() == Some(k) {
                    let caret = div().w(1.5).h(14.0).bg(c.focus_ring).build(arena);
                    prompt_row = prompt_row.child(caret);
                }
            } else {
                crate::text_input::bind_text(arena, theme, k, prompt_txt);
            }
        }
        rows.push(prompt_row.child(prompt_txt).build(arena));

        let mut footer_left = Vec::new();
        if let Some(attach_act) = self.on_attach {
            footer_left.push(
                Button::new("Attach")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .leading_icon(IconKind::Plus)
                    .on_click(Action::from_id(attach_act))
                    .build(arena, theme),
            );
        }
        if let Some(model) = self.model_badge {
            footer_left.push(
                Badge::new(model)
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
            );
        }

        let send_btn = Button::new("Send")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ChevronRight)
            .on_click(Action::from_id(self.on_send))
            .build(arena, theme);

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(footer_left)
                    .build(arena),
                send_btn,
            ])
            .build(arena);
        rows.push(footer);

        div()
            .col()
            .w_full()
            .min_w(0.0)
            .clip()
            .gap(theme.space.xs)
            .p(theme.space.md)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::MultilineTextInput, a11y_label)
                    .value(a11y_val),
            )
            .children(rows)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_primitives_should_build_cleanly() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let att = Attachment::new("layout.rs")
            .meta("12 KB")
            .on_remove(Action::from_id(1))
            .build(&mut arena, &t);
        let mk = ChatMarker::new("Today").build(&mut arena, &t);
        let msg = ChatMessage::new("Antigravity", "All 152 tests passed!", ChatRole::Assistant)
            .timestamp("18:05")
            .attachments([att])
            .id(1)
            .build(&mut arena, &t);
        let prompt = InputPrompt::new("", Action::from_id(2))
            .model_badge("eayui-gpu")
            .on_attach(Action::from_id(3))
            .build(&mut arena, &t);
        assert!(!arena.nodes[mk].children.is_empty());
        assert!(!arena.nodes[msg].children.is_empty());
        assert!(!arena.nodes[prompt].children.is_empty());
    }
}
