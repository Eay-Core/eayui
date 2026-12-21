use crate::BORDER_W;
use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium,
    text_mono, text_semibold,
};
use std::borrow::Cow;

/// Distinguishes `@user` mentions from `#channel` references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentionKind {
    /// `@handle` user mention.
    User,
    /// `#channel` topic or room mention.
    Channel,
}

/// Autocomplete suggestion candidate for [`MentionInput`].
#[derive(Debug, Clone)]
pub struct MentionCandidate<'a> {
    /// Insertable handle without prefix (e.g. `"nadia"` or `"design-systems"`).
    pub handle: Cow<'a, str>,
    /// Display name shown in the autocomplete popup.
    pub display: Cow<'a, str>,
    /// Short role or channel description.
    pub role: Cow<'a, str>,
    /// Mention trigger kind (`@` or `#`).
    pub kind: MentionKind,
}

impl<'a> MentionCandidate<'a> {
    /// Creates a new `@user` mention candidate.
    pub fn user(
        handle: impl Into<Cow<'a, str>>,
        display: impl Into<Cow<'a, str>>,
        role: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            handle: handle.into(),
            display: display.into(),
            role: role.into(),
            kind: MentionKind::User,
        }
    }

    /// Creates a new `#channel` mention candidate.
    pub fn channel(
        handle: impl Into<Cow<'a, str>>,
        display: impl Into<Cow<'a, str>>,
        role: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            handle: handle.into(),
            display: display.into(),
            role: role.into(),
            kind: MentionKind::Channel,
        }
    }
}

/// Detects an active trailing `@query` or `#query` token at the end of `text`.
#[must_use]
pub fn active_mention_query(text: &str) -> Option<(MentionKind, &str)> {
    let last_token = text.rsplit([' ', '\n']).next()?;
    if let Some(q) = last_token.strip_prefix('@') {
        Some((MentionKind::User, q))
    } else if let Some(q) = last_token.strip_prefix('#') {
        Some((MentionKind::Channel, q))
    } else {
        None
    }
}

/// Extracts all `@user` and `#channel` tokens currently present in `text`.
#[must_use]
pub fn extract_mentions(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|tok| tok.trim_end_matches([',', '.', '!', '?']))
        .filter(|tok| (tok.starts_with('@') || tok.starts_with('#')) && tok.len() > 1)
        .map(str::to_string)
        .collect()
}

/// Visual overrides for [`MentionInput`].
#[derive(Debug, Clone, Copy, Default)]
pub struct MentionInputStyle {
    /// Background surface override.
    pub bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`MentionInput`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedMentionInputStyle {
    /// Surface background.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`MentionInput`].
#[must_use]
pub fn resolve_mention_input_style(
    theme: &EayTheme,
    style: MentionInputStyle,
) -> ResolvedMentionInputStyle {
    ResolvedMentionInputStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// Composer supporting `@user` and `#channel` live autocomplete popups and extracted token pills.
pub struct MentionInput<'a> {
    field: crate::field_state::FieldState,
    value: Cow<'a, str>,
    candidates: &'a [MentionCandidate<'a>],
    focused: bool,
    on_focus: Option<ActionId>,
    field_id: Option<u64>,
    auto_key: Option<u64>,
    on_pick_base: Option<ActionId>,
    on_trigger_at: Option<ActionId>,
    on_trigger_hash: Option<ActionId>,
    on_clear: Option<ActionId>,
    style: MentionInputStyle,
}

impl<'a> MentionInput<'a> {
    /// Creates a new [`MentionInput`] bound to `value` and autocomplete `candidates`.
    pub fn new(value: &'a str, candidates: &'a [MentionCandidate<'a>]) -> Self {
        Self {
            field: crate::field_state::FieldState::default(),
            value: Cow::Borrowed(value),
            candidates,
            focused: false,
            on_focus: None,
            field_id: None,
            auto_key: None,
            on_pick_base: None,
            on_trigger_at: None,
            on_trigger_hash: None,
            on_clear: None,
            style: MentionInputStyle::default(),
        }
    }

    /// Marks the composer as focused (captures text input).
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Action dispatched when clicking the composer body.
    pub fn on_focus(mut self, action: impl Into<Action>) -> Self {
        self.on_focus = Some(action.into().id());
        self
    }

    /// Makes this a controlled built-in field with app-chosen `id` (low 48 bits): it
    /// edits like any built-in input (caret, selection, undo, clipboard) while the app
    /// owns the value via `EayApp::on_field_change`. [`Self::on_focus`] still runs
    /// when the field gains focus.
    #[must_use]
    pub fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Base [`ActionId`] for selecting candidate `i` (`base + i`).
    pub fn on_pick<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_pick_base = Some(eayui_core::indexed(make));
        self
    }

