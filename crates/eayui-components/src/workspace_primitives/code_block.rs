//! Monospace [`CodeBlock`] with filename header, hairline gutter, highlighted lines,
//! scroll viewport, copy feedback, and syntax spans.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono, text_no_wrap,
};

use super::code_highlight::{
    CodeSpan, CodeTokenKind, code_line_accessible, highlight_code, render_code_line_nodes,
};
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
        bg: overrides.bg.unwrap_or(c.canvas),
        header_bg: overrides.header_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Monospace [`CodeBlock`] with filename/language header, hairline gutter, line emphasis,
/// scrollable viewport, copy action, and syntax highlighting.
#[derive(Debug, Clone)]
pub struct CodeBlock<'a> {
    code: Cow<'a, str>,
    language: Option<Cow<'a, str>>,
    filename: Option<Cow<'a, str>>,
    line_numbers: bool,
    highlight: bool,
    highlighted_lines: Vec<usize>,
    max_height: Option<f32>,
    scroll_id: Option<u64>,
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
            highlighted_lines: Vec::new(),
            max_height: None,
            scroll_id: None,
            copied: false,
            on_copy: None,
            style: CodeBlockStyle::default(),
        }
    }

    /// Sets the language badge label (e.g. `"rust"`, `"ts"`, `"wgsl"`, `"toml"`).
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

    /// Marks 1-based line numbers with a subtle accent highlight band and left bar.
    #[must_use]
    pub fn highlighted_lines(mut self, lines: impl IntoIterator<Item = usize>) -> Self {
        self.highlighted_lines = lines.into_iter().collect();
        self
    }

    /// Constrains the code viewport height and enables vertical scrolling when paired with `scroll_id`.
    #[must_use]
    pub fn max_height(mut self, px: f32) -> Self {
        self.max_height = Some(px.max(72.0));
        self
    }

    /// Attaches a vertical scroll id for long code listings.
    #[must_use]
    pub fn scroll_id(mut self, id: u64) -> Self {
        self.scroll_id = Some(id);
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
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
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

        let line_rows: Vec<Vec<CodeSpan>> = if self.highlight {
            highlight_code(&self.code, lang)
        } else {
            self.code
                .strip_suffix('\n')
                .unwrap_or(&self.code)
                .split('\n')
                .map(|line| {
                    let clean = line.strip_suffix('\r').unwrap_or(line);
                    if clean.is_empty() {
                        Vec::new()
                    } else {
                        vec![CodeSpan {
                            text: clean.to_string(),
                            kind: CodeTokenKind::Plain,
                        }]
                    }
                })
                .collect()
        };
        let line_count = line_rows.len().max(1);

        if show_header {
            sections.push(header_bar(
                arena,
                theme,
                &s,
                self.filename.as_deref(),
                lang,
                line_count,
                self.on_copy,
                self.copied,
            ));
            sections.push(div().w_full().h(BORDER_W).bg(s.border).build(arena));
        }

        let gutter_w = gutter_width(line_count);
        let font = theme.type_scale.small;
        let lines: Vec<NodeId> = line_rows
            .into_iter()
            .enumerate()
            .map(|(idx, spans)| {
                let line_no = idx + 1;
                let emphasized = self.highlighted_lines.contains(&line_no);
                code_line(
                    arena,
                    theme,
                    &s,
                    line_no,
                    gutter_w,
                    self.line_numbers,
                    emphasized,
                    &spans,
                    font,
                )
            })
            .collect();

        let mut body = div()
            .col()
            .w_full()
            .py(theme.space.xs)
            .bg(s.bg)
            .clip()
            .children(lines);
        if let Some(mh) = self.max_height {
            body = body.max_h(mh);
            if let Some(sid) = self.scroll_id {
                body = body.scroll_y(sid);
            }
        }
        sections.push(body.build(arena));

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
    (digits as f32) * 8.0 + 14.0
}

