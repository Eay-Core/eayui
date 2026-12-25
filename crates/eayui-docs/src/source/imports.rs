//! The `use` lines on top of a listing.

use super::INDEX;
use super::parse::head;
use std::collections::{BTreeMap, HashSet};

/// What the app around a block needs.
const APP: [&str; 6] = ["EayApp", "EayTheme", "NodeId", "UiArena", "div", "run_app"];

/// The `use` lines `body` needs out of those of `files`. With `alone` it is a whole program,
/// which has nothing of this site.
pub(super) fn uses(body: &str, files: &HashSet<usize>, alone: bool) -> String {
    // A name in a comment is no use of it.
    let code = body.lines().filter(|l| !l.trim_start().starts_with("//"));
    let words: HashSet<&str> = code
        .flat_map(|l| l.split(|c: char| !(c.is_alphanumeric() || c == '_')))
        .collect();
    let declared: HashSet<&str> = INDEX
        .items
        .iter()
        .filter(|i| i.kind != "impl" && files.contains(&i.file) && body.contains(head(i.text)))
        .map(|i| i.name)
        .collect();
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut taken = HashSet::new();
    let app = APP.map(|name| (name.to_string(), format!("eayui_core::{name}")));
    let app = app.iter().filter(|_| alone);
    for (last, path) in app.chain(files.iter().flat_map(|&f| &INDEX.imports[f])) {
        let top = path.split("::").next().unwrap_or_default();
        let ours = |m: &String| m.rsplit("::").next() == Some(top);
        if alone && (top == "crate" || INDEX.modules.keys().any(ours)) {
            continue;
        }
        let wanted = words.contains(last.as_str()) && !declared.contains(last.as_str());
        if !wanted || path.starts_with("super") || !taken.insert(last.clone()) {
            continue;
        }
        let (module, leaf) = path.rsplit_once("::").unwrap_or(("", path));
        let leaf = if leaf == last {
            leaf.to_string()
        } else {
            format!("{leaf} as {last}")
        };
        groups.entry(module.into()).or_default().push(leaf);
    }
    let mut out = String::new();
    for (module, mut names) in groups {
        names.sort();
        let [only] = &names[..] else {
            let one = format!("use {module}::{{{}}};\n", names.join(", "));
            if one.len() <= 100 {
                out.push_str(&one);
                continue;
            }
            out.push_str(&format!("use {module}::{{\n"));
            let mut line = String::from("   ");
            for name in names {
                if line.len() + name.len() + 2 > 99 {
                    out.push_str(&line);
                    out.push('\n');
                    line = String::from("   ");
                }
                line.push_str(&format!(" {name},"));
            }
            out.push_str(&format!("{line}\n}};\n"));
            continue;
        };
        out.push_str(&format!("use {module}::{only};\n"));
    }
    out
}

/// Every path of a `use` item as `(the name it brings in, whole path)`.
pub(super) fn paths(text: &str) -> Vec<(String, String)> {
    let line = text[text.find("use ").map_or(0, |i| i + 4)..].trim_end();
    let line = line.trim_end_matches(';').replace(" as ", "@");
    let flat: String = line.split_whitespace().collect();
    let mut out = Vec::new();
    expand("", &flat, &mut out);
    out
}

fn expand(prefix: &str, tree: &str, out: &mut Vec<(String, String)>) {
    if let Some((head, rest)) = tree.split_once('{') {
        let inner = rest.strip_suffix('}').unwrap_or(rest);
        let (mut depth, mut from) = (0, 0);
        for (i, c) in inner.char_indices().chain([(inner.len(), ',')]) {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    if i > from {
                        expand(&format!("{prefix}{head}"), &inner[from..i], out);
                    }
                    from = i + 1;
                }
                _ => {}
            }
        }
        return;
    }
    let path = format!("{prefix}{tree}");
    let (path, alias) = path
        .split_once('@')
        .map_or((&*path, None), |(p, a)| (p, Some(a)));
    let path = path.trim_end_matches("::self").to_string();
    let last = alias.unwrap_or_else(|| path.rsplit("::").next().unwrap_or(&path));
    let last = last.to_string();
    out.push((last, path));
}
