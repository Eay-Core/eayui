//! Monospace [`CodeBlock`] with filename header, line numbers, copy, and syntax spans.

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono};

use super::code_highlight::{CodeTokenKind, highlight_code};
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
        bg: overrides.bg.unwrap_or(c.elevated),
        header_bg: overrides.header_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Monospace [`CodeBlock`] with optional filename/language header, gutter, copy, and highlight.
#[derive(Debug, Clone)]
pub struct CodeBlock<'a> {
    code: Cow<'a, str>,
    language: Option<Cow<'a, str>>,
    filename: Option<Cow<'a, str>>,
    line_numbers: bool,
    highlight: bool,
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
            highlight: true,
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

    /// Enables or disables token highlighting (default `true`).
    #[must_use]
    pub fn highlight(mut self, enabled: bool) -> Self {
        self.highlight = enabled;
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
        let lang = self.language.as_deref();
        let show_header = self.filename.is_some() || lang.is_some() || self.on_copy.is_some();
        let mut sections = Vec::new();

        if show_header {
            sections.push(header_bar(
                arena,
                theme,
                &s,
                self.filename.as_deref(),
                lang,
                self.on_copy,
                self.copied,
            ));
            sections.push(div().w_full().h(BORDER_W).bg(s.border).build(arena));
        }

        let line_count = self.code.lines().count().max(1);
        let gutter_w = gutter_width(line_count);
        let font = theme.type_scale.small;
        let lines: Vec<NodeId> = if self.highlight {
            highlight_code(&self.code, lang)
                .into_iter()
                .enumerate()
                .map(|(idx, spans)| {
                    code_line(
                        arena,
                        theme,
                        &s,
                        idx + 1,
                        gutter_w,
                        self.line_numbers,
                        spans,
                        font,
                    )
                })
                .collect()
        } else {
            self.code
                .lines()
                .enumerate()
                .map(|(idx, line)| {
                    let content = if line.is_empty() { " " } else { line };
                    let spans = vec![super::code_highlight::CodeSpan {
                        text: content.into(),
                        kind: CodeTokenKind::Plain,
                    }];
                    code_line(
                        arena,
                        theme,
                        &s,
                        idx + 1,
                        gutter_w,
                        self.line_numbers,
                        spans,
                        font,
                    )
                })
                .collect()
        };

        sections.push(
            div()
                .col()
                .w_full()
                .gap(2.0)
                .px(theme.space.md)
                .py(theme.space.sm)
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

fn gutter_width(line_count: usize) -> f32 {
    let digits = ((line_count as f32).log10().floor() as usize + 1).max(2);
    (digits as f32) * 8.0 + 8.0
}

fn token_color(theme: &EayTheme, kind: CodeTokenKind) -> Rgba {
    let c = &theme.colors;
    match kind {
        CodeTokenKind::Keyword => c.accent,
        CodeTokenKind::Type => c.text,
        CodeTokenKind::String => c.success,
        CodeTokenKind::Comment => c.text_muted,
        CodeTokenKind::Number => c.warning,
        CodeTokenKind::Punct => c.text_secondary,
        CodeTokenKind::Plain => c.text_secondary,
    }
}

fn header_bar(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeBlockStyle,
    filename: Option<&str>,
    language: Option<&str>,
    on_copy: Option<ActionId>,
    copied: bool,
) -> NodeId {
    let c = &theme.colors;
    let mut left_parts = Vec::new();
    if let Some(fname) = filename {
        left_parts.push(
            Icon::new(IconKind::File)
                .size(12.0)
                .color(c.text_muted)
                .build(arena, theme),
        );
        left_parts.push(text_mono(arena, fname, c.text, theme.type_scale.caption));
    }
    if let Some(lang) = language {
        left_parts.push(
            Badge::new(lang)
                .tone(BadgeTone::Neutral)
                .build(arena, theme),
        );
    }
    if left_parts.is_empty() {
        left_parts.push(text_mono(
            arena,
            "code",
            c.text_muted,
            theme.type_scale.caption,
        ));
    }
    let left = div()
        .row()
        .items_center()
        .gap(theme.space.xs)
        .children(left_parts)
        .build(arena);

    let mut hdr_parts = vec![left, div().grow(1.0).build(arena)];
    if let Some(copy_act) = on_copy {
        let ic = if copied {
            IconKind::Check
        } else {
            IconKind::Copy
        };
        let lbl = if copied { "Copied" } else { "Copy" };
        let fg = if copied { c.success } else { c.text_secondary };
        hdr_parts.push(
            div()
                .row()
                .items_center()
                .gap(5.0)
                .px(theme.space.sm)
                .py(3.0)
                .bg(s.bg)
                .hover_bg(c.hover)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .on_click(copy_act)
                .children([
                    Icon::new(ic).size(12.0).color(fg).build(arena, theme),
                    text_medium(arena, lbl, fg, theme.type_scale.caption),
                ])
                .build(arena),
        );
    }

    div()
        .row()
        .w_full()
        .items_center()
        .gap(theme.space.sm)
        .px(theme.space.md)
        .py(theme.space.xs)
        .bg(s.header_bg)
        .children(hdr_parts)
        .build(arena)
}

fn code_line(
    arena: &mut UiArena,
    theme: &EayTheme,
    _s: &ResolvedCodeBlockStyle,
    line_no: usize,
    gutter_w: f32,
    show_gutter: bool,
    spans: Vec<super::code_highlight::CodeSpan>,
    font: f32,
) -> NodeId {
    let c = &theme.colors;
    let mut row_parts = Vec::new();
    if show_gutter {
        row_parts.push(
            div()
                .row()
                .w(gutter_w)
                .shrink_0()
                .justify_end()
                .child(text_mono(
                    arena,
                    format!("{line_no}"),
                    c.text_muted,
                    theme.type_scale.caption,
                ))
                .build(arena),
        );
    }
    let tokens: Vec<NodeId> = spans
        .into_iter()
        .map(|span| text_mono(arena, span.text, token_color(theme, span.kind), font))
        .collect();
    row_parts.push(
        div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .children(tokens)
            .build(arena),
    );
    div()
        .row()
        .w_full()
        .items_start()
        .gap(theme.space.sm)
        .children(row_parts)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlighted_rust_block_should_emit_header_and_body() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let id = CodeBlock::new("fn main() {\n    let x = 1;\n}")
            .language("rust")
            .filename("main.rs")
            .on_copy(9)
            .build(&mut arena, &theme);
        // header + divider + body
        assert_eq!(arena.nodes[id].children.len(), 3);
    }
}
