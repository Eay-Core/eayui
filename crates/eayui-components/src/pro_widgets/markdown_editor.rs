//! `MarkdownEditor` — pure Rust GPU Markdown editor & preview component with
//! `Write | Split | Preview` modes, rich `Typeset` inline rendering, multiple chrome
//! variants (`Default`, `Minimal`, `Borderless`, `Document`), and word-wrapped syntax editing.

use crate::icons::{Icon, IconKind};
use crate::typeset::TypesetConfig;
use crate::{Button, ButtonSize, ButtonVariant};
use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, ScrollId, UiArena, div, text_medium,
    text_mono, text_no_wrap,
};

/// Active view layout for [`MarkdownEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkdownEditorMode {
    /// Raw Markdown source editor only.
    Write,
    /// Side-by-side Markdown source + live `Typeset` GPU preview.
    #[default]
    Split,
    /// Full-width rendered `Typeset` preview only.
    Preview,
}

/// Visual chrome variant for [`MarkdownEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkdownEditorVariant {
    /// Full bordered workbench with toolbar, mode switcher, and status bar.
    #[default]
    Default,
    /// Compact distraction-free chrome with subtle border and light padding.
    Minimal,
    /// Borderless embedded canvas suitable for drawers, panels, and cards.
    Borderless,
    /// Spacious editorial document surface with generous padding and `TypesetConfig::docs()`.
    Document,
}

/// `(before, after)` Markdown each toolbar button wraps around the selection / caret
/// (`H2 | B | I | Code | List | Task | Quote | Table`).
const MARKDOWN_WRAPS: [(&str, &str); 8] = [
    ("\n## ", ""),
    ("**", "**"),
    ("*", "*"),
    ("`", "`"),
    ("\n- ", ""),
    ("\n- [ ] ", ""),
    ("\n> ", ""),
    ("\n| Column | Value |\n| --- | --- |\n| ", " |"),
];

/// Interactive pure-Rust Markdown editor & preview widget powered by [`crate::Typeset`].
///
/// Supports standalone preview ([`MarkdownEditor::preview_only`]), dedicated editor
/// ([`MarkdownEditor::editor_only`]), and full `Write | Split | Preview` authoring.
#[derive(Debug, Clone)]
pub struct MarkdownEditor<'a> {
    pub(super) value: &'a str,
    pub(super) mode: MarkdownEditorMode,
    pub(super) variant: MarkdownEditorVariant,
    pub(super) focused: bool,
    pub(super) on_focus: ActionId,
    pub(super) on_mode_base: ActionId,
    pub(super) on_insert_base: ActionId,
    pub(super) on_copy: Option<(ActionId, bool)>,
    pub(super) title: Option<&'a str>,
    pub(super) placeholder: &'a str,
    pub(super) show_toolbar: bool,
    pub(super) show_mode_switcher: bool,
    pub(super) show_footer: bool,
    pub(super) show_line_numbers: bool,
    pub(super) min_height: f32,
    pub(super) height: Option<f32>,
    pub(super) scroll_ids: Option<(ScrollId, ScrollId)>,
    pub(super) typeset_config: Option<TypesetConfig>,
    pub(super) field_id: Option<u64>,
}

impl<'a> MarkdownEditor<'a> {
    /// Creates a full interactive [`MarkdownEditor`] bound to `value`.
    ///
    /// - `on_mode(0..3)` switches `Write`, `Split`, `Preview`.
    /// - `on_insert(0..8)` inserts `H2`, `Bold`, `Italic`, `Code`, `List`, `Task`, `Quote`, `Table`
    ///   (app-wired editors only; built-in ones format the selection themselves).
    #[must_use]
    pub fn new<Mm: eayui_core::Message, Mi: eayui_core::Message>(
        value: &'a str,
        mode: MarkdownEditorMode,
        on_focus: impl Into<Action>,
        on_mode: impl Fn(usize) -> Mm + 'static,
        on_insert: impl Fn(usize) -> Mi + 'static,
    ) -> Self {
        Self {
            value,
            mode,
            variant: MarkdownEditorVariant::Default,
            focused: false,
            on_focus: on_focus.into().id(),
            on_mode_base: eayui_core::indexed(on_mode),
            on_insert_base: eayui_core::indexed(on_insert),
            on_copy: None,
            title: None,
            placeholder: "Write Markdown here...",
            show_toolbar: true,
            show_mode_switcher: true,
            show_footer: true,
            show_line_numbers: true,
            min_height: 220.0,
            height: None,
            scroll_ids: None,
            typeset_config: None,
            field_id: None,
        }
    }

