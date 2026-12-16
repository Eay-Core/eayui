//! Language-aware syntax tokenizer and GPU span renderer for [`super::CodeBlock`]
//! and [`super::CodeEditor`].

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap};

/// Semantic role of one highlighted source token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeTokenKind {
    /// Language keyword (`fn`, `let`, `export`, `return`, …).
    Keyword,
    /// Type or PascalCase identifier (`NodeId`, `EayTheme`, `Vec`).
    Type,
    /// Function/method call (`build`, `map`) or Rust macro (`ui!`, `vec!`).
    Function,
    /// Attribute, decorator, or WGSL annotation (`#[derive]`, `@fragment`, `[section]`).
    Attribute,
    /// String, template, or char literal.
    String,
    /// Line, doc, or block comment.
    Comment,
    /// Numeric literal (`42`, `0xFF`, `3.14`, `16.0`).
    Number,
    /// Punctuation and operators.
    Punct,
    /// Contiguous spaces/tabs rendered as exact monospace width spacers.
    Whitespace,
    /// Plain identifier / fallback text.
    Plain,
}

/// One coloured span inside a source line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSpan {
    /// Visible slice of the source line.
    pub text: String,
    /// Token kind driving colour and layout treatment.
    pub kind: CodeTokenKind,
}

/// Highlights `code` into per-line spans for `language` (`"rust"`, `"ts"`, `"wgsl"`, …).
#[must_use]
pub fn highlight_code(code: &str, language: Option<&str>) -> Vec<Vec<CodeSpan>> {
    let lang = language.map(normalize_lang);
    let trimmed = code.strip_suffix('\n').unwrap_or(code);
    trimmed
        .split('\n')
        .map(|line| highlight_line(line.strip_suffix('\r').unwrap_or(line), lang))
        .collect()
}

/// Highlights a single source line into token spans (preserving empty lines cleanly).
#[must_use]
pub fn highlight_single_line(line: &str, language: Option<&str>) -> Vec<CodeSpan> {
    highlight_line(line, language.map(normalize_lang))
}

/// Maps a [`CodeTokenKind`] to an IDE-grade high-contrast colour adapted for dark or light themes.
#[must_use]
pub fn syntax_token_color(theme: &EayTheme, kind: CodeTokenKind) -> Rgba {
    let c = &theme.colors;
    let luma = 0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b;
    let dark = luma < 0.5;
    match kind {
        CodeTokenKind::Keyword => {
            if dark {
                Rgba::hex(0xC084FC)
            } else {
                Rgba::hex(0x7C3AED)
            }
        }
        CodeTokenKind::Type => {
            if dark {
                Rgba::hex(0xFBBF24)
            } else {
                Rgba::hex(0xB45309)
            }
        }
        CodeTokenKind::Function => {
            if dark {
                Rgba::hex(0x60A5FA)
            } else {
                Rgba::hex(0x2563EB)
            }
        }
        CodeTokenKind::Attribute => {
            if dark {
                Rgba::hex(0x2DD4BF)
            } else {
                Rgba::hex(0x0F766E)
            }
        }
        CodeTokenKind::String => {
            if dark {
                Rgba::hex(0x4ADE80)
            } else {
                Rgba::hex(0x15803D)
            }
        }
        CodeTokenKind::Number => {
            if dark {
                Rgba::hex(0xFB923C)
            } else {
                Rgba::hex(0xC2410C)
            }
        }
        CodeTokenKind::Comment => c.text_muted,
        CodeTokenKind::Punct => c.text_secondary,
        CodeTokenKind::Whitespace | CodeTokenKind::Plain => c.text,
    }
}

