//! Turns the constructor written in a playground function into code for the reader.

use super::Knob;

const WIDTH: usize = 74;
const INDENT: usize = 4;

/// The source on one line, with the names of settings replaced by their values.
pub(super) fn fill(source: &str, knobs: &[Knob]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        if c == '"' {
            let end = string_end(rest);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
        } else if c.is_alphabetic() || c == '_' {
            let end = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            let (word, after) = rest.split_at(end);
            // `k.toggle("open")` binds the preview to a setting. An app sends its own message.
            if word == "k" && after.starts_with('.') {
                out.push_str(match after[1..].split('(').next() {
                    Some("toggle") => "Msg::Toggle",
                    Some("drag") => "Msg::Drag",
                    Some("choose") => "Msg::Pick",
                    Some("step") if after.contains('-') => "Msg::Previous",
                    Some("step") => "Msg::Next",
                    _ => "Msg::Press",
                });
                rest = after.find(')').map_or("", |i| &after[i + 1..]);
                continue;
            }
            let value = knobs.iter().find(|k| k.name == word);
            match value {
                Some(k)
                    if (!out.ends_with('.') || out.ends_with(".."))
                        && !after.starts_with(['(', ':']) =>
                {
                    out.push_str(&k.code);
                }
                _ => out.push_str(word),
            }
            rest = after;
        } else if c.is_whitespace() {
            if !out.ends_with([' ', '(', '[']) {
                out.push(' ');
            }
            rest = rest.trim_start();
        } else {
            if c == '.' {
                out.truncate(out.trim_end().len());
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    for (from, to) in [
        ("&\"", "\""),
        (", )", ")"),
        (", ]", "]"),
        (" ]", "]"),
        (" )", ")"),
    ] {
        out = out.replace(from, to);
    }
    out
}

/// The length of the string literal `s` starts with.
fn string_end(s: &str) -> usize {
    let mut escaped = false;
    for (i, c) in s.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return i + 1,
            _ => {}
        }
    }
    s.len()
}

/// The places in `s` outside every bracket and string where `at` holds.
fn splits(s: &str, at: impl Fn(&str, usize) -> bool) -> Vec<usize> {
    let (mut found, mut depth, mut i) = (Vec::new(), 0usize, 0);
    // Between the bars of a closure, `|arena, theme|`.
    let mut arguments = false;
    while let Some(c) = s[i..].chars().next() {
        match c {
            '"' => {
                i += string_end(&s[i..]);
                continue;
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '|' => arguments = !arguments,
            _ if depth == 0 && !arguments && at(s, i) => found.push(i),
            _ => {}
        }
        i += c.len_utf8();
    }
    found
}

/// `let name = ..;` for something the constructor uses.
pub(super) fn binding(name: &str, source: &str, knobs: &[Knob]) -> String {
    let source = format!("let {name} = {};", fill(source, knobs));
    let code = source.trim_end_matches(';');
    format!("{};\n", layout(code, 0))
}

/// Breaks code that is too wide: first at method calls, then inside brackets.
pub(super) fn layout(s: &str, indent: usize) -> String {
    let s = s.trim();
    if indent + s.chars().count() <= WIDTH {
        return s.into();
    }
    let calls = splits(s, |s, i| {
        s[i..].starts_with('.') && s[..i].ends_with([')', ']'])
    });
    let deeper = indent + INDENT;
    let pad = " ".repeat(deeper);
    if let Some(&first) = calls.first() {
        let mut out = layout(&s[..first], indent);
        for (n, &from) in calls.iter().enumerate() {
            let to = calls.get(n + 1).copied().unwrap_or(s.len());
            out.push_str(&format!("\n{pad}{}", layout(&s[from..to], deeper)));
        }
        return out;
    }
    let Some(open) = s
        .find(['(', '[', '{', '"'])
        .filter(|_| s.ends_with([')', ']', '}']))
    else {
        return s.into();
    };
    if s[open..].starts_with('"') {
        return s.into();
    }
    let inner = &s[open + 1..s.len() - 1];
    let mut out = s[..=open].to_string();
    let mut from = 0;
    let block = out.ends_with('{');
    let end = if block { ';' } else { ',' };
    let commas = splits(inner, |s, i| s[i..].starts_with(end));
    // `new([..])` keeps its brackets together.
    if commas.is_empty() && inner.starts_with(['[', '&']) {
        return format!("{out}{}{}", layout(inner, indent), &s[s.len() - 1..]);
    }
    for to in commas.into_iter().chain([inner.len()]) {
        let part = inner[from..to].trim();
        if !part.is_empty() {
            out.push_str(&format!("\n{pad}{}", layout(part, deeper)));
            if !block || to < inner.len() {
                out.push(end);
            }
        }
        from = to + 1;
    }
    out.push_str(&format!("\n{}{}", " ".repeat(indent), &s[s.len() - 1..]));
    out
}