    /// Creates a standalone read-only Markdown preview card (no formatting toolbar or mode switcher).
    #[must_use]
    pub const fn preview_only(value: &'a str) -> Self {
        Self {
            value,
            mode: MarkdownEditorMode::Preview,
            variant: MarkdownEditorVariant::Default,
            focused: false,
            on_focus: 0,
            on_mode_base: 0,
            on_insert_base: 0,
            on_copy: None,
            title: None,
            placeholder: "",
            show_toolbar: false,
            show_mode_switcher: false,
            show_footer: false,
            show_line_numbers: false,
            min_height: 120.0,
            height: None,
            scroll_ids: None,
            typeset_config: None,
            field_id: None,
        }
    }

    /// Creates a dedicated editor-only Markdown composer (hides mode switcher & preview pane).
    #[must_use]
    pub fn editor_only<M: eayui_core::Message>(
        value: &'a str,
        on_focus: impl Into<Action>,
        on_insert: impl Fn(usize) -> M + 'static,
    ) -> Self {
        Self {
            value,
            mode: MarkdownEditorMode::Write,
            variant: MarkdownEditorVariant::Default,
            focused: false,
            on_focus: on_focus.into().id(),
            on_mode_base: 0,
            on_insert_base: eayui_core::indexed(on_insert),
            on_copy: None,
            title: None,
            placeholder: "Write Markdown here...",
            show_toolbar: true,
            show_mode_switcher: false,
            show_footer: true,
            show_line_numbers: true,
            min_height: 180.0,
            height: None,
            scroll_ids: None,
            typeset_config: None,
            field_id: None,
        }
    }

    /// Selects the visual chrome [`MarkdownEditorVariant`].
    #[must_use]
    pub const fn variant(mut self, variant: MarkdownEditorVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Marks the source editor pane as keyboard-focused.
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Displays an optional document filename or title label in the header bar (e.g. `"README.md"`).
    #[must_use]
    pub const fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Sets placeholder text rendered when `value` is empty.
    #[must_use]
    pub const fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Shows or hides the formatting buttons in the top bar.
    #[must_use]
    pub const fn show_toolbar(mut self, show: bool) -> Self {
        self.show_toolbar = show;
        self
    }

    /// Shows or hides the `Write | Split | Preview` mode switcher.
    #[must_use]
    pub const fn show_mode_switcher(mut self, show: bool) -> Self {
        self.show_mode_switcher = show;
        self
    }

    /// Shows or hides the bottom status footer (`INSERT`, `Ln/Col`, word count, read time).
    #[must_use]
    pub const fn show_footer(mut self, show: bool) -> Self {
        self.show_footer = show;
        self
    }

    /// Shows or hides the line-number gutter in the source editor pane.
    #[must_use]
    pub const fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Sets the minimum content pane height in logical pixels.
    #[must_use]
    pub const fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = min_height;
        self
    }

    /// Sets a fixed scrollable body height in logical pixels (best paired with [`Self::scroll_ids`]).
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Attaches independent vertical [`ScrollId`]s for the source and preview panes.
    #[must_use]
    pub const fn scroll_ids(mut self, source_scroll: ScrollId, preview_scroll: ScrollId) -> Self {
        self.scroll_ids = Some((source_scroll, preview_scroll));
        self
    }

    /// Overrides the [`TypesetConfig`] used by the rendered preview pane.
    #[must_use]
    pub const fn typeset_config(mut self, config: TypesetConfig) -> Self {
        self.typeset_config = Some(config);
        self
    }

