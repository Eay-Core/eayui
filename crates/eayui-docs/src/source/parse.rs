//! Cuts rustfmt-formatted files into items. Formatting makes this simple: an item starts at
//! the left edge and ends at the next line that closes it there.

/// One top-level item, or one method of `impl DocsApp`.
#[derive(Debug, Clone)]
pub(super) struct Item {
    /// Index into the list of files.
    pub(super) file: usize,
    pub(super) name: &'static str,
    /// The keyword that declares it: `fn`, `const`, `struct`…
    pub(super) kind: &'static str,
    /// Whether it is a method of `impl DocsApp`.
    pub(super) method: bool,
    pub(super) text: &'static str,
}

/// The items of `src` in order. `use` lines come back as items of kind `use`.
pub(super) fn items(file: usize, src: &'static str) -> Vec<Item> {
    let mut out = Vec::new();
    for text in chunks(src, 0) {
        let head = head(text);
        if head.starts_with("impl DocsApp") || head.starts_with("impl crate::DocsApp") {
            let body = &text[text.find('{').map_or(0, |i| i + 2)..];
            for text in chunks(body, 4) {
                push(&mut out, file, true, text);
            }
        } else {
            push(&mut out, file, false, text);
        }
    }
    out
}

fn push(out: &mut Vec<Item>, file: usize, method: bool, text: &'static str) {
    if text.contains("#[cfg(test)]") {
        return;
    }
    let mut words = head(text)
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '!'))
        .filter(|w| !w.is_empty());
    const KINDS: [&str; 9] = [
        "fn",
        "struct",
        "enum",
        "type",
        "static",
        "macro_rules!",
        "use",
        "impl",
        "trait",
    ];
    while let Some(word) = words.next() {
        let (kind, name) = if word == "const" {
            match words.next() {
                Some("fn") => ("fn", words.next()),
                name => ("const", name),
            }
        } else if KINDS.contains(&word) {
            (word, words.next())
        } else {
            continue;
        };
        // `impl Trait for Type` belongs to the type.
        let name = match (kind, head(text).split(" for ").nth(1)) {
            ("impl", Some(of)) => of.split([' ', '<', '{']).next(),
            _ => name,
        };
        let name = name.unwrap_or_default();
        out.push(Item {
            file,
            name,
            kind,
            method,
            text,
        });
        return;
    }
}

/// The line that declares an item, below its comments and attributes.
pub(super) fn head(text: &str) -> &str {
    text.lines()
        .map(str::trim_start)
        .find(|l| !(l.is_empty() || l.starts_with("//") || l.starts_with('#')))
        .unwrap_or_default()
}

/// Pieces of `src` that start at column `indent`, each with its comments and attributes.
fn chunks(src: &'static str, indent: usize) -> Vec<&'static str> {
    let mut out = Vec::new();
    let (mut start, mut open, mut at) = (None, false, 0);
    // Whether the item has a bracket that is still to be closed at the edge.
    let mut nested = false;
    for (line, quoted, unfinished) in lines(src) {
        let end = at + line.len();
        let body = line.trim_end();
        let margin = body.len() - body.trim_start().len();
        let edge = !quoted && margin == indent && !body.is_empty();
        let first = body.trim_start();
        if edge && !open && !first.starts_with("//!") {
            if start.is_none() {
                start = Some(at);
            }
            open = !(first.starts_with("//") || first.starts_with("#["));
            nested = false;
        }
        let closes = first.ends_with([';', '}']) || first.ends_with("};") || first.ends_with(");");
        let whole = open
            && if edge {
                closes && !unfinished
            } else {
                !nested && !unfinished && body.ends_with(';')
            };
        nested |= !quoted && !unfinished && first.ends_with(['{', '(', '[']);
        if whole && let Some(from) = start.take() {
            out.push(&src[from..end]);
            open = false;
        }
        at = end;
    }
    out
}

/// `text` with every `match {on} {{ … }}` replaced by the arm `hit` picks, or by its `_` arm.
/// `hit` gets one alternative of a pattern at a time.
pub(super) fn pick_arms(text: &str, on: &str, hit: &dyn Fn(&str) -> bool) -> String {
    let mut text = text.to_string();
    let open = format!("match {on} {{");
    let mut from = 0;
    while let Some(at) = text[from..].find(&open).map(|i| i + from) {
        let line = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let pad = text[line..].len() - text[line..].trim_start().len();
        let close = format!("{}}}", " ".repeat(pad));
        let body_at = at + open.len();
        let mut end = body_at;
        for (line, quoted, _) in lines(&text[body_at..]) {
            if !quoted && line.starts_with(&close) {
                break;
            }
            end += line.len();
        }
        let Some(mut arm) = arm(&text[body_at..end], pad + 4, hit) else {
            from = body_at;
            continue;
        };
        let end = (end + close.len()).min(text.len());
        // In a list, a `match` needs no comma before the next item, but a widget does.
        let next = text[end..].trim_start().chars().next();
        if !arm.ends_with('}') && next.is_some_and(|c| !")]},;.?".contains(c)) {
            arm.push(',');
        }
        text.replace_range(at..end, &arm);
        from = at;
    }
    text
}

/// `text` without the one-line `let`s that nothing reads any more: other arms used them.
pub(super) fn drop_unused(mut text: String) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    while let Some(line) = text.lines().find_map(|line| {
        let name = line.strip_prefix("    let ")?.split_once(" = ")?.0;
        let plain = line.ends_with(';') && name.chars().all(word);
        (plain && text.split(|c| !word(c)).filter(|w| *w == name).count() == 1)
            .then(|| format!("{line}\n"))
    }) {
        text = text.replacen(&line, "", 1);
    }
    text
}