    /// Actions for quick `@` and `#` trigger buttons and Clear.
    pub fn on_triggers(
        mut self,
        at_act: impl Into<Action>,
        hash_act: impl Into<Action>,
        clear_act: impl Into<Action>,
    ) -> Self {
        self.on_trigger_at = Some(at_act.into().id());
        self.on_trigger_hash = Some(hash_act.into().id());
        self.on_clear = Some(clear_act.into().id());
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: MentionInputStyle) -> Self {
        self.style = style;
        self
    }

    /// Disables the field: dimmed, with no clicks, drags, hover, or Tab focus.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.field.disabled = disabled;
        self
    }

    /// Marks the field invalid: `danger` border, and the hint turns `danger`.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.field.invalid = invalid;
        self
    }

    /// Helper or error text shown under the field.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.field.hint = Some(hint.into());
        self
    }

    /// Builds the field into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.focused &= !self.field.disabled;
        if !self.field.disabled {
            self.auto_key = crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_focus,
                &mut self.value,
                &mut self.focused,
                [None, None],
                None,
            );
        }
        let a11y = eayui_core::Accessible::new(
            eayui_core::AccessRole::MultilineTextInput,
            "Mention input",
        )
        .value(self.value.as_ref())
        .disabled(self.field.disabled);
        let field = self.field.clone();
        let root = self.build_inner(arena, theme);
        arena.set_accessible(root, a11y);
        field.finish(arena, theme, root)
    }

    /// Builds the mention composer into `arena`.
    fn build_inner(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        // Focused built-in field: the core paints caret + selection on the raw text.
        let bound = self
            .auto_key
            .filter(|_| self.focused && !self.value.is_empty());
        let c = &theme.colors;
        let s = resolve_mention_input_style(theme, self.style);
        if self.focused {
            arena.set_text_capture(true);
        }

        let detected = extract_mentions(&self.value);
        let active_query = active_mention_query(&self.value);

        let display = if self.value.is_empty() {
            if self.focused {
                "|".to_string()
            } else {
                "Type @ to mention someone or # for channels...".to_string()
            }
        } else if bound.is_some() {
            self.value.to_string()
        } else if self.focused {
            format!("{}|", self.value)
        } else {
            self.value.to_string()
        };

        let body_txt = text(
            arena,
            display,
            if self.value.is_empty() && !self.focused {
                c.text_muted
            } else {
                c.text
            },
            13.0,
        );
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, body_txt);
        }
        let mut body = div()
            .col()
            .w_full()
            .min_h(72.0)
            .p(12.0)
            .bg(c.canvas)
            .cursor(CursorStyle::Text)
            .child(body_txt);
        if let Some(act) = self.on_focus {
            body = body.on_click(Action::from_id(act)).accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::MultilineTextInput,
                    "Mention input",
                )
                .value(self.value.as_ref())
                .disabled(self.field.disabled),
            );
        }

        let mut toolbar_btns = Vec::new();
        if let Some(a) = self.on_trigger_at {
            toolbar_btns.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .hover_bg(c.accent.with_alpha(0.22))
                    .on_click(Action::from_id(a))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Insert user mention",
                    ))
                    .child(text_mono(arena, "@ Mention", c.accent, 10.5))
                    .build(arena),
            );
        }
        if let Some(a) = self.on_trigger_hash {
            toolbar_btns.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.success.with_alpha(0.14))
                    .hover_bg(c.success.with_alpha(0.22))
                    .on_click(Action::from_id(a))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Insert channel mention",
                    ))
                    .child(text_mono(arena, "# Channel", c.success, 10.5))
                    .build(arena),
            );
        }
        if let Some(a) = self.on_clear {
            toolbar_btns.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.canvas)
                    .hover_bg(c.hover)
                    .border(BORDER_W, s.border)
                    .on_click(Action::from_id(a))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Clear",
                    ))
                    .child(text_medium(arena, "Clear", c.text_muted, 10.5))
                    .build(arena),
            );
        }

        let mut tag_pills = Vec::new();
        for tok in &detected {
            let is_chan = tok.starts_with('#');
            let col = if is_chan { c.success } else { c.accent };
            tag_pills.push(
                div()
                    .px(7.0)
                    .py(2.0)
                    .rounded(theme.radius.full)
                    .bg(col.with_alpha(0.14))
                    .border(BORDER_W, col.with_alpha(0.35))
                    .child(text_mono(arena, tok.as_str(), col, 10.5))
                    .build(arena),
            );
        }

        let composer = div()
            .col()
            .w_full()
            .clip()
            .rounded(s.radius)
            .border(
                if self.focused { 1.5 } else { BORDER_W },
                self.field.border(theme, self.focused, s.border),
            )
            .bg(s.bg)
            .child(body.build(arena))
            .child(
                div()
                    .row()
                    .w_full()
                    .wrap()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .px(10.0)
                    .py(7.0)
                    .bg(s.bg)
                    .border(BORDER_W, s.border)
                    .child(
                        div()
                            .row()
                            .items_center()
                            .gap(5.0)
                            .children(toolbar_btns)
                            .build(arena),
                    )
                    .child(if tag_pills.is_empty() {
                        text_mono(arena, "0 tokens", c.text_muted, 10.0)
                    } else {
                        div().row().wrap().gap(4.0).children(tag_pills).build(arena)
                    })
                    .build(arena),
            )
            .build(arena);

        let mut root_kids = vec![composer];

        // Live GPU autocomplete popup when typing `@...` or `#...`
        if let Some((kind, query)) = active_query {
            let q_lower = query.to_ascii_lowercase();
            let mut popup_rows = Vec::new();
            for (idx, cand) in self.candidates.iter().enumerate() {
                if cand.kind != kind {
                    continue;
                }
                let matches = q_lower.is_empty()
                    || cand.handle.to_ascii_lowercase().contains(&q_lower)
                    || cand.display.to_ascii_lowercase().contains(&q_lower);
                if !matches {
                    continue;
                }
                let prefix = match cand.kind {
                    MentionKind::User => "@",
                    MentionKind::Channel => "#",
                };
                let badge_col = match cand.kind {
                    MentionKind::User => c.accent,
                    MentionKind::Channel => c.success,
                };
                let initial = cand.display.chars().next().unwrap_or('?').to_string();
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(7.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .child(
                        div()
                            .row()
                            .items_center()
                            .gap(8.0)
                            .child(
                                div()
                                    .w(24.0)
                                    .h(24.0)
                                    .row()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme.radius.full)
                                    .bg(badge_col.with_alpha(0.18))
                                    .child(text_semibold(arena, initial, badge_col, 11.0))
                                    .build(arena),
                            )
                            .child(
                                div()
                                    .col()
                                    .child(text_medium(arena, cand.display.as_ref(), c.text, 12.0))
                                    .child(text_mono(
                                        arena,
                                        format!("{prefix}{}", cand.handle),
                                        badge_col,
                                        10.5,
                                    ))
                                    .build(arena),
                            )
                            .build(arena),
                    )
                    .child(text(arena, cand.role.as_ref(), c.text_muted, 10.5));
                if let Some(base) = self.on_pick_base {
                    row = row
                        .on_click(Action::from_id(base + idx as ActionId))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::ListBoxOption,
                            format!("{} ({prefix}{})", cand.display, cand.handle),
                        ));
                }
                popup_rows.push(row.build(arena));
            }
            if !popup_rows.is_empty() {
                let heading = match kind {
                    MentionKind::User => "People matching @",
                    MentionKind::Channel => "Channels matching #",
                };
                root_kids.push(
                    div()
                        .col()
                        .w_full()
                        .p(6.0)
                        .gap(2.0)
                        .rounded(s.radius)
                        .bg(c.surface)
                        .border(BORDER_W, s.border)
                        .box_shadow(theme.shadow.md)
                        .blocks_pointer()
                        .child(
                            div()
                                .px(8.0)
                                .py(4.0)
                                .child(text_mono(
                                    arena,
                                    format!("{heading}{query}"),
                                    c.text_muted,
                                    10.0,
                                ))
                                .build(arena),
                        )
                        .children(popup_rows)
                        .build(arena),
                );
            }
        }

        div()
            .col()
            .w_full()
            .gap(6.0)
            .children(root_kids)
            .build(arena)
    }
}
