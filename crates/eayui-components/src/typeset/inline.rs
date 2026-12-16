//! Inline Markdown span parser & GPU renderer for [`super::Typeset`].

use eayui_core::{
    EayTheme, FontFamily, FontWeight, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap,
    text_with_family,
};

use super::ResolvedTypesetStyle;

/// Parsed inline Markdown segment inside a paragraph, list item, blockquote, or table cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum InlineSpan {
    /// Plain prose text.
    Text(String),
    /// Emphasized bold span (`**...**` or `__...__`).
    Bold(String),
    /// Italicized span (`*...*` or `_..._`).
    Italic(String),
    /// Inline monospace code span (`` `...` ``).
    Code(String),
    /// Strikethrough span (`~~...~~`).
    Strike(String),
    /// Hyperlink label (`[label](url)`).
    Link(String),
}

/// Returns `true` when `input` contains inline Markdown formatting delimiters.
pub(super) fn has_inline_syntax(input: &str) -> bool {
    input.contains("**")
        || input.contains("__")
        || input.contains('`')
        || input.contains("~~")
        || input.contains("* ")
        || input.contains('*')
        || (input.contains('[') && input.contains("]("))
}

/// Parses inline Markdown (`**bold**`, `*italic*`, `` `code` ``, `~~strike~~`, `[label](url)`).
pub(super) fn parse_inline_spans(input: &str) -> Vec<InlineSpan> {
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut i = 0;

    let flush = |buf: &mut String, out: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            out.push(InlineSpan::Text(std::mem::take(buf)));
        }
    };

    while i < n {
        // Inline code: `...`
        if chars[i] == '`'
            && let Some(rel) = chars[i + 1..].iter().position(|&c| c == '`')
            && rel > 0
        {
            flush(&mut buf, &mut out);
            let s: String = chars[i + 1..i + 1 + rel].iter().collect();
            out.push(InlineSpan::Code(s));
            i += rel + 2;
            continue;
        }
        // Link: [label](url)
        if chars[i] == '['
            && let Some(cb) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let b_idx = i + 1 + cb;
            if b_idx + 1 < n
                && chars[b_idx + 1] == '('
                && let Some(cp) = chars[b_idx + 2..].iter().position(|&c| c == ')')
            {
                flush(&mut buf, &mut out);
                let label: String = chars[i + 1..b_idx].iter().collect();
                out.push(InlineSpan::Link(label));
                i = b_idx + 2 + cp + 1;
                continue;
            }
        }
        // Bold: **...** or __...__
        if i + 1 < n
            && ((chars[i] == '*' && chars[i + 1] == '*')
                || (chars[i] == '_' && chars[i + 1] == '_'))
        {
            let delim = chars[i];
            if let Some(end) = find_double_delim(&chars, i + 2, delim)
                && end > i + 2
            {
                flush(&mut buf, &mut out);
                let s: String = chars[i + 2..end].iter().collect();
                out.push(InlineSpan::Bold(s));
                i = end + 2;
                continue;
            }
        }
        // Strikethrough: ~~...~~
        if i + 1 < n
            && chars[i] == '~'
            && chars[i + 1] == '~'
            && let Some(end) = find_double_delim(&chars, i + 2, '~')
            && end > i + 2
        {
            flush(&mut buf, &mut out);
            let s: String = chars[i + 2..end].iter().collect();
            out.push(InlineSpan::Strike(s));
            i = end + 2;
            continue;
        }
        // Italic: *...*
        if chars[i] == '*'
            && i + 1 < n
            && chars[i + 1] != ' '
            && chars[i + 1] != '*'
            && let Some(rel) = chars[i + 1..].iter().position(|&c| c == '*')
            && rel > 0
            && chars[i + rel] != ' '
        {
            flush(&mut buf, &mut out);
            let s: String = chars[i + 1..i + 1 + rel].iter().collect();
            out.push(InlineSpan::Italic(s));
            i += rel + 2;
            continue;
        }

        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut out);
    out
}

