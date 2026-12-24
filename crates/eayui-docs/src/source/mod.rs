//! The code shown on block and component pages: the very functions that draw the preview, with
//! the helpers they call. It is cut out of the sources compiled into this app, so what is shown
//! and what is on screen cannot drift apart.

mod card;
mod imports;
mod parse;
mod standalone;

use crate::catalog::{COMPONENTS, ComponentId};
use imports::{paths, uses};
use parse::{Item, covers, drop_unused, items, pick_arms};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{LazyLock, Mutex};

static FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/sources.rs"));

/// The docs page around a block and its catalogue, not part of it.
const PAGE_ONLY: [&str; 6] = [
    "BlockEntry",
    "ENTRIES",
    "block_card",
    "find_block_by_index",
    "find_entry",
    "render_block_by_index",
];

/// The struct with the state of all component previews.
const DEMO_STATE: &str = "PreviewState";

struct Index {
    items: Vec<Item>,
    by_name: HashMap<&'static str, Vec<usize>>,
    /// Per file, `(last segment, whole path)` of everything it imports.
    imports: Vec<Vec<(String, String)>>,
    /// Module path of every file, and back.
    paths: Vec<String>,
    modules: HashMap<String, usize>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut all = Vec::new();
    let mut imports = Vec::new();
    for (file, (_, src)) in FILES.iter().enumerate() {
        let (uses, rest): (Vec<_>, Vec<_>) =
            items(file, src).into_iter().partition(|i| i.kind == "use");
        imports.push(uses.iter().flat_map(|u| paths(u.text)).collect());
        all.extend(rest);
    }
    let mut by_name: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, item) in all.iter().enumerate() {
        by_name.entry(item.name).or_default().push(i);
    }
    let mut names: Vec<_> = FILES.iter().map(|(p, _)| module_of(p)).collect();
    // `#[path = "hero_media.rs"] mod media;` is a child of the file that says so.
    for (file, (path, src)) in FILES.iter().enumerate() {
        for part in src.split("#[path = \"").skip(1) {
            let mut words = part
                .split(['"', ' ', ';', ']', '\n'])
                .filter(|w| !w.is_empty());
            let (Some(at), Some(name)) = (words.next(), words.nth(1)) else {
                continue;
            };
            let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            let child = format!("{dir}/{at}");
            if let Some(i) = FILES.iter().position(|(p, _)| *p == child) {
                names[i] = format!("{}::{name}", names[file]);
            }
        }
    }
    Index {
        items: all,
        by_name,
        imports,
        modules: names.iter().cloned().zip(0..).collect(),
        paths: names,
    }
});

/// What a page shows, which decides the arm taken in a `match` over all of them.
#[derive(Debug, Clone, Copy)]
enum Subject {
    Block(usize),
    Component(ComponentId),
}

impl Subject {
    /// `text` with only the arms that run for this subject.
    fn narrow(self, text: &str) -> String {
        match self {
            Self::Block(index) => pick_arms(text, "index", &|p| covers(p, index)),
            Self::Component(id) => {
                let name = format!("ComponentId::{id:?}");
                drop_unused(pick_arms(text, "id", &|p| p == name))
            }
        }
    }

    /// Whether an arm of `text` names this subject.
    fn named_in(self, text: &str) -> bool {
        text.lines()
            .filter_map(|l| l.split_once(" => "))
            .any(|(pattern, _)| {
                pattern.split('|').any(|p| match self {
                    Self::Block(index) => covers(p.trim(), index),
                    Self::Component(id) => p.trim() == format!("ComponentId::{id:?}"),
                })
            })
    }
}

/// The code of one page.
#[derive(Debug, Default)]
pub(crate) struct Listing {
    /// The function that draws the page, for reading. When it only hands over to another one,
    /// that one follows.
    pub main: String,
    /// The same with every helper and import, for copying.
    pub full: String,
    /// The components it is built with, as places in [`COMPONENTS`].
    pub parts: Vec<usize>,
}