/// The expression of the arm that `hit` picks, moved left by one step.
fn arm(body: &str, indent: usize, hit: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut arms: Vec<Vec<&str>> = Vec::new();
    for (line, quoted, _) in lines(body) {
        let line = line.trim_end_matches('\n');
        let first = line.trim_start();
        let edge = !quoted && !first.is_empty() && line.len() - first.len() == indent;
        let starts = edge && !first.starts_with([')', '}', ']', '|']) && !first.starts_with("//");
        match arms.last_mut() {
            Some(arm) if !starts => arm.push(line),
            _ if starts => arms.push(vec![line]),
            _ => {}
        }
    }
    // A comment at the end is about the next arm.
    for arm in &mut arms {
        while arm.last().is_some_and(|l| l.trim_start().starts_with("//")) {
            arm.pop();
        }
    }
    let of = |arm: &[&str]| {
        let whole = arm.join("\n");
        let (pattern, value) = whole.split_once(" => ")?;
        Some((pattern.trim().to_string(), value.to_string()))
    };
    let arms: Vec<_> = arms.iter().filter_map(|a| of(a)).collect();
    let value = arms
        .iter()
        .find(|(p, _)| p.split('|').any(|p| hit(p.trim())))
        .or_else(|| arms.iter().find(|(p, _)| p == "_"))
        .map(|(_, v)| v)?;
    let value = value.trim_end().trim_end_matches(',');
    Some(value.replace("\n    ", "\n"))
}

/// The lines of `src`, each with whether it starts and whether it ends inside a string.
fn lines(src: &str) -> impl Iterator<Item = (&str, bool, bool)> {
    // `Some(n)`: in a string that a quote and `n` hashes close.
    let mut open: Option<usize> = None;
    src.split_inclusive('\n').map(move |line| {
        let started = open.is_some();
        let mut at = 0;
        while let Some(c) = line[at..].chars().next() {
            let rest = &line[at..];
            let hashes = |s: &str| s.len() - s.trim_start_matches('#').len();
            match (open, c) {
                (Some(0), '\\') => at += 1,
                (Some(n), '"') if hashes(&rest[1..]) >= n => {
                    open = None;
                    at += n;
                }
                (None, '"') => open = Some(0),
                (None, 'r') if rest[1..].trim_start_matches('#').starts_with('"') => {
                    let n = hashes(&rest[1..]);
                    let word = line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    if n > 0 || !word {
                        open = Some(n);
                        at += n + 1;
                    }
                }
                (None, '\'') if rest.starts_with("'\"'") || rest.starts_with("'\\\"'") => at += 2,
                (None, '/') if rest.starts_with("//") => break,
                _ => {}
            }
            at += line[at..].chars().next().map_or(1, char::len_utf8);
        }
        (line, started, open.is_some())
    })
}

/// Whether a number pattern (`7`, `3..=9`) covers `index`.
pub(super) fn covers(pattern: &str, index: usize) -> bool {
    match pattern.split_once("..=") {
        Some((a, b)) => match (a.parse::<usize>(), b.parse::<usize>()) {
            (Ok(a), Ok(b)) => (a..=b).contains(&index),
            _ => false,
        },
        None => pattern.parse() == Ok(index),
    }
}
