//! Lightweight language-aware syntax spans for [`super::CodeBlock`].

/// Semantic role of one highlighted span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeTokenKind {
    /// Language keyword (`fn`, `let`, `export`, …).
    Keyword,
    /// Type / path-looking identifier (`NodeId`, `EayTheme`).
    Type,
    /// String or char literal.
    String,
    /// Line or block comment.
    Comment,
    /// Numeric literal.
    Number,
    /// Punctuation and operators.
    Punct,
    /// Plain identifier / fallback text.
    Plain,
}

/// One coloured span inside a source line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSpan {
    /// Visible text (may be a single space for empty lines).
    pub text: String,
    /// Token kind driving the colour.
    pub kind: CodeTokenKind,
}

/// Highlights `code` into per-line spans for `language` (`"rust"`, `"bash"`, …).
#[must_use]
pub fn highlight_code(code: &str, language: Option<&str>) -> Vec<Vec<CodeSpan>> {
    let lang = language.map(normalize_lang);
    code.lines()
        .map(|line| {
            if line.is_empty() {
                vec![CodeSpan {
                    text: " ".into(),
                    kind: CodeTokenKind::Plain,
                }]
            } else {
                highlight_line(line, lang)
            }
        })
        .collect()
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
    let trimmed = line.trim_start();
    let hash_comment =
        trimmed.starts_with('#') && matches!(lang, Some("bash" | "toml" | "plain" | "md") | None);
    if trimmed.starts_with("//") || hash_comment || trimmed.starts_with("<!--") {
        return vec![CodeSpan {
            text: line.into(),
            kind: CodeTokenKind::Comment,
        }];
    }

    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i] as char;

        if ch == '"' || (ch == '\'' && !matches!(lang, Some("rust" | "wgsl"))) {
            let quote = ch;
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] as char == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(CodeSpan {
                text: line[start..i].to_string(),
                kind: CodeTokenKind::String,
            });
            continue;
        }

        if ch == '/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            out.push(CodeSpan {
                text: line[i..].to_string(),
                kind: CodeTokenKind::Comment,
            });
            break;
        }

        if ch.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            out.push(CodeSpan {
                text: line[start..i].to_string(),
                kind: CodeTokenKind::Number,
            });
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let bang = i < bytes.len() && bytes[i] == b'!';
            let kind = if is_keyword(word, lang) {
                CodeTokenKind::Keyword
            } else if bang || word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                CodeTokenKind::Type
            } else {
                CodeTokenKind::Plain
            };
            if bang {
                i += 1;
            }
            out.push(CodeSpan {
                text: line[start..i].to_string(),
                kind,
            });
            continue;
        }

        if ch.is_ascii_whitespace() {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
                i += 1;
            }
            out.push(CodeSpan {
                text: line[start..i].to_string(),
                kind: CodeTokenKind::Plain,
            });
            continue;
        }

        let start = i;
        i += 1;
        while i < bytes.len() {
            let n = bytes[i] as char;
            if n.is_ascii_alphanumeric()
                || n == '_'
                || n == '"'
                || n == '\''
                || n == '/'
                || n.is_ascii_whitespace()
            {
                break;
            }
            i += 1;
        }
        out.push(CodeSpan {
            text: line[start..i].to_string(),
            kind: CodeTokenKind::Punct,
        });
    }
    out
}

fn is_keyword(word: &str, lang: Option<&str>) -> bool {
    match lang {
        Some("rust") | Some("wgsl") => RUST_KW.contains(&word),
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
    "unsafe", "use", "where", "while",
];

const JS_KW: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "null",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
    "of",
    "type",
    "interface",
    "enum",
];

const BASH_KW: &[&str] = &[
    "if",
    "then",
    "else",
    "elif",
    "fi",
    "for",
    "while",
    "do",
    "done",
    "case",
    "esac",
    "function",
    "return",
    "export",
    "local",
    "readonly",
    "cargo",
    "npm",
    "npx",
    "cd",
    "ls",
    "echo",
    "wasm-bindgen",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_line_should_colour_keywords_and_strings() {
        let spans = highlight_line(r#"    let name = "eayui";"#, Some("rust"));
        assert!(
            spans
                .iter()
                .any(|s| s.kind == CodeTokenKind::Keyword && s.text == "let")
        );
        assert!(spans.iter().any(|s| s.kind == CodeTokenKind::String));
    }

    #[test]
    fn comment_line_should_be_a_single_comment_span() {
        let spans = highlight_line("// ship it", Some("rust"));
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].kind, CodeTokenKind::Comment);
    }
}