/// The code that draws block `index`.
pub(crate) fn block_code(index: usize) -> &'static Listing {
    cached(index, || {
        let root = block_root(index)?;
        Some(listings(Subject::Block(index), root))
    })
}

/// The code that draws the preview of component `id`.
pub(crate) fn component_code(id: ComponentId) -> &'static Listing {
    cached(1 << 20 | id as usize, || {
        let root = component_root(id)?;
        Some(listings(Subject::Component(id), root))
    })
}

fn cached(key: usize, build: impl FnOnce() -> Option<Listing>) -> &'static Listing {
    static DONE: LazyLock<Mutex<HashMap<usize, &'static Listing>>> = LazyLock::new(Mutex::default);
    let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
    done.entry(key)
        .or_insert_with(|| Box::leak(Box::new(build().unwrap_or_default())))
}

fn block_root(index: usize) -> Option<usize> {
    let subject = Subject::Block(index);
    let ix = &*INDEX;
    // The everyday blocks sit in tables: `(entry((324, …), …), draw)`.
    for (i, item) in ix.items.iter().enumerate() {
        if item.kind == "const"
            && item.name == "FAMILY"
            && let Some(draw) = table_row(item.text, index)
        {
            let (module, name) = match draw.rsplit_once("::") {
                Some((m, n)) => (Some(m), n),
                None => (None, draw),
            };
            return resolve(i, module, name, false);
        }
    }
    let start = ix.items.iter().position(|item| {
        let family =
            item.method && item.name.starts_with("render_") && item.name.ends_with("_block");
        let section = item.name == "render" && FILES[item.file].0.starts_with("blocks/sections/");
        (family || section) && subject.named_in(item.text)
    });
    let Some(start) = start else {
        return ix.by_name.get("render_block_review_01").map(|v| v[0]);
    };
    Some(descend(subject, start))
}

/// The name of the function drawing block `index` in a `FAMILY` table.
fn table_row(table: &str, index: usize) -> Option<&str> {
    let number = index.to_string();
    let row = table.match_indices(&number).find(|(at, _)| {
        table[..*at].trim_end().ends_with('(') && table[at + number.len()..].starts_with(',')
    })?;
    let from = table[..row.0].rfind("entry(")?;
    let mut depth = 0;
    for (i, c) in table[from..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let rest = table[from + i + 1..].trim_start_matches([',', ' ', '\n']);
                    return rest.split([',', ')']).next().map(str::trim);
                }
            }
            _ => {}
        }
    }
    None
}

fn component_root(id: ComponentId) -> Option<usize> {
    let ix = &*INDEX;
    let direct = match id {
        ComponentId::Attachment => Some("build_attachment_preview"),
        ComponentId::DragDrop => Some("board"),
        ComponentId::Image => Some("build_image_preview"),
        ComponentId::Canvas => Some("build_canvas_preview"),
        ComponentId::BoxDecoration => Some("build_decoration_preview"),
        _ => None,
    };
    if let Some(name) = direct {
        return ix.by_name.get(name).map(|v| v[0]);
    }
    let subject = Subject::Component(id);
    let start = ix.items.iter().position(|item| {
        FILES[item.file].0.starts_with("previews/")
            && item.kind == "fn"
            && item.name.ends_with("_preview")
            && subject.named_in(item.text)
    })?;
    Some(descend(subject, start))
}

/// Follows functions that only hand over to another one.
fn descend(subject: Subject, mut at: usize) -> usize {
    let ix = &*INDEX;
    loop {
        let text = subject.narrow(ix.items[at].text);
        let Some(open) = text.find(" {\n") else {
            return at;
        };
        let body = text[open + 2..].trim().trim_end_matches('}').trim();
        let body = body
            .strip_prefix("let node = ")
            .and_then(|b| b.strip_suffix("Some(node)"))
            .map_or(body, |b| b.trim().trim_end_matches(';'));
        let body = body.trim_start_matches(['{', ' ', '\n']);
        let body = body.strip_prefix("Some(").unwrap_or(body);
        let page = body.contains("block_card(") && body.contains("find(");
        let call = if page {
            body.split("let body = ").nth(1).unwrap_or(body)
        } else if body.contains("let ") || body.contains(";\n") {
            return at;
        } else {
            body
        };
        let call = call.trim_start_matches("Some(");
        let Some((path, _)) = call.split_once('(') else {
            return at;
        };
        if !path
            .chars()
            .all(|c| c.is_alphanumeric() || "_:.".contains(c))
        {
            return at;
        }
        let method = path.starts_with("self.");
        let path = path.trim_start_matches("self.");
        let (module, name) = match path.rsplit_once("::") {
            Some((m, n)) => (Some(m), n),
            None => (None, path),
        };
        match resolve(at, module, name, method) {
            Some(next) if next != at => at = next,
            _ => return at,
        }
    }
}