    /// Attaches an optional Copy Markdown button in the header bar.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>, copied: bool) -> Self {
        let action = action.into().id();
        self.on_copy = Some((action, copied));
        self
    }

    /// Connects the source pane to the built-in editing engine (`UiArena::text_field`)
    /// so caret placement, drag selection, arrows, clipboard, and undo/redo work natively
    /// while edits flow back to the app via `EayApp::on_field_change`.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Builds the GPU Markdown editor/preview tree.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut value_cow = std::borrow::Cow::Borrowed(self.value);
        let mut focus_opt = (self.on_focus != eayui_core::AUTO_ACTION).then_some(self.on_focus);
        let auto_key = if self.mode == MarkdownEditorMode::Preview {
            None
        } else {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut focus_opt,
                &mut value_cow,
                &mut self.focused,
                [self.title, Some(self.placeholder)],
                Some(|_| true),
            )
        };
        if let Some(act) = focus_opt {
            self.on_focus = act;
        }
        if self.focused && auto_key.is_none() {
            arena.set_text_capture(true);
        }
        let live_value = value_cow.as_ref();
        let c = &theme.colors;
        let is_minimal = self.variant == MarkdownEditorVariant::Minimal;
        let is_borderless = self.variant == MarkdownEditorVariant::Borderless;
        let is_document = self.variant == MarkdownEditorVariant::Document;
        let show_fmt = self.show_toolbar && self.mode != MarkdownEditorMode::Preview;
        let show_header =
            show_fmt || self.show_mode_switcher || self.title.is_some() || self.on_copy.is_some();

        let mut parts: Vec<NodeId> = Vec::with_capacity(5);

        if show_header {
            let mut left_items: Vec<NodeId> = Vec::new();
            if let Some(doc_title) = self.title {
                let title_raw = text_medium(arena, doc_title, c.text, 12.0);
                let title_lbl = text_no_wrap(arena, title_raw);
                let title_chip = div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        Icon::new(IconKind::Markdown)
                            .size(13.0)
                            .color(c.accent)
                            .build(arena, theme),
                        title_lbl,
                    ])
                    .build(arena);
                left_items.push(title_chip);
            }

            if show_fmt {
                let tools: [(&str, &str, IconKind); 8] = [
                    ("H2", "Heading 2", IconKind::Heading2),
                    ("B", "Bold", IconKind::Bold),
                    ("I", "Italic", IconKind::Italic),
                    ("Code", "Code", IconKind::Code),
                    ("List", "Bullet list", IconKind::List),
                    ("Task", "Task list", IconKind::CheckSquare),
                    ("Quote", "Blockquote", IconKind::Quote),
                    ("Table", "Insert table", IconKind::Table),
                ];
                let tool_count = if is_minimal { 5 } else { tools.len() };
                for (i, &(lbl, a11y_lbl, icon_kind)) in tools.iter().take(tool_count).enumerate() {
                    // Built-in editing engine: format the selection / caret of this
                    // editor's own field; otherwise the app's insert action.
                    let act = match auto_key {
                        Some(k) => {
                            let (before, after) = MARKDOWN_WRAPS[i];
                            arena.auto_field_wrap_action(k, before, after)
                        }
                        None => self.on_insert_base + i as u64,
                    };
                    let icon_node = Icon::new(icon_kind)
                        .size(12.0)
                        .color(c.text_secondary)
                        .build(arena, theme);
                    let mut btn_kids = vec![icon_node];
                    if !is_minimal || matches!(lbl, "H2" | "Code" | "List") {
                        let txt_raw = text_mono(arena, lbl, c.text_secondary, 10.5);
                        btn_kids.push(text_no_wrap(arena, txt_raw));
                    }
                    let btn = div()
                        .row()
                        .shrink_0()
                        .items_center()
                        .gap(4.0)
                        .px(7.0)
                        .py(4.0)
                        .rounded(theme.radius.sm)
                        .bg(c.surface)
                        .border(1.0, c.border)
                        .hover_bg(c.hover)
                        .press_scale(0.96)
                        .cursor(CursorStyle::Pointer)
                        .on_click(Action::from_id(act))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            a11y_lbl,
                        ))
                        .children(btn_kids)
                        .build(arena);
                    left_items.push(btn);
                }
            }

            let mut right_items: Vec<NodeId> = Vec::new();
            if let Some((copy_act, copied)) = self.on_copy {
                right_items.push(
                    Button::new(if copied { "Copied" } else { "Copy" })
                        .leading_icon(if copied {
                            IconKind::Check
                        } else {
                            IconKind::Copy
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(Action::from_id(copy_act))
                        .build(arena, theme),
                );
            }

            if self.show_mode_switcher {
                let modes: [(&str, IconKind, MarkdownEditorMode); 3] = [
                    ("Write", IconKind::Pencil, MarkdownEditorMode::Write),
                    ("Split", IconKind::Columns, MarkdownEditorMode::Split),
                    ("Preview", IconKind::Eye, MarkdownEditorMode::Preview),
                ];
                let mode_btns: Vec<NodeId> = modes
                    .into_iter()
                    .enumerate()
                    .map(|(i, (lbl, icon_kind, m))| {
                        let active = self.mode == m;
                        let fg = if active { c.on_accent } else { c.text_muted };
                        let txt_raw = text_medium(arena, lbl, fg, 11.5);
                        let txt = text_no_wrap(arena, txt_raw);
                        div()
                            .row()
                            .shrink_0()
                            .items_center()
                            .gap(5.0)
                            .px(9.0)
                            .py(4.0)
                            .rounded(theme.radius.sm)
                            .bg(if active {
                                c.accent
                            } else {
                                c.surface.with_alpha(0.0)
                            })
                            .hover_bg(if active { c.accent } else { c.hover })
                            .cursor(CursorStyle::Pointer)
                            .on_click(Action::from_id(self.on_mode_base + i as u64))
                            .accessible(
                                eayui_core::Accessible::new(eayui_core::AccessRole::Tab, lbl)
                                    .selected(active),
                            )
                            .children([
                                Icon::new(icon_kind)
                                    .size(12.0)
                                    .color(fg)
                                    .build(arena, theme),
                                txt,
                            ])
                            .build(arena)
                    })
                    .collect();
                let seg = div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(2.0)
                    .p(2.0)
                    .rounded(theme.radius.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .children(mode_btns)
                    .build(arena);
                right_items.push(seg);
            }

            let left_grp = div()
                .row()
                .wrap()
                .items_center()
                .gap(5.0)
                .children(left_items)
                .build(arena);
            let right_grp = div()
                .row()
                .shrink_0()
                .items_center()
                .gap(6.0)
                .children(right_items)
                .build(arena);
            let toolbar = div()
                .row()
                .wrap()
                .w_full()
                .shrink_0()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(if is_minimal { 8.0 } else { 10.0 })
                .py(if is_minimal { 6.0 } else { 8.0 })
                .bg(c.elevated)
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Toolbar,
                    "Markdown toolbar",
                ))
                .children([left_grp, right_grp])
                .build(arena);
            parts.push(toolbar);
            parts.push(div().w_full().h(1.0).shrink_0().bg(c.border).build(arena));
        }

        let body = match self.mode {
            MarkdownEditorMode::Write => {
                let pane = self.build_source_pane(arena, theme, live_value, auto_key);
                let mut row = div().row().w_full().shrink_0().child(pane);
                if let Some(h) = self.height {
                    row = row.h(h);
                }
                row.build(arena)
            }
            MarkdownEditorMode::Preview => {
                let pane = self.build_preview_pane(arena, theme, live_value, is_document);
                let mut row = div().row().w_full().shrink_0().child(pane);
                if let Some(h) = self.height {
                    row = row.h(h);
                }
                row.build(arena)
            }
            MarkdownEditorMode::Split => {
                let src = self.build_source_pane(arena, theme, live_value, auto_key);
                let sep = div().w(1.0).shrink_0().bg(c.border).build(arena);
                let prev = self.build_preview_pane(arena, theme, live_value, is_document);
                let mut row = div().row().w_full().shrink_0().children([src, sep, prev]);
                if let Some(h) = self.height {
                    row = row.h(h);
                }
                row.build(arena)
            }
        };
        parts.push(body);

        if self.show_footer {
            parts.push(div().w_full().h(1.0).shrink_0().bg(c.border).build(arena));
            parts.push(self.build_footer(arena, theme, live_value));
        }

        let mut root = div().col().w_full().shrink_0().clip().bg(if is_borderless {
            c.canvas
        } else {
            c.surface
        });
        if !is_borderless {
            root = root
                .border(
                    1.0,
                    if self.focused {
                        c.focus_ring
                    } else if is_minimal {
                        c.border
                    } else {
                        c.border_strong
                    },
                )
                .rounded(theme.radius.lg);
        }
        root.accessible(
            eayui_core::Accessible::new(
                eayui_core::AccessRole::MultilineTextInput,
                self.title.unwrap_or("Markdown editor"),
            )
            .value(self.value),
        )
        .children(parts)
        .build(arena)
    }
}
