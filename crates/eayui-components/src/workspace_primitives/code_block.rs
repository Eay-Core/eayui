use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono};

use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

/// Per-instance style overrides for [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CodeBlockStyle {
    /// Override code canvas background colour.
    pub bg: Option<Rgba>,
    /// Override header strip background colour.
    pub header_bg: Option<Rgba>,
    /// Override hairline border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCodeBlockStyle {
    /// Code body background colour.
    pub bg: Rgba,
    /// Header bar background colour.
    pub header_bg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`CodeBlock`].
#[must_use]
pub fn resolve_code_block_style(
    theme: &EayTheme,
    overrides: CodeBlockStyle,
) -> ResolvedCodeBlockStyle {
    let c = &theme.colors;
    ResolvedCodeBlockStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_bg: overrides.header_bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Monospace [`CodeBlock`] container with optional filename/language header,
/// line numbers, and interactive copy button.
#[derive(Debug, Clone)]
pub struct CodeBlock<'a> {
    code: Cow<'a, str>,
    language: Option<Cow<'a, str>>,
    filename: Option<Cow<'a, str>>,
    line_numbers: bool,
    copied: bool,
    on_copy: Option<ActionId>,
    style: CodeBlockStyle,
}

impl<'a> CodeBlock<'a> {
    /// Creates a new [`CodeBlock`] displaying `code`.
    #[must_use]
    pub fn new(code: impl Into<Cow<'a, str>>) -> Self {
        Self {
            code: code.into(),
            language: None,
            filename: None,
            line_numbers: true,
            copied: false,
            on_copy: None,
            style: CodeBlockStyle::default(),
        }
    }

    /// Sets the language badge label (e.g. `"rust"`, `"wgsl"`, `"toml"`).
    #[must_use]
    pub fn language(mut self, language: impl Into<Cow<'a, str>>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Sets an optional filename in the header bar (e.g. `"src/main.rs"`).
    #[must_use]
    pub fn filename(mut self, filename: impl Into<Cow<'a, str>>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    /// Enables or disables left gutter line numbers (default `true`).
    #[must_use]
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Displays copied confirmation state (`"Copied"` + checkmark icon).
    #[must_use]
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Attaches a copy button action ID to the header bar.
    #[must_use]
    pub fn on_copy(mut self, action: ActionId) -> Self {
        self.on_copy = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CodeBlockStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the code block into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_code_block_style(theme, self.style);
        let c = &theme.colors;
        let mut sections = Vec::new();

        if self.filename.is_some() || self.language.is_some() || self.on_copy.is_some() {
            let mut left_parts = Vec::new();
            if let Some(fname) = self.filename {
                left_parts.push(
                    Icon::new(IconKind::File)
                        .size(12.0)
                        .color(c.text_muted)
                        .build(arena, theme),
                );
                left_parts.push(text_mono(arena, fname, c.text, theme.type_scale.caption));
            }
            if let Some(lang) = self.language {
                left_parts.push(
                    Badge::new(lang)
                        .tone(BadgeTone::Neutral)
                        .build(arena, theme),
                );
            }
            let left = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(left_parts)
                .build(arena);

            let mut hdr_parts = vec![left];
            if let Some(copy_act) = self.on_copy {
                let ic = if self.copied {
                    IconKind::Check
                } else {
                    IconKind::Copy
                };
                let lbl = if self.copied { "Copied" } else { "Copy" };
                let fg = if self.copied {
                    c.success
                } else {
                    c.text_secondary
                };
                let copy_btn = div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(theme.space.sm)
                    .py(3.0)
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .on_click(copy_act)
                    .children([
                        Icon::new(ic).size(12.0).color(fg).build(arena, theme),
                        text_medium(arena, lbl, fg, theme.type_scale.caption),
                    ])
                    .build(arena);
                hdr_parts.push(copy_btn);
            }

            sections.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(theme.space.md)
                    .py(theme.space.xs)
                    .bg(s.header_bg)
                    .border(BORDER_W, s.border)
                    .children(hdr_parts)
                    .build(arena),
            );
        }

        let lines: Vec<NodeId> = self
            .code
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                let mut row_parts = Vec::new();
                if self.line_numbers {
                    let num = div()
                        .row()
                        .w(26.0)
                        .justify_end()
                        .child(text_mono(
                            arena,
                            format!("{}", idx + 1),
                            c.text_muted,
                            theme.type_scale.caption,
                        ))
                        .build(arena);
                    row_parts.push(num);
                }
                let content = if line.is_empty() { " " } else { line };
                row_parts.push(text_mono(
                    arena,
                    content,
                    c.text_secondary,
                    theme.type_scale.small,
                ));
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(theme.space.sm)
                    .children(row_parts)
                    .build(arena)
            })
            .collect();

        sections.push(
            div()
                .col()
                .w_full()
                .gap(3.0)
                .p(theme.space.md)
                .bg(s.bg)
                .children(lines)
                .build(arena),
        );

        div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip()
            .children(sections)
            .build(arena)
    }
}