/// Renders one line's [`CodeSpan`]s into non-wrapping GPU nodes with exact monospace indentation
/// and an optional inline cursor caret at character column `caret_col`.
#[must_use]
pub fn render_code_line_nodes(
    arena: &mut UiArena,
    theme: &EayTheme,
    spans: &[CodeSpan],
    font: f32,
    caret_col: Option<usize>,
    caret_alpha: f32,
) -> Vec<NodeId> {
    let char_w = (font * 0.60).max(5.0);
    let line_h = (font * 1.38).ceil();
    let caret_color = theme.colors.accent.with_alpha(caret_alpha.clamp(0.0, 1.0));
    let make_caret = |arena: &mut UiArena| {
        div()
            .w(2.0)
            .h(line_h)
            .shrink_0()
            .rounded(1.0)
            .bg(caret_color)
            .build(arena)
    };
    let emit_piece = |arena: &mut UiArena, s: &str, kind: CodeTokenKind, out: &mut Vec<NodeId>| {
        if s.is_empty() {
            return;
        }
        if kind == CodeTokenKind::Whitespace {
            let cols: usize = s.chars().map(|ch| if ch == '\t' { 4 } else { 1 }).sum();
            out.push(
                div()
                    .w((cols as f32) * char_w)
                    .h(line_h)
                    .shrink_0()
                    .build(arena),
            );
        } else {
            let color = syntax_token_color(theme, kind);
            let n = text_mono(arena, s, color, font);
            out.push(text_no_wrap(arena, n));
        }
    };

    let mut out = Vec::with_capacity(spans.len() + 2);
    let mut col = 0usize;
    let mut placed_caret = false;

    for span in spans {
        let len = span.text.chars().count();
        if let Some(target) = caret_col
            && !placed_caret
            && target >= col
            && target <= col + len
        {
            let rel = target - col;
            let byte_idx = byte_offset_for_char(&span.text, rel);
            emit_piece(arena, &span.text[..byte_idx], span.kind, &mut out);
            out.push(make_caret(arena));
            emit_piece(arena, &span.text[byte_idx..], span.kind, &mut out);
            placed_caret = true;
        } else {
            emit_piece(arena, &span.text, span.kind, &mut out);
        }
        col += len;
    }

    if caret_col.is_some() && !placed_caret {
        out.push(make_caret(arena));
    }
    if out.is_empty() {
        out.push(div().w(char_w).h(line_h).shrink_0().build(arena));
    }
    out
}

fn byte_offset_for_char(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

fn normalize_lang(lang: &str) -> &'static str {
    let lower = lang.trim().to_ascii_lowercase();
    match lower.as_str() {
        "rs" | "rust" => "rust",
        "js" | "jsx" | "ts" | "tsx" | "javascript" | "typescript" => "js",
        "sh" | "bash" | "zsh" | "shell" => "bash",
        "toml" => "toml",
        "wgsl" => "wgsl",
        "json" => "json",
        "md" | "markdown" => "md",
        _ => "plain",
    }
}

