//! Makes the code of a block run outside this site: the frame of the docs page goes, names from
//! several files share one, and a small app that shows the block follows.

use super::{INDEX, Item, references, resolve};
use crate::blocks::catalog::BLOCKS;
use std::collections::HashMap;

/// Calls that draw the docs page around a block, and the argument that is the block's own.
const FRAME: [(&str, usize); 3] = [
    (".block_card(", 4),
    (".block_frame(", 5),
    (".block_preview_width(", 2),
];

/// `text` of block `index` without what only the docs page needs.
pub(super) fn without_page(text: &str, index: usize) -> String {
    let entry = BLOCKS.iter().find(|b| b.index == index);
    let name = entry.map_or("", |b| b.short_name);
    let mut text = text
        .replace("entry.short_name", &format!("{name:?}"))
        .replace("    let entry = super::find_entry(index);\n", "");
    for (call, keep) in FRAME {
        while let Some(at) = text.find(call) {
            let from = text[..at]
                .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
                .map_or(0, |i| i + 1);
            let open = at + call.len();
            let Some((args, len)) = arguments(&text[open..]) else {
                break;
            };
            let own = args.get(keep).copied().unwrap_or_default().to_string();
            text.replace_range(from..open + len, &own);
        }
    }
    text
}

/// The arguments at the start of `text`, up to the bracket that closes them, and their length
/// with that bracket.
fn arguments(text: &str) -> Option<(Vec<&str>, usize)> {
    let (mut depth, mut from, mut args) = (0, 0, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' if depth == 0 => {
                args.push(text[from..i].trim());
                return Some((args, i + 1));
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                args.push(text[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    None
}

/// Puts the items `at` of several files into one: paths to them become plain names, and of two
/// with the same name the later one gets that of its file in front.
pub(super) fn flatten(found: &mut [(usize, String)]) {
    let ix = &*INDEX;
    let mut names: HashMap<usize, String> = HashMap::new();
    let mut taken: HashMap<&str, usize> = HashMap::new();
    for (at, _) in found.iter() {
        let item = &ix.items[*at];
        if item.method || item.kind == "impl" {
            continue;
        }
        let first = *taken.entry(item.name).or_insert(*at);
        let name = if first == *at {
            item.name.to_string()
        } else {
            of_file(item)
        };
        names.insert(*at, name);
    }
    for (at, text) in found {
        let start = text.as_ptr() as usize;
        let mut edits = Vec::new();
        for (module, name, method) in references(text) {
            let new = (!method)
                .then(|| resolve(*at, module, name, false))
                .flatten();
            if let Some(new) = new.and_then(|i| names.get(&i)) {
                let from = module.unwrap_or(name).as_ptr() as usize - start;
                edits.push((from..name.as_ptr() as usize - start + name.len(), new));
            }
        }
        let mut out = text.clone();
        for (range, new) in edits.into_iter().rev() {
            out.replace_range(range, new);
        }
        *text = private(&out);
    }
}

/// A name for `item` that says which file it is from, in the case of its kind.
fn of_file(item: &Item) -> String {
    let module = &INDEX.paths[item.file];
    let module = module.rsplit("::").next().unwrap_or(module);
    let name = item.name;
    if name.starts_with(|c: char| c.is_lowercase()) {
        format!("{module}_{name}")
    } else if name.contains(|c: char| c.is_lowercase()) {
        let words = module.split('_').map(|w| w[..1].to_uppercase() + &w[1..]);
        words.collect::<String>() + name
    } else {
        format!("{}_{name}", module.to_uppercase())
    }
}

/// `text` without `pub(…)` and without imports from this site.
fn private(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let first = line.trim_start();
        if first.starts_with("use crate::") || first.starts_with("use super::") {
            continue;
        }
        let Some((before, rest)) = line.split_once("pub(") else {
            out.push_str(line);
            continue;
        };
        out.push_str(before);
        out.push_str(rest.split_once(") ").map_or(rest, |(_, r)| r));
    }
    out
}

/// Whether `code` still needs state or messages of this site.
pub(super) fn needs_site(code: &str) -> bool {
    ["crate::", "super::", ".blocks.", ".preview."]
        .iter()
        .any(|s| code.contains(s))
}

/// An app that shows block `index`, drawn by `root` with the declaration `text`.
pub(super) fn app(root: &Item, text: &str, index: usize) -> String {
    let name = root.name;
    let from = text.find(&format!("fn {name}")).unwrap_or(0);
    let open = from + text[from..].find('(').map_or(0, |i| i + 1);
    let (params, len) = arguments(&text[open..]).unwrap_or_default();
    let args: Vec<String> = params
        .iter()
        .filter(|p| !p.is_empty() && **p != "&self")
        .map(|p| match p.split(':').next().unwrap_or(p) {
            "app" => "self".into(),
            "index" => index.to_string(),
            "cx" => format!("&Cx {{ t, i: {index}, w }}"),
            "order" | "stagger_order" => "0".into(),
            "arena" => "arena".into(),
            _ => "w".into(),
        })
        .collect();
    let this = if root.method { "self." } else { "" };
    let some = text[open + len..].trim_start().starts_with("-> Option");
    let some = if some { ".expect(\"this block\")" } else { "" };
    let call = format!("{this}{name}({}){some}", args.join(", "));
    format!(
        r#"// ── The app around it ──

struct BlockApp {{
    theme: EayTheme,
}}

impl EayApp for BlockApp {{
    type Msg = ();

    fn theme(&self) -> &EayTheme {{
        &self.theme
    }}

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {{
        let w = (arena.viewport_width - 48.0).min(1100.0);
        let block = {call};
        let block = div().w(w).child(block).build(arena);
        let page = div().col().w_full().items_center().p(24.0).child(block);
        let page = page.build(arena);
        div()
            .col()
            .w_full()
            .h_full()
            .bg(t.colors.canvas)
            .scroll_y(1)
            .child(page)
            .build(arena)
    }}
}}

fn main() -> eayui_core::Result<()> {{
    run_app(BlockApp {{
        theme: EayTheme::dark(),
    }})
}}
"#
    )
}
