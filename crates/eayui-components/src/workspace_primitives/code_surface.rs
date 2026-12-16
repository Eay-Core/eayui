//! Shared editable code surface (used by `MarkdownEditor` and `CodeEditor`): one
//! built-in text field node, syntax coloured through `BoxStyle::text_runs`, over
//! per-line rows that only lay out the line-number gutter and the active-line tint.

use super::code_highlight::{CodeTokenKind, highlight_single_line, syntax_token_color};
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap};
use std::sync::Arc;

/// Syntax colour runs for `text` (see `eayui_core::BoxStyle::text_runs`), one
/// highlighted line at a time. For Markdown (`"md"`), fenced code blocks take the
/// string colour as a whole.
#[must_use]
pub fn syntax_runs(theme: &EayTheme, text: &str, language: Option<&str>) -> Arc<[(u32, Rgba)]> {
    let md = matches!(language, Some("md" | "markdown"));
    let plain = syntax_token_color(theme, CodeTokenKind::Plain);
    let fence_c = syntax_token_color(theme, CodeTokenKind::String);
    let mut runs: Vec<(u32, Rgba)> = Vec::new();
    let (mut at, mut in_fence) = (0usize, false);
    for line in text.split('\n') {
        let fence = md && line.trim_start().starts_with("```");
        if fence || in_fence {
            runs.push(((at + line.len()) as u32, fence_c));
        } else {
            let spans = highlight_single_line(line, language);
            if spans.iter().map(|s| s.text.len()).sum::<usize>() == line.len() {
                let mut end = at;
                for s in &spans {
                    end += s.text.len();
                    runs.push((end as u32, syntax_token_color(theme, s.kind)));
                }
            } else {
                // The highlighter reshaped the text: colour the line plainly.
                runs.push(((at + line.len()) as u32, plain));
            }
        }
        in_fence ^= fence;
        at += line.len() + 1;
        runs.push((at as u32, plain)); // the '\n'
    }
    runs.into()
}

/// Layout of a [`code_surface_body`].
pub(crate) struct CodeSurface<'a> {
    /// Field text (as shown by `txt`).
    pub value: &'a str,
    /// Built-in field key bound to `txt`.
    pub key: u64,
    /// The bound text node (mono, `font` size); gets the syntax runs.
    pub txt: NodeId,
    /// Font size of `txt`.
    pub font: f32,
    /// Highlighter language (`"md"`, `"rust"`, …).
    pub language: Option<&'a str>,
    /// Draws the line-number gutter.
    pub line_numbers: bool,
    /// Vertical padding of the body.
    pub py: f32,
    /// Line markers as `(1-based line, colour)` (e.g. diagnostics): gutter dot + row tint.
    pub markers: &'a [(usize, Rgba)],
}

/// Builds the body: transparent per-line rows (gutter number + active tint, same
/// font and width as `txt`, so each row is as tall as its wrapped line) under `txt`,
/// which stays on top and owns caret, selection and hit testing.
pub(crate) fn code_surface_body(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: CodeSurface<'_>,
) -> NodeId {
    let c = &theme.colors;
    let focused = arena.focused_auto_field() == Some(s.key);
    let caret = arena.auto_field_caret(s.key).unwrap_or(0);
    let active = s.value.chars().take(caret).filter(|&ch| ch == '\n').count();
    let gutter = if s.line_numbers { 33.0 } else { 0.0 };
    let (pl, pr) = (if s.line_numbers { 10.0 } else { 14.0 }, 12.0);
    let clear = c.text.with_alpha(0.0);
    let mut rows = Vec::new();
    for (idx, line) in s.value.split('\n').enumerate() {
        let is_active = focused && idx == active;
        let marker = s.markers.iter().find(|m| m.0 == idx + 1).map(|m| m.1);
        // " " keeps an empty line one line tall, like in the bound node.
        let shadow = text_mono(
            arena,
            if line.is_empty() { " " } else { line },
            clear,
            s.font,
        );
        let st = &mut arena.nodes[shadow].style;
        (st.min_width, st.flex_grow, st.flex_basis) = (Some(0.0), 1.0, Some(0.0));
        let mut kids = Vec::with_capacity(3);
        if s.line_numbers {
            let num_col = if is_active { c.text } else { c.text_muted };
            let num = text_mono(arena, format!("{}", idx + 1), num_col, s.font - 1.0);
            let num = text_no_wrap(arena, num);
            let mut gutter_kids = Vec::with_capacity(2);
            if let Some(m) = marker {
                let dot = div().w(5.0).h(5.0).mt(5.0).shrink_0().rounded(3.0).bg(m);
                gutter_kids.push(dot.build(arena));
            }
            gutter_kids.push(num);
            kids.push(
                div()
                    .row()
                    .w(32.0)
                    .shrink_0()
                    .pr(8.0)
                    .gap(3.0)
                    .justify_end()
                    .children(gutter_kids)
                    .build(arena),
            );
            kids.push(
                div()
                    .w(1.0)
                    .shrink_0()
                    .bg(c.border.with_alpha(0.55))
                    .build(arena),
            );
        }
        kids.push(
            div()
                .row()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .pl(pl)
                .pr(pr)
                .child(shadow)
                .build(arena),
        );
        let mut row = div().row().w_full().shrink_0().children(kids);
        if let Some(m) = marker {
            row = row.bg(m.with_alpha(if is_active { 0.16 } else { 0.09 }));
        } else if is_active {
            row = row.bg(c.accent.with_alpha(0.08));
        }
        rows.push(row.build(arena));
    }
    arena.nodes[s.txt].style.text_runs = Some(syntax_runs(theme, s.value, s.language));
    let overlay = div()
        .absolute()
        .inset(Some(s.py), Some(pr), None, Some(gutter + pl))
        .row()
        .child(s.txt)
        .build(arena);
    rows.push(overlay);
    div()
        .col()
        .w_full()
        .min_w(0.0)
        .shrink_0()
        .py(s.py)
        .children(rows)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_cover_every_byte_in_order() {
        let theme = EayTheme::dark();
        let src = "# Title\n\n```rust\nfn main() {}\n```\nend";
        let runs = syntax_runs(&theme, src, Some("md"));
        assert!(runs.windows(2).all(|w| w[0].0 <= w[1].0), "sorted by end");
        assert!(
            runs.last().unwrap().0 as usize >= src.len(),
            "covers the text"
        );
        // Inside the fence: one string-coloured run for the whole line.
        let fn_at = src.find("fn main").unwrap() as u32;
        let i = runs.partition_point(|&(end, _)| end <= fn_at);
        let string = syntax_token_color(&theme, CodeTokenKind::String);
        assert_eq!(runs[i].1, string);
    }
}
