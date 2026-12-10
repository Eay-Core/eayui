#[cfg(doc)]
use super::Typeset;
use eayui_core::NodeId;

/// Structured prose block rendered by [`Typeset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypesetBlock {
    /// Section heading (`level` in `1..=4`).
    Heading {
        /// Heading level (`1` = title, `2` = section, `3` = subsection, `4` = minor).
        level: u8,
        /// Plain heading text.
        text: String,
    },
    /// Body paragraph.
    Paragraph(String),
    /// Fenced monospace code block with optional language tag.
    CodeBlock {
        /// Optional language label (e.g. `"rust"`, `"toml"`).
        lang: Option<String>,
        /// Raw source lines.
        code: String,
    },
    /// Bulleted unordered list items.
    UnorderedList(Vec<String>),
    /// Numbered ordered list items.
    OrderedList(Vec<String>),
    /// Styled left-accent blockquote.
    Blockquote(String),
    /// Hairline horizontal divider rule.
    Rule,
    /// Structured Markdown table with headers and body rows.
    Table {
        /// Column header labels.
        headers: Vec<String>,
        /// Row cells aligned to `headers`.
        rows: Vec<Vec<String>>,
    },
    /// Escape hatch (`not-typeset`): embeds an untouched [`NodeId`] subtree with zero prose styling.
    NotTypeset(NodeId),
}

/// Parses Markdown text into a streaming-safe list of [`TypesetBlock`]s in pure Rust.
///
/// Supports `#`–`####` headings, paragraphs, fenced code blocks (including in-progress
/// unclosed fences while streaming), unordered/ordered lists, blockquotes, horizontal rules,
/// and GFM pipe tables.
#[must_use]
pub fn parse_markdown(input: &str) -> Vec<TypesetBlock> {
    let lines: Vec<&str> = input.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block (```lang ... ```)
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang_str = rest.trim();
            let lang = (!lang_str.is_empty()).then(|| lang_str.to_string());
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() {
                if lines[i].trim().starts_with("```") {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            blocks.push(TypesetBlock::CodeBlock {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Horizontal rule (--- or ***)
        if is_horizontal_rule(trimmed) {
            blocks.push(TypesetBlock::Rule);
            i += 1;
            continue;
        }

        // Headings (# .. ####)
        if let Some((level, text)) = parse_heading(trimmed) {
            blocks.push(TypesetBlock::Heading {
                level,
                text: clean_inline_markdown(text),
            });
            i += 1;
            continue;
        }

        // Blockquote (> ...)
        if trimmed.starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix('>') {
                    quote_lines.push(clean_inline_markdown(rest.trim()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::Blockquote(quote_lines.join(" ")));
            continue;
        }

        // Pipe table (| A | B | + | --- | --- |)
        if trimmed.starts_with('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1].trim())
        {
            let headers = split_table_row(trimmed);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() {
                let row_line = lines[i].trim();
                if row_line.starts_with('|') && !row_line.is_empty() {
                    rows.push(split_table_row(row_line));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::Table { headers, rows });
            continue;
        }

        // Unordered list (- item or * item)
        if is_unordered_item(trimmed) {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = strip_unordered_marker(t) {
                    items.push(rest.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::UnorderedList(items));
            continue;
        }

        // Ordered list (1. item)
        if strip_ordered_marker(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = strip_ordered_marker(t) {
                    items.push(rest.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::OrderedList(items));
            continue;
        }

        // Paragraph: collect contiguous non-special lines
        let mut para = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t.starts_with("```")
                || t.starts_with('>')
                || is_horizontal_rule(t)
                || parse_heading(t).is_some()
                || is_unordered_item(t)
                || strip_ordered_marker(t).is_some()
                || (t.starts_with('|')
                    && i + 1 < lines.len()
                    && is_table_separator(lines[i + 1].trim()))
            {
                break;
            }
            para.push(t);
            i += 1;
        }
        if !para.is_empty() {
            blocks.push(TypesetBlock::Paragraph(clean_inline_markdown(
                &para.join(" "),
            )));
        }
    }

    blocks
}

fn is_horizontal_rule(line: &str) -> bool {
    let stripped: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    stripped.len() >= 3
        && (stripped.chars().all(|c| c == '-') || stripped.chars().all(|c| c == '*'))
}

fn parse_heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=4).contains(&hashes) {
        let rest = &line[hashes..];
        if let Some(text) = rest.strip_prefix(' ') {
            return Some((hashes as u8, text.trim()));
        }
    }
    None
}

fn is_unordered_item(line: &str) -> bool {
    strip_unordered_marker(line).is_some()
}

fn strip_unordered_marker(line: &str) -> Option<&str> {
    line.strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .map(str::trim)
}

fn strip_ordered_marker(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(after) = rest.strip_prefix(". ") {
            return Some(after.trim());
        }
    }
    None
}

fn is_table_separator(line: &str) -> bool {
    if !line.starts_with('|') {
        return false;
    }
    let cells = split_table_row(line);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let s = c.trim();
            !s.is_empty() && s.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
        })
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    trimmed
        .split('|')
        .map(|cell| clean_inline_markdown(cell.trim()))
        .collect()
}

/// Strips inline Markdown punctuation (`**bold**`, `` `code` ``, `[label](url)`) into clean prose.
#[must_use]
pub fn clean_inline_markdown(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Markdown link [label](url) -> label
        if chars[i] == '['
            && let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let bracket_idx = i + 1 + close_bracket;
            if bracket_idx + 1 < chars.len()
                && chars[bracket_idx + 1] == '('
                && let Some(close_paren) = chars[bracket_idx + 2..].iter().position(|&c| c == ')')
            {
                for &ch in &chars[i + 1..bracket_idx] {
                    if ch != '`' && ch != '*' {
                        out.push(ch);
                    }
                }
                i = bracket_idx + 2 + close_paren + 1;
                continue;
            }
        }
        // Bold **...**
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            continue;
        }
        // Inline code `...`
        if chars[i] == '`' {
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Splits a list item with a bold lead-in (`**Lead-in.** body`) into `(Some(lead), body)`.
pub(super) fn split_bold_lead(raw: &str) -> (Option<String>, String) {
    if let Some(after_open) = raw.strip_prefix("**")
        && let Some(end_idx) = after_open.find("**")
    {
        let lead = clean_inline_markdown(&after_open[..end_idx]);
        let rest = clean_inline_markdown(after_open[end_idx + 2..].trim_start());
        return (Some(lead), rest);
    }
    (None, clean_inline_markdown(raw))
}