/// The item that `name` means inside item `from`, when these sources have it.
fn resolve(from: usize, module: Option<&str>, name: &str, method: bool) -> Option<usize> {
    let ix = &*INDEX;
    if method {
        let found = ix.by_name.get(name)?;
        return found.iter().copied().find(|&i| ix.items[i].method);
    }
    let here = ix.paths[ix.items[from].file].clone();
    let at = match module {
        Some(path) => enter(&here, path, 0)?,
        None => here,
    };
    lookup(&at, name, 0)
}

/// Module path of a file: `blocks/navbar/mod.rs` is `blocks::navbar`.
fn module_of(path: &str) -> String {
    let path = path.trim_end_matches(".rs");
    path.trim_end_matches("/mod").replace('/', "::")
}

/// What `name` means in `module`: its own item, an import, or one of a glob import.
fn lookup(module: &str, name: &str, depth: u32) -> Option<usize> {
    let ix = &*INDEX;
    let file = *ix.modules.get(module)?;
    let own = ix.by_name.get(name).into_iter().flatten().copied();
    let own = own.filter(|&i| ix.items[i].file == file);
    let own = own
        .into_iter()
        .find(|&i| ix.items[i].kind != "impl" && !ix.items[i].method);
    if own.is_some() || depth > 6 {
        return own;
    }
    let imports = &ix.imports[file];
    if let Some((_, path)) = imports.iter().find(|(last, _)| last == name) {
        let (prefix, leaf) = path.rsplit_once("::")?;
        return lookup(&enter(module, prefix, depth + 1)?, leaf, depth + 1);
    }
    let globs = imports.iter().filter_map(|(_, p)| p.strip_suffix("::*"));
    globs
        .filter_map(|p| enter(module, p, depth + 1))
        .find_map(|m| lookup(&m, name, depth + 1))
}

/// The module that `path` names inside `module`, if it is one of these.
fn enter(module: &str, path: &str, depth: u32) -> Option<String> {
    let ix = &*INDEX;
    let parent = |m: &str| m.rsplit_once("::").map_or("", |(p, _)| p).to_string();
    let mut at: Option<String> = None;
    for part in path.split("::") {
        at = Some(match (part, at) {
            ("crate", _) => String::new(),
            ("self", _) => module.to_string(),
            ("super", None) => parent(module),
            ("super", Some(m)) => parent(&m),
            (name, None) => {
                let child = format!("{module}::{name}");
                if ix.modules.contains_key(&child) {
                    child
                } else {
                    if depth > 6 {
                        return None;
                    }
                    let imports = &ix.imports[*ix.modules.get(module)?];
                    let import = imports.iter().find(|(l, p)| l == name && p != name);
                    if let Some((_, full)) = import {
                        enter(module, full, depth + 1)?
                    } else {
                        let globs = imports.iter().filter_map(|(_, p)| p.strip_suffix("::*"));
                        globs
                            .filter_map(|p| enter(module, p, depth + 1))
                            .find_map(|m| enter(&m, name, depth + 1))?
                    }
                }
            }
            (name, Some(m)) if m.is_empty() => name.to_string(),
            (name, Some(m)) => format!("{m}::{name}"),
        });
    }
    at
}