fn find_double_delim(chars: &[char], start: usize, delim: char) -> Option<usize> {
    let mut j = start;
    while j + 1 < chars.len() {
        if chars[j] == delim && chars[j + 1] == delim {
            return Some(j);
        }
        j += 1;
    }
    None
}

/// Renders prose `content` with rich inline Markdown spans (`**bold**`, `*italic*`, `` `code` ``,
/// `~~strike~~`, and `[link](url)`) using wrappable GPU nodes.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_inline_prose(
    arena: &mut UiArena,
    theme: &EayTheme,
    style: ResolvedTypesetStyle,
    content: &str,
    base_fg: Rgba,
    base_size: f32,
    family: FontFamily,
    muted_strike: bool,
) -> NodeId {
    if !muted_strike && !has_inline_syntax(content) {
        return text_with_family(
            arena,
            content,
            base_fg,
            base_size,
            FontWeight::Regular,
            family,
        );
    }

    let spans = parse_inline_spans(content);
    let space_w = (base_size * 0.27).clamp(3.0, 7.0);
    let line_h = (base_size * 1.45).round();
    let code_size = (base_size * 0.86).clamp(10.5, 20.0);
    let mut nodes = Vec::with_capacity(spans.len() * 3);

    let emit_words = |arena: &mut UiArena,
                      s: &str,
                      fg: Rgba,
                      weight: FontWeight,
                      underline: bool,
                      strike: bool,
                      nodes: &mut Vec<NodeId>| {
        let mut word = String::new();
        let push_word = |arena: &mut UiArena, w: &mut String, nodes: &mut Vec<NodeId>| {
            if w.is_empty() {
                return;
            }
            let raw = text_with_family(arena, std::mem::take(w), fg, base_size, weight, family);
            let lbl = text_no_wrap(arena, raw);
            let node = if underline {
                let bar = div().w_full().h(1.0).bg(fg.with_alpha(0.65)).build(arena);
                div().col().children([lbl, bar]).build(arena)
            } else if strike {
                let bar = div()
                    .absolute()
                    .inset(Some((base_size * 0.56).round()), Some(0.0), None, Some(0.0))
                    .h(1.0)
                    .bg(fg.with_alpha(0.85))
                    .build(arena);
                div().row().items_center().children([lbl, bar]).build(arena)
            } else {
                lbl
            };
            nodes.push(node);
        };

        for ch in s.chars() {
            if ch.is_whitespace() {
                push_word(arena, &mut word, nodes);
                nodes.push(div().w(space_w).h(line_h).shrink_0().build(arena));
            } else {
                word.push(ch);
            }
        }
        push_word(arena, &mut word, nodes);
    };

    for span in spans {
        match span {
            InlineSpan::Text(s) => emit_words(
                arena,
                &s,
                base_fg,
                FontWeight::Regular,
                false,
                muted_strike,
                &mut nodes,
            ),
            InlineSpan::Bold(s) => emit_words(
                arena,
                &s,
                style.heading_fg,
                FontWeight::SemiBold,
                false,
                muted_strike,
                &mut nodes,
            ),
            InlineSpan::Italic(s) => emit_words(
                arena,
                &s,
                theme.colors.accent.with_alpha(0.92),
                FontWeight::Medium,
                false,
                muted_strike,
                &mut nodes,
            ),
            InlineSpan::Strike(s) => emit_words(
                arena,
                &s,
                style.muted_fg,
                FontWeight::Regular,
                false,
                true,
                &mut nodes,
            ),
            InlineSpan::Link(s) => emit_words(
                arena,
                &s,
                theme.colors.accent,
                FontWeight::Medium,
                true,
                muted_strike,
                &mut nodes,
            ),
            InlineSpan::Code(code) => {
                let raw = text_mono(arena, code, theme.colors.accent, code_size);
                let lbl = text_no_wrap(arena, raw);
                let pill = div()
                    .row()
                    .items_center()
                    .px(5.0)
                    .py(1.0)
                    .rounded(4.0)
                    .bg(theme.colors.elevated)
                    .border(1.0, style.border)
                    .child(lbl)
                    .build(arena);
                nodes.push(pill);
            }
        }
    }

    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .children(nodes)
        .build(arena)
}
