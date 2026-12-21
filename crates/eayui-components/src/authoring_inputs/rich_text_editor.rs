use crate::BORDER_W;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_bold, text_medium, text_mono, text_semibold,
};

/// Block formatting style inside a [`RichTextEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RichBlockKind {
    /// Large section heading (`H1`).
    Heading1,
    /// Sub-section heading (`H2`).
    Heading2,
    /// Standard paragraph block.
    #[default]
    Paragraph,
    /// Left-accented pull quote.
    Quote,
    /// Bulleted list item.
    Bullet,
    /// Interactive checklist item.
    Checklist,
    /// Monospace inline code block.
    Code,
}

/// A single editable block inside [`RichTextEditor`].
#[derive(Debug, Clone)]
pub struct RichBlock {
    /// Formatting type of this block.
    pub kind: RichBlockKind,
    /// Plain text content of this block.
    pub text: String,
    /// Checked state for [`RichBlockKind::Checklist`] blocks.
    pub checked: bool,
    /// Bold emphasis toggle for paragraph/list text.
    pub bold: bool,
}

impl RichBlock {
    /// Creates a new [`RichBlock`] with `kind` and `text`.
    pub fn new(kind: RichBlockKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            checked: false,
            bold: false,
        }
    }

    /// Sets the checklist checked state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets bold emphasis.
    pub fn bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }
}

/// Visual overrides for [`RichTextEditor`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RichTextEditorStyle {
    /// Editor surface background override.
    pub bg: Option<Rgba>,
    /// Outer border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`RichTextEditor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedRichTextEditorStyle {
    /// Editor surface background.
    pub bg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`RichTextEditor`].