#[allow(clippy::too_many_arguments)]
fn header_bar(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeBlockStyle,
    filename: Option<&str>,
    language: Option<&str>,
    line_count: usize,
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
        let fn_txt = text_mono(arena, fname, c.text, theme.type_scale.caption);
        left_parts.push(text_no_wrap(arena, fn_txt));
    }
    if let Some(lang) = language {
        left_parts.push(
            Badge::new(lang)
                .tone(BadgeTone::Neutral)
                .build(arena, theme),
        );
    }
    if left_parts.is_empty() {
        let fallback = text_mono(arena, "code", c.text_muted, theme.type_scale.caption);
        left_parts.push(text_no_wrap(arena, fallback));
    }
    let left = div()
        .row()
        .items_center()
        .gap(theme.space.xs)
        .children(left_parts)
        .build(arena);

    let cnt_raw = text_mono(arena, format!("{line_count} ln"), c.text_muted, 10.5);
    let mut right_parts = vec![text_no_wrap(arena, cnt_raw)];
    if let Some(copy_act) = on_copy {
        let ic = if copied {
            IconKind::Check
        } else {
            IconKind::Copy
        };
        let lbl = if copied { "Copied" } else { "Copy" };
        let fg = if copied { c.success } else { c.text_secondary };
        let copy_ic = Icon::new(ic).size(12.0).color(fg).build(arena, theme);
        let copy_raw = text_medium(arena, lbl, fg, theme.type_scale.caption);
        let copy_txt = text_no_wrap(arena, copy_raw);
        right_parts.push(
            div()
                .row()
                .items_center()
                .shrink_0()
                .gap(5.0)
                .px(theme.space.sm)
                .py(3.0)
                .bg(s.bg)
                .hover_bg(c.hover)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .on_click(Action::from_id(copy_act))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    if copied { "Copied code" } else { "Copy code" },
                ))
                .children([copy_ic, copy_txt])
                .build(arena),
        );
    }
    let right = div()
        .row()
        .items_center()
        .gap(theme.space.sm)
        .children(right_parts)
        .build(arena);

    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(theme.space.sm)
        .px(theme.space.md)
        .py(theme.space.xs)
        .bg(s.header_bg)
        .children([left, right])
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
fn code_line(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeBlockStyle,
    line_no: usize,
    gutter_w: f32,
    show_gutter: bool,
    emphasized: bool,
    spans: &[CodeSpan],
    font: f32,
) -> NodeId {
    let c = &theme.colors;
    let mut row_parts = Vec::new();
    let accent_bar = div()
        .w(2.0)
        .h((font * 1.38).ceil())
        .shrink_0()
        .bg(if emphasized {
            c.accent
        } else {
            Rgba::rgba8(0, 0, 0, 0)
        })
        .build(arena);
    row_parts.push(accent_bar);

    if show_gutter {
        let num_raw = text_mono(
            arena,
            format!("{line_no}"),
            if emphasized { c.text } else { c.text_muted },
            theme.type_scale.caption,
        );
        let num = text_no_wrap(arena, num_raw);
        row_parts.push(
            div()
                .row()
                .w(gutter_w)
                .shrink_0()
                .pr(8.0)
                .justify_end()
                .items_center()
                .child(num)
                .build(arena),
        );
        row_parts.push(
            div()
                .w(BORDER_W)
                .h((font * 1.38).ceil())
                .shrink_0()
                .bg(s.border.with_alpha(0.6))
                .build(arena),
        );
    }

    let tokens = render_code_line_nodes(arena, theme, spans, font, None, 0.0);
    row_parts.push(
        div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .pl(10.0)
            .pr(theme.space.md)
            .items_center()
            .clip()
            .accessible(code_line_accessible(spans))
            .children(tokens)
            .build(arena),
    );

    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .py(1.5)
        .children(row_parts);
    if emphasized {
        row = row.bg(c.accent.with_alpha(0.10));
    }
    row.build(arena)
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
            .highlighted_lines([2])
            .on_copy(Action::from_id(9))
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[id].children.len(), 3);
    }
}