fn highlight_line(line: &str, lang: Option<&str>) -> Vec<CodeSpan> {
    if line.is_empty() {
        return Vec::new();
    }
    if lang == Some("md") {
        return highlight_markdown_line(line);
    }

    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();
    let hash_comment =
        trimmed.starts_with('#') && matches!(lang, Some("bash" | "toml" | "plain") | None);
    if trimmed.starts_with("//") || hash_comment || trimmed.starts_with("<!--") {
        let mut out = Vec::new();
        if indent_len > 0 {
            out.push(span(&line[..indent_len], CodeTokenKind::Whitespace));
        }
        out.push(span(trimmed, CodeTokenKind::Comment));
        return out;
    }
    if (lang == Some("rust") && (trimmed.starts_with("#[") || trimmed.starts_with("#![")))
        || (lang == Some("toml") && trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        let mut out = Vec::new();
        if indent_len > 0 {
            out.push(span(&line[..indent_len], CodeTokenKind::Whitespace));
        }
        out.push(span(trimmed, CodeTokenKind::Attribute));
        return out;
    }

    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut i = 0;

    while i < chars.len() {
        let (start_b, ch) = chars[i];

        if ch == ' ' || ch == '\t' {
            i += 1;
            while i < chars.len() && (chars[i].1 == ' ' || chars[i].1 == '\t') {
                i += 1;
            }
            out.push(span(
                slice_to(line, &chars, start_b, i),
                CodeTokenKind::Whitespace,
            ));
            continue;
        }

        if ch == '"' || ch == '`' || (ch == '\'' && !matches!(lang, Some("rust" | "wgsl"))) {
            let quote = ch;
            i += 1;
            while i < chars.len() {
                if chars[i].1 == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i].1 == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(span(
                slice_to(line, &chars, start_b, i),
                CodeTokenKind::String,
            ));
            continue;
        }

        if ch == '/' && i + 1 < chars.len() && chars[i + 1].1 == '/' {
            out.push(span(&line[start_b..], CodeTokenKind::Comment));
            break;
        }

        if ch == '@' && i + 1 < chars.len() && chars[i + 1].1.is_ascii_alphabetic() {
            i += 1;
            while i < chars.len() && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            out.push(span(
                slice_to(line, &chars, start_b, i),
                CodeTokenKind::Attribute,
            ));
            continue;
        }

        if ch.is_ascii_digit() {
            i += 1;
            while i < chars.len()
                && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_' || chars[i].1 == '.')
            {
                i += 1;
            }
            out.push(span(
                slice_to(line, &chars, start_b, i),
                CodeTokenKind::Number,
            ));
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            i += 1;
            while i < chars.len() && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            let word = slice_to(line, &chars, start_b, i);
            let is_macro = i < chars.len() && chars[i].1 == '!';
            let is_call = i < chars.len() && chars[i].1 == '(';
            let kind = if is_keyword(word, lang) {
                CodeTokenKind::Keyword
            } else if is_macro {
                i += 1;
                CodeTokenKind::Function
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                || is_primitive_type(word, lang)
            {
                CodeTokenKind::Type
            } else if is_call {
                CodeTokenKind::Function
            } else {
                CodeTokenKind::Plain
            };
            out.push(span(slice_to(line, &chars, start_b, i), kind));
            continue;
        }

        i += 1;
        while i < chars.len() {
            let n = chars[i].1;
            if n.is_ascii_alphanumeric()
                || matches!(n, '_' | '"' | '\'' | '`' | '/' | '@' | ' ' | '\t')
            {
                break;
            }
            i += 1;
        }
        out.push(span(
            slice_to(line, &chars, start_b, i),
            CodeTokenKind::Punct,
        ));
    }
    out
}

fn push_split_words(text: &str, kind: CodeTokenKind, out: &mut Vec<CodeSpan>) {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let sb = chars[i].0;
        if chars[i].1 == ' ' || chars[i].1 == '\t' {
            i += 1;
            while i < chars.len() && (chars[i].1 == ' ' || chars[i].1 == '\t') {
                i += 1;
            }
            out.push(span(slice_to(text, &chars, sb, i), CodeTokenKind::Whitespace));
        } else {
            i += 1;
            while i < chars.len() && chars[i].1 != ' ' && chars[i].1 != '\t' {
                i += 1;
            }
            out.push(span(slice_to(text, &chars, sb, i), kind));
        }
    }
}

fn highlight_markdown_line(line: &str) -> Vec<CodeSpan> {
    let trimmed = line.trim_start();
    let indent_len = line.len() - trimmed.len();
    let mut out = Vec::new();
    if indent_len > 0 {
        out.push(span(&line[..indent_len], CodeTokenKind::Whitespace));
    }
    if trimmed.starts_with('#') {
        push_split_words(trimmed, CodeTokenKind::Keyword, &mut out);
        return out;
    }
    if trimmed.starts_with("```") {
        push_split_words(trimmed, CodeTokenKind::Attribute, &mut out);
        return out;
    }
    let rest = if let Some(after) = trimmed.strip_prefix("> ") {
        out.push(span(">", CodeTokenKind::Punct));
        out.push(span(" ", CodeTokenKind::Whitespace));
        after
    } else if let Some(after) = trimmed.strip_prefix('>') {
        out.push(span(">", CodeTokenKind::Punct));
        after
    } else if let Some(after) = trimmed
        .strip_prefix("- [x] ")
        .or_else(|| trimmed.strip_prefix("- [X] "))
    {
        out.push(span("-", CodeTokenKind::Punct));
        out.push(span(" ", CodeTokenKind::Whitespace));
        out.push(span("[x]", CodeTokenKind::Attribute));
        out.push(span(" ", CodeTokenKind::Whitespace));
        after
    } else if let Some(after) = trimmed.strip_prefix("- [ ] ") {
        out.push(span("-", CodeTokenKind::Punct));
        out.push(span(" ", CodeTokenKind::Whitespace));
        out.push(span("[ ]", CodeTokenKind::Punct));
        out.push(span(" ", CodeTokenKind::Whitespace));
        after
    } else if let Some(after) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
    {
        out.push(span(&trimmed[..1], CodeTokenKind::Punct));
        out.push(span(" ", CodeTokenKind::Whitespace));
        after
    } else {
        trimmed
    };

    let chars: Vec<(usize, char)> = rest.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (sb, ch) = chars[i];
        if ch == ' ' || ch == '\t' {
            i += 1;
            while i < chars.len() && (chars[i].1 == ' ' || chars[i].1 == '\t') {
                i += 1;
            }
            out.push(span(
                slice_to(rest, &chars, sb, i),
                CodeTokenKind::Whitespace,
            ));
        } else if ch == '`' {
            i += 1;
            while i < chars.len() && chars[i].1 != '`' {
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            push_split_words(slice_to(rest, &chars, sb, i), CodeTokenKind::String, &mut out);
        } else if ch == '*' && i + 1 < chars.len() && chars[i + 1].1 == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i].1 == '*' && chars[i + 1].1 == '*') {
                i += 1;
            }
            if i + 1 < chars.len() {
                i += 2;
            } else {
                i = chars.len();
            }
            push_split_words(slice_to(rest, &chars, sb, i), CodeTokenKind::Type, &mut out);
        } else {
            i += 1;
            while i < chars.len() && !matches!(chars[i].1, ' ' | '\t' | '`' | '*') {
                i += 1;
            }
            out.push(span(slice_to(rest, &chars, sb, i), CodeTokenKind::Plain));
        }
    }
    out
}