#[must_use]
pub fn resolve_rich_text_editor_style(
    theme: &EayTheme,
    style: RichTextEditorStyle,
) -> ResolvedRichTextEditorStyle {
    ResolvedRichTextEditorStyle {
        bg: style.bg.unwrap_or(theme.colors.surface),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// Block-based GPU WYSIWYG rich-text editor with formatting toolbar and `/` slash command menu.
pub struct RichTextEditor<'a> {
    blocks: &'a [RichBlock],
    active_block: usize,
    focused: bool,
    slash_open: bool,
    on_block_click_base: Option<ActionId>,
    on_check_toggle_base: Option<ActionId>,
    on_format_base: Option<ActionId>,
    on_bold_toggle: Option<ActionId>,
    on_add_block: Option<ActionId>,
    on_slash_toggle: Option<ActionId>,
    style: RichTextEditorStyle,
}

impl<'a> RichTextEditor<'a> {
    /// Creates a new [`RichTextEditor`] over `blocks`.
    pub fn new(blocks: &'a [RichBlock]) -> Self {
        Self {
            blocks,
            active_block: 0,
            focused: false,
            slash_open: false,
            on_block_click_base: None,
            on_check_toggle_base: None,
            on_format_base: None,
            on_bold_toggle: None,
            on_add_block: None,
            on_slash_toggle: None,
            style: RichTextEditorStyle::default(),
        }
    }

    /// Sets the currently active block index.
    pub fn active_block(mut self, idx: usize) -> Self {
        self.active_block = idx;
        self
    }

    /// Enables live caret & keyboard text capture.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Displays the `/` slash-command insert menu below the toolbar.
    pub fn slash_open(mut self, open: bool) -> Self {
        self.slash_open = open;
        self
    }

    /// Sets the message for clicking block `i`: `make(i)` for index `i` (`base + i`).
    pub fn on_block_click<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_block_click_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets the message for toggling checklist block `i`: `make(i)` for index `i` (`base + i`).
    pub fn on_check_toggle<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_check_toggle_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets base [`ActionId`] for the 7 block kind buttons (`0..7`).
    pub fn on_format<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_format_base = Some(eayui_core::indexed(make));
        self
    }

    /// Sets action for toggling bold emphasis on the active block.
    pub fn on_bold_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_bold_toggle = Some(action.into().id());
        self
    }

    /// Sets action for inserting a new paragraph block.
    pub fn on_add_block(mut self, action: impl Into<Action>) -> Self {
        self.on_add_block = Some(action.into().id());
        self
    }

    /// Sets action for toggling the `/` slash command menu.
    pub fn on_slash_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_slash_toggle = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: RichTextEditorStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the rich-text editor into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_rich_text_editor_style(theme, self.style);
        if self.focused {
            arena.set_text_capture(true);
        }
        let active = self.blocks.get(self.active_block);
        let active_kind = active.map(|b| b.kind).unwrap_or(RichBlockKind::Paragraph);
        let active_bold = active.is_some_and(|b| b.bold);

        let kinds = [
            ("H1", RichBlockKind::Heading1),
            ("H2", RichBlockKind::Heading2),
            ("Body", RichBlockKind::Paragraph),
            ("Quote", RichBlockKind::Quote),
            ("List", RichBlockKind::Bullet),
            ("Todo", RichBlockKind::Checklist),
            ("Code", RichBlockKind::Code),
        ];

        let mut tool_btns = Vec::new();
        for (idx, (lbl, kind)) in kinds.iter().enumerate() {
            let sel = active_kind == *kind;
            let mut b = div()
                .px(7.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(if sel {
                    c.accent.with_alpha(0.18)
                } else {
                    c.canvas
                })
                .hover_bg(c.hover)
                .border(BORDER_W, if sel { c.accent } else { s.border })
                .child(text_medium(
                    arena,
                    *lbl,
                    if sel { c.accent } else { c.text_muted },
                    10.5,
                ));
            if let Some(base) = self.on_format_base {
                b = b.on_click(Action::from_id(base + idx as ActionId));
            }
            b = b.accessible(Accessible::new(AccessRole::Button, *lbl).selected(sel));
            tool_btns.push(b.build(arena));
        }

        if let Some(act) = self.on_bold_toggle {
            tool_btns.push(
                div()
                    .px(7.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(if active_bold { c.accent } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(BORDER_W, if active_bold { c.accent } else { s.border })
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Bold").checked(active_bold))
                    .child(text_bold(
                        arena,
                        "B",
                        if active_bold { c.on_accent } else { c.text },
                        10.5,
                    ))
                    .build(arena),
            );
        }

        let mut right_tools = Vec::new();
        if let Some(act) = self.on_slash_toggle {
            right_tools.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(if self.slash_open {
                        c.accent.with_alpha(0.18)
                    } else {
                        c.canvas
                    })
                    .hover_bg(c.hover)
                    .border(BORDER_W, if self.slash_open { c.accent } else { s.border })
                    .on_click(Action::from_id(act))
                    .accessible(
                        Accessible::new(AccessRole::Button, "Insert block")
                            .expanded(self.slash_open),
                    )
                    .child(text_mono(
                        arena,
                        "/ Insert",
                        if self.slash_open {
                            c.accent
                        } else {
                            c.text_muted
                        },
                        10.5,
                    ))
                    .build(arena),
            );
        }
        if let Some(act) = self.on_add_block {
            right_tools.push(
                div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .hover_bg(c.accent.with_alpha(0.22))
                    .border(BORDER_W, c.accent.with_alpha(0.35))
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Add block"))
                    .child(text_medium(arena, "+ Block", c.accent, 10.5))
                    .build(arena),
            );
        }

        let toolbar = div()
            .row()
            .w_full()
            .wrap()
            .items_center()
            .justify_between()
            .gap(6.0)
            .px(10.0)
            .py(8.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .accessible(Accessible::new(AccessRole::Toolbar, "Formatting toolbar"))
            .child(
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(4.0)
                    .children(tool_btns)
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .children(right_tools)
                    .build(arena),
            )
            .build(arena);

        let mut body_children = Vec::new();
        if self.slash_open {
            let mut slash_items = Vec::new();
            for (idx, (lbl, _)) in kinds.iter().enumerate() {
                let mut item = div()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(BORDER_W, s.border)
                    .child(text_mono(
                        arena,
                        format!("/{}", lbl.to_lowercase()),
                        c.accent,
                        10.5,
                    ));
                if let Some(base) = self.on_format_base {
                    item = item
                        .on_click(Action::from_id(base + idx as ActionId))
                        .accessible(Accessible::new(
                            AccessRole::MenuItem,
                            format!("Insert {lbl}"),
                        ));
                }
                slash_items.push(item.build(arena));
            }
            body_children.push(
                div()
                    .row()
                    .w_full()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(7.0)
                    .rounded(theme.radius.md)
                    .bg(c.accent.with_alpha(0.08))
                    .border(BORDER_W, c.accent.with_alpha(0.3))
                    .child(text_medium(arena, "Slash commands:", c.text_muted, 10.5))
                    .children(slash_items)
                    .build(arena),
            );
        }

        let mut word_count = 0usize;
        let mut char_count = 0usize;

        for (idx, block) in self.blocks.iter().enumerate() {
            word_count += block.text.split_whitespace().count();
            char_count += block.text.chars().count();
            let is_active = idx == self.active_block && self.focused;
            let display = if is_active {
                format!("{}|", block.text)
            } else if block.text.is_empty() {
                "Type here or press / for commands...".to_string()
            } else {
                block.text.clone()
            };
            let txt_col = if (block.text.is_empty() && !is_active)
                || (block.kind == RichBlockKind::Checklist && block.checked)
            {
                c.text_muted
            } else {
                c.text
            };

            let content_node = match block.kind {
                RichBlockKind::Heading1 => text_bold(arena, display, txt_col, 19.0),
                RichBlockKind::Heading2 => text_semibold(arena, display, txt_col, 15.0),
                RichBlockKind::Code => div()
                    .w_full()
                    .px(10.0)
                    .py(7.0)
                    .rounded(theme.radius.sm)
                    .bg(c.canvas)
                    .border(BORDER_W, s.border)
                    .child(text_mono(arena, display, c.accent, 11.5))
                    .build(arena),
                RichBlockKind::Quote => div()
                    .row()
                    .w_full()
                    .gap(10.0)
                    .items_stretch()
                    .child(div().w(3.0).rounded(2.0).bg(c.accent).build(arena))
                    .child(text_medium(arena, display, c.text_muted, 13.0))
                    .build(arena),
                RichBlockKind::Bullet => div()
                    .row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .child(
                        div()
                            .w(5.0)
                            .h(5.0)
                            .rounded(theme.radius.full)
                            .bg(c.accent)
                            .build(arena),
                    )
                    .child(if block.bold {
                        text_semibold(arena, display, txt_col, 13.0)
                    } else {
                        text(arena, display, txt_col, 13.0)
                    })
                    .build(arena),
                RichBlockKind::Checklist => {
                    let mut chk = div()
                        .w(15.0)
                        .h(15.0)
                        .row()
                        .items_center()
                        .justify_center()
                        .rounded(theme.radius.sm)
                        .bg(if block.checked { c.accent } else { c.canvas })
                        .border(BORDER_W, if block.checked { c.accent } else { s.border })
                        .child(if block.checked {
                            crate::Icon::new(crate::IconKind::Check)
                                .size(10.0)
                                .color(c.on_accent)
                                .build(arena, theme)
                        } else {
                            text_mono(arena, "", c.on_accent, 10.0)
                        });
                    if let Some(base) = self.on_check_toggle_base {
                        let lbl = if block.text.is_empty() {
                            format!("Checklist item {}", idx + 1)
                        } else {
                            block.text.clone()
                        };
                        let a11y =
                            Accessible::new(AccessRole::CheckBox, lbl).checked(block.checked);
                        chk = chk
                            .on_click(Action::from_id(base + idx as ActionId))
                            .accessible(a11y);
                    }
                    div()
                        .row()
                        .w_full()
                        .gap(8.0)
                        .items_center()
                        .child(chk.build(arena))
                        .child(if block.bold {
                            text_semibold(arena, display, txt_col, 13.0)
                        } else {
                            text(arena, display, txt_col, 13.0)
                        })
                        .build(arena)
                }
                RichBlockKind::Paragraph => {
                    if block.bold {
                        text_semibold(arena, display, txt_col, 13.0)
                    } else {
                        text(arena, display, txt_col, 13.0)
                    }
                }
            };

            let mut row = div()
                .row()
                .w_full()
                .px(8.0)
                .py(5.0)
                .rounded(theme.radius.sm)
                .bg(if is_active {
                    c.accent.with_alpha(0.08)
                } else {
                    Rgba::rgba8(0, 0, 0, 0)
                })
                .hover_bg(c.hover.with_alpha(0.45))
                .border(
                    BORDER_W,
                    if is_active {
                        c.accent.with_alpha(0.45)
                    } else {
                        Rgba::rgba8(0, 0, 0, 0)
                    },
                )
                .cursor(CursorStyle::Text)
                .child(content_node);
            if let Some(base) = self.on_block_click_base {
                let lbl = format!("Block {}", idx + 1);
                let a11y = Accessible::new(AccessRole::MultilineTextInput, lbl).value(&block.text);
                row = row
                    .on_click(Action::from_id(base + idx as ActionId))
                    .accessible(a11y);
            }
            body_children.push(row.build(arena));
        }

        let editor_canvas = div()
            .col()
            .w_full()
            .min_h(180.0)
            .p(12.0)
            .gap(6.0)
            .bg(c.canvas)
            .children(body_children)
            .build(arena);

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .child(text_mono(
                arena,
                format!(
                    "{} blocks · {} words · {} chars",
                    self.blocks.len(),
                    word_count,
                    char_count
                ),
                c.text_muted,
                10.5,
            ))
            .child(text_mono(
                arena,
                if self.focused {
                    "Editing · Enter for new block"
                } else {
                    "Click any block to edit"
                },
                if self.focused { c.accent } else { c.text_muted },
                10.5,
            ))
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, if self.focused { c.accent } else { s.border })
            .bg(s.bg)
            .child(toolbar)
            .child(editor_canvas)
            .child(footer)
            .accessible(Accessible::new(
                AccessRole::MultilineTextInput,
                "Rich text editor",
            ))
            .build(arena)
    }
}