fn listings(subject: Subject, root: usize) -> Listing {
    let mut found = gather(subject, root);
    let mut app = None;
    if let Subject::Block(index) = subject {
        let mut own = found.clone();
        standalone::flatten(&mut own);
        if !own.iter().any(|(_, text)| standalone::needs_site(text)) {
            for (_, text) in &mut own {
                *text = text.replace("DocsApp", "BlockApp");
            }
            app = Some(standalone::app(&INDEX.items[root], &own[0].1, index));
            found = own;
        }
    }
    let full = listing(&found, app.as_deref());
    // Only what is imported: a block may have an `Item` of its own.
    let imports = full.split_once("\n\n").map_or("", |(top, _)| top);
    let words: HashSet<&str> = references(imports).into_iter().map(|r| r.1).collect();
    let parts = COMPONENTS.iter().enumerate().filter(|(_, doc)| {
        words.contains(doc.name) && !matches!(subject, Subject::Component(id) if id == doc.id)
    });
    Listing {
        main: main_part(&found),
        parts: parts.map(|(i, _)| i).collect(),
        full,
    }
}

/// The items of these sources that `text` of item `at` uses.
fn needs(at: usize, text: &str) -> impl Iterator<Item = usize> {
    let refs = references(text).into_iter();
    let refs = refs.filter(|(_, name, _)| !PAGE_ONLY.contains(name));
    refs.filter_map(move |(module, name, method)| resolve(at, module, name, method))
}

/// The first item, and while that is too short to say much, the longest function it calls.
fn main_part(found: &[(usize, String)]) -> String {
    const ENOUGH: usize = 20;
    let ix = &*INDEX;
    let mut parts: Vec<String> = Vec::new();
    let mut seen = Vec::new();
    let mut next = found.first();
    while let Some((at, text)) = next {
        seen.push(*at);
        let indent = if ix.items[*at].method { "    " } else { "" };
        let lines = text.trim_end().lines();
        let lines: Vec<&str> = lines.map(|l| l.strip_prefix(indent).unwrap_or(l)).collect();
        parts.push(lines.join("\n"));
        if parts.iter().map(|p| p.lines().count()).sum::<usize>() >= ENOUGH {
            break;
        }
        let used: Vec<usize> = needs(*at, ix.items[*at].text).collect();
        next = found
            .iter()
            .filter(|(i, _)| ix.items[*i].kind == "fn" && used.contains(i) && !seen.contains(i))
            .max_by_key(|(_, text)| text.lines().count());
    }
    parts.join("\n\n")
}

/// `root` first, then everything it needs, each with its text for this subject.
fn gather(subject: Subject, root: usize) -> Vec<(usize, String)> {
    let ix = &*INDEX;
    let mut queue = VecDeque::from([root]);
    let mut seen = HashSet::from([root]);
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut state = None;
    while let Some(at) = queue.pop_front().or_else(|| state.take()) {
        let item = &ix.items[at];
        // The state of every preview at once: it waits, then only the fields used are shown.
        let demo = item.name == DEMO_STATE;
        if demo && !queue.is_empty() {
            state = Some(at);
            continue;
        }
        let text = if demo {
            let code: Vec<&str> = found.iter().map(|(_, t)| &**t).collect();
            used_fields(item.text, &code.join("\n"))
        } else {
            subject.narrow(item.text)
        };
        let text = match subject {
            Subject::Block(index) => standalone::without_page(&text, index),
            Subject::Component(_) => text,
        };
        queue.extend(needs(at, &text).filter(|next| seen.insert(*next)));
        // The methods of a type come with it.
        if !demo && matches!(item.kind, "struct" | "enum") {
            for &i in &ix.by_name[item.name] {
                if ix.items[i].kind == "impl" && ix.items[i].file == item.file && seen.insert(i) {
                    queue.push_back(i);
                }
            }
        }
        found.push((at, text.trim_end().to_string()));
    }
    found
}