fn slice_to<'a>(s: &'a str, chars: &[(usize, char)], start_b: usize, next_idx: usize) -> &'a str {
    let end_b = chars.get(next_idx).map_or(s.len(), |(b, _)| *b);
    &s[start_b..end_b]
}

fn span(text: &str, kind: CodeTokenKind) -> CodeSpan {
    CodeSpan {
        text: text.to_string(),
        kind,
    }
}

fn is_primitive_type(word: &str, lang: Option<&str>) -> bool {
    matches!(lang, Some("rust" | "wgsl") | None)
        && matches!(
            word,
            "bool"
                | "char"
                | "str"
                | "usize"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "f32"
                | "f64"
                | "vec2"
                | "vec3"
                | "vec4"
        )
}

fn is_keyword(word: &str, lang: Option<&str>) -> bool {
    match lang {
        Some("rust" | "wgsl") => RUST_KW.contains(&word),
        Some("js") => JS_KW.contains(&word),
        Some("bash") => BASH_KW.contains(&word),
        Some("toml") => matches!(word, "true" | "false"),
        Some("json") => matches!(word, "true" | "false" | "null"),
        _ => RUST_KW.contains(&word) || JS_KW.contains(&word),
    }
}

const RUST_KW: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "var", "where", "while",
];

const JS_KW: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default",
    "delete", "do", "else", "export", "extends", "false", "finally", "for", "from", "function",
    "if", "import", "in", "instanceof", "let", "new", "null", "return", "static", "super",
    "switch", "this", "throw", "true", "try", "typeof", "var", "void", "while", "with", "yield",
    "of", "type", "interface", "enum",
];

const BASH_KW: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "do", "done", "case", "esac", "function",
    "return", "export", "local", "readonly", "cargo", "npm", "npx", "cd", "ls", "echo",
    "wasm-bindgen",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_line_should_colour_keywords_functions_and_whitespace() {
        let spans = highlight_line(r#"    let name = format!("eayui");"#, Some("rust"));
        assert_eq!(spans[0].kind, CodeTokenKind::Whitespace);
        assert_eq!(spans[0].text, "    ");
        assert!(
            spans
                .iter()
                .any(|s| s.kind == CodeTokenKind::Keyword && s.text == "let")
        );
        assert!(
            spans
                .iter()
                .any(|s| s.kind == CodeTokenKind::Function && s.text == "format!")
        );
        assert!(spans.iter().any(|s| s.kind == CodeTokenKind::String));
    }

    #[test]
    fn unicode_in_code_should_never_panic() {
        let spans = highlight_line("let s = \"hello — world · 🚀\"; // café", Some("rust"));
        assert!(spans.iter().any(|s| s.kind == CodeTokenKind::String));
        assert!(spans.iter().any(|s| s.kind == CodeTokenKind::Comment));
    }
}