/// The items file by file, with the imports on top and `app` below.
fn listing(found: &[(usize, String)], app: Option<&str>) -> String {
    let ix = &*INDEX;
    let mut free: Vec<(usize, Vec<&str>)> = Vec::new();
    let (mut methods, mut files) = (Vec::new(), HashSet::new());
    for (at, text) in found {
        let item = &ix.items[*at];
        files.insert(item.file);
        if item.method {
            methods.push(&**text);
        } else {
            match free.iter_mut().find(|(file, _)| *file == item.file) {
                Some((_, texts)) => texts.push(text),
                None => free.push((item.file, vec![text])),
            }
        }
    }
    let site = if app.is_some() { "BlockApp" } else { "DocsApp" };
    let mut body = String::new();
    if !methods.is_empty() {
        body = format!("impl {site} {{\n{}\n}}\n\n", methods.join("\n\n"));
    }
    let several = free.len() + usize::from(!methods.is_empty()) > 1;
    for (file, texts) in free {
        if several {
            body.push_str(&format!("// ── {} ──\n\n", FILES[file].0));
        }
        body.push_str(&texts.join("\n\n"));
        body.push_str("\n\n");
    }
    let mut note = String::from("// The code that draws this preview, helpers included.\n");
    if let Some(app) = app {
        body.push_str(app);
        note.push_str("// To run it: `cargo add eayui-core eayui-components`, then make this\n");
        note.push_str("// `src/main.rs`.\n");
    } else if !methods.is_empty() {
        note.push_str("// `DocsApp` is this site: put its methods on your own app.\n");
    }
    let uses = uses(&body, &files, app.is_some());
    format!("{note}{uses}\n{}\n", body.trim_end())
}

/// Struct `text` with only the fields that `code` reads from `state`.
fn used_fields(text: &str, code: &str) -> String {
    let mut out = String::new();
    let mut docs = String::new();
    for line in text.lines() {
        let field = line.trim_start().strip_prefix("pub").and_then(|l| {
            let l = l.trim_start_matches("(crate)").trim_start();
            Some(l.split_once(": ")?.0)
        });
        if line.trim_start().starts_with("///") && line.starts_with(' ') {
            docs = format!("{line}\n");
        } else if let Some(name) = field {
            if code.contains(&format!("state.{name}")) {
                out.push_str(&format!("{docs}{line}\n"));
            }
        } else {
            out.push_str(&format!("{line}\n"));
        }
    }
    out
}

/// Names `text` may take from these sources: `(module, name, whether it is a method of self)`.
fn references(text: &str) -> Vec<(Option<&str>, &str, bool)> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut at = 0;
    let mut quoted = false;
    while let Some(c) = text[at..].chars().next() {
        if c == '"' && !text[..at].ends_with(['\\', '\'']) {
            quoted = !quoted;
        }
        if !quoted && text[at..].starts_with("//") {
            at += text[at..].find('\n').unwrap_or(text.len() - at);
            continue;
        }
        if quoted || !word(c) {
            at += c.len_utf8();
            continue;
        }
        let len = text[at..].find(|c| !word(c)).unwrap_or(text.len() - at);
        let (name, before, after) = (&text[at..at + len], &text[..at], &text[at + len..]);
        at += len;
        let upper = name.starts_with(|c: char| c.is_uppercase());
        let called = after.starts_with('(') || after.starts_with("::<") || after.starts_with("!(");
        if before.ends_with("self.") {
            if called {
                out.push((None, name, true));
            }
        } else if let Some(path) = before.strip_suffix("::") {
            let from = path.rfind(|c| !word(c) && c != ':').map_or(0, |i| i + 1);
            let module = &path[from..];
            if module.starts_with(|c: char| c.is_lowercase()) {
                out.push((Some(module), name, false));
            }
        } else if !before.ends_with('.') && (called || upper || passed(before, after)) {
            out.push((None, name, false));
        }
    }
    out
}

/// A function handed over by name: `.map(row)`, `entry(…, draw)`.
fn passed(before: &str, after: &str) -> bool {
    before.trim_end().ends_with(['(', ','])
        && after.trim_start().starts_with([')', ','])
        && !before.trim_end().ends_with("|,")
}

#[cfg(test)]
mod tests;
