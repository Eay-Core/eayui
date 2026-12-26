//! Dual-syntax (`ui! Macro` vs `Builder`) code formatter and switcher UI for `eayui-docs`.

use crate::DocsApp;
use crate::catalog::{ComponentId, find_by_id};
use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, Separator};
use eayui_core::{NodeId, UiArena, div, text_medium, text_mono, text_no_wrap};

/// Active Rust syntax style displayed and copied across Components, Playground, and Blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CodeSyntax {
    /// Declarative Flutter/SwiftUI-style `ui!(arena, theme => ...)` macro syntax.
    #[default]
    UiMacro,
    /// Classic chained Rust builder syntax (`Widget::new(...).build(arena, theme)`).
    Builder,
}

impl CodeSyntax {
    /// Short label for badges and copy buttons.
    pub(crate) const fn short_label(self) -> &'static str {
        match self {
            Self::UiMacro => "ui!",
            Self::Builder => "Builder",
        }
    }
}

/// Upgrades an `import_path` line to include `ui` when [`CodeSyntax::UiMacro`] is active.
pub(crate) fn format_import_for_syntax(import_path: &str, syntax: CodeSyntax) -> String {
    if syntax == CodeSyntax::Builder {
        return import_path.to_string();
    }
    if import_path.contains("eayui_components::ui")
        || import_path.contains(", ui}")
        || import_path.contains("{ui,")
        || import_path.contains("{ui}")
    {
        return import_path.to_string();
    }
    if let Some(prefix_pos) = import_path.find("use eayui_components::{")
        && let Some(close_rel) = import_path[prefix_pos..].find("};")
    {
        let insert_at = prefix_pos + close_rel;
        let mut out = String::with_capacity(import_path.len() + 4);
        out.push_str(&import_path[..insert_at]);
        out.push_str(", ui");
        out.push_str(&import_path[insert_at..]);
        return out;
    }
    if let Some(prefix_pos) = import_path.find("use eayui_components::")
        && let Some(semi_rel) = import_path[prefix_pos..].find(';')
    {
        let item_start = prefix_pos + "use eayui_components::".len();
        let item_end = prefix_pos + semi_rel;
        let item = import_path[item_start..item_end].trim();
        let mut out = String::with_capacity(import_path.len() + 8);
        out.push_str(&import_path[..prefix_pos]);
        out.push_str("use eayui_components::{");
        out.push_str(item);
        out.push_str(", ui};");
        out.push_str(&import_path[item_end + 1..]);
        return out;
    }
    format!("use eayui_components::ui;\n{import_path}")
}

/// Returns the component usage snippet formatted in either `ui!` Macro or Builder syntax.
pub(crate) fn format_component_example(
    id: ComponentId,
    builder_code: &str,
    syntax: CodeSyntax,
) -> String {
    if syntax == CodeSyntax::Builder {
        return builder_code.to_string();
    }
    if let Some(curated) = crate::code_syntax_curated::curated_ui_example(id) {
        return curated.to_string();
    }
    convert_builder_to_ui_macro(builder_code)
}

/// Converts standard `Type::new(args...).method(val)...build(arena, theme)` snippets into
/// idiomatic `ui!(arena, theme => Type(args..., method: val))` syntax.
pub(crate) fn convert_builder_to_ui_macro(src: &str) -> String {
    let trimmed = src.trim();
    if trimmed.contains("ui!(") {
        return trimmed.to_string();
    }

    // Separate optional `let ... = ...;` prelude statements from the final expression.
    let (prelude, expr) = split_prelude_and_final_expr(trimmed);
    let Some(ui_body) = try_lower_builder_expr(expr.trim()) else {
        // Fallback for non-`::new` constructors or `.build_animated(...)`: wrap cleanly.
        let stripped = strip_trailing_build(expr.trim());
        let mut out = String::new();
        if !prelude.is_empty() {
            out.push_str(prelude);
            out.push('\n');
        }
        out.push_str("ui!(arena, theme =>\n");
        for line in stripped.lines() {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
        out.push(')');
        return out;
    };

    let mut out = String::new();
    if !prelude.is_empty() {
        out.push_str(prelude);
        out.push('\n');
    }
    out.push_str("ui!(arena, theme =>\n");
    for line in ui_body.lines() {
        out.push_str("    ");
        out.push_str(line);
        out.push('\n');
    }
    out.push(')');
    out
}

fn split_prelude_and_final_expr(src: &str) -> (&str, &str) {
    let mut depth_paren = 0usize;
    let mut depth_brack = 0usize;
    let mut depth_brace = 0usize;
    let mut in_str = false;
    let mut escape = false;
    let mut last_top_semi: Option<usize> = None;

    for (idx, ch) in src.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_brack += 1,
            ']' => depth_brack = depth_brack.saturating_sub(1),
            '{' => depth_brace += 1,
            '}' => depth_brace = depth_brace.saturating_sub(1),
            // Only treat as prelude terminator if something non-whitespace follows.
            ';' if depth_paren == 0
                && depth_brack == 0
                && depth_brace == 0
                && !src[idx + 1..].trim().is_empty() =>
            {
                last_top_semi = Some(idx);
            }
            _ => {}
        }
    }

    if let Some(semi) = last_top_semi {
        (src[..=semi].trim(), src[semi + 1..].trim())
    } else {
        ("", src)
    }
}

fn strip_trailing_build(expr: &str) -> &str {
    let e = expr.trim().trim_end_matches(';').trim();
    for suffix in [
        ".build(arena, theme)",
        ".build(arena, &theme)",
        ".build(arena)",
    ] {
        if let Some(base) = e.strip_suffix(suffix) {
            return base.trim();
        }
    }
    e
}

fn try_lower_builder_expr(expr: &str) -> Option<String> {
    let clean = expr.trim().trim_end_matches(';').trim();
    // Require standard `.build(...)` suffix (skip `.build_animated(...)` so its args aren't lost).
    let without_build = clean
        .strip_suffix(".build(arena, theme)")
        .or_else(|| clean.strip_suffix(".build(arena, &theme)"))
        .or_else(|| clean.strip_suffix(".build(arena)"))?
        .trim();

    let (head, rest) = split_constructor_call(without_build)?;
    let (ty_name, ctor_name) = head.split_once("::")?;
    if ctor_name != "new" || !ty_name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }

    let (ctor_args_raw, chain_raw) = extract_paren_group(rest)?;
    let pos_args = split_top_level_args(ctor_args_raw);
    let methods = parse_method_chain(chain_raw)?;

    // Ensure no zero-arg method calls on non-div types (since `ui!` treats bare flags on div only).
    if methods.iter().any(|(_, args)| args.is_empty()) {
        return None;
    }

    let total_entries = pos_args.len() + methods.len();
    if total_entries == 0 {
        return Some(format!("{ty_name}()"));
    }

    let single_line = total_entries <= 2
        && pos_args.iter().all(|a| !a.contains('\n') && a.len() < 32)
        && methods
            .iter()
            .all(|(k, a)| k.len() < 20 && a.len() == 1 && !a[0].contains('\n') && a[0].len() < 32);

    if single_line {
        let mut parts = Vec::with_capacity(total_entries);
        for a in pos_args {
            parts.push(a);
        }
        for (k, args) in methods {
            parts.push(format_prop_entry(&k, &args));
        }
        return Some(format!("{ty_name}({})", parts.join(", ")));
    }

    let mut out = format!("{ty_name}(\n");
    for a in pos_args {
        push_indented_entry(&mut out, &a);
    }
    for (k, args) in methods {
        let entry = format_prop_entry(&k, &args);
        push_indented_entry(&mut out, &entry);
    }
    out.push(')');
    Some(out)
}

fn format_prop_entry(key: &str, args: &[String]) -> String {
    if args.len() == 1 {
        format!("{key}: {}", args[0])
    } else {
        format!("{key}: ({})", args.join(", "))
    }
}

fn push_indented_entry(out: &mut String, entry: &str) {
    let lines: Vec<&str> = entry.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        out.push_str("    ");
        out.push_str(line);
        if i + 1 == lines.len() {
            out.push(',');
        }
        out.push('\n');
    }
}

fn split_constructor_call(s: &str) -> Option<(&str, &str)> {
    let open = s.find('(')?;
    let head = s[..open].trim();
    if head.contains(char::is_whitespace) || head.contains('.') {
        return None;
    }
    Some((head, &s[open..]))
}

fn extract_paren_group(s: &str) -> Option<(&str, &str)> {
    if !s.starts_with('(') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_str = false;
    let mut escape = false;
    for (idx, ch) in s.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((&s[1..idx], &s[idx + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_method_chain(mut rest: &str) -> Option<Vec<(String, Vec<String>)>> {
    let mut calls = Vec::new();
    loop {
        rest = rest.trim();
        if rest.is_empty() {
            break;
        }
        let after_dot = rest.strip_prefix('.')?;
        let open = after_dot.find('(')?;
        let name = after_dot[..open].trim();
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        let (args_raw, next_rest) = extract_paren_group(&after_dot[open..])?;
        let args = split_top_level_args(args_raw);
        calls.push((name.to_string(), args));
        rest = next_rest;
    }
    Some(calls)
}

fn split_top_level_args(s: &str) -> Vec<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut depth_p = 0usize;
    let mut depth_b = 0usize;
    let mut depth_c = 0usize;
    let mut in_str = false;
    let mut escape = false;

    for (idx, ch) in trimmed.char_indices() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '(' => depth_p += 1,
            ')' => depth_p = depth_p.saturating_sub(1),
            '[' => depth_b += 1,
            ']' => depth_b = depth_b.saturating_sub(1),
            '{' => depth_c += 1,
            '}' => depth_c = depth_c.saturating_sub(1),
            ',' if depth_p == 0 && depth_b == 0 && depth_c == 0 => {
                let part = trimmed[start..idx].trim();
                if !part.is_empty() {
                    out.push(part.to_string());
                }
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = trimmed[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}

impl DocsApp {
    /// Returns the active formatted copyable snippet for component `id` (`import + example`).
    pub(crate) fn component_code_snippet(&self, id: ComponentId) -> String {
        let doc = find_by_id(id);
        let imp = format_import_for_syntax(doc.import_path, self.code_syntax);
        let body = format_component_example(id, doc.code_example, self.code_syntax);
        format!("{imp}\n\n{body}")
    }

    /// Renders the compact `ui! Macro | Builder` segmented syntax toggle.
    pub(crate) fn render_syntax_switcher(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let make_seg = |arena: &mut UiArena, label: &str, active: bool, act: eayui_core::Action| {
            let lbl = text_medium(
                arena,
                label,
                if active { c.text } else { c.text_muted },
                11.0,
            );
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .items_center()
                .shrink_0()
                .px(9.0)
                .py(3.5)
                .rounded(t.radius.sm)
                .bg(if active { c.surface } else { c.elevated })
                .border(
                    if active { 1.0 } else { 0.0 },
                    if active { c.border_strong } else { c.elevated },
                )
                .hover_bg(c.hover)
                .on_click(act)
                .child(lbl)
                .build(arena)
        };

        div()
            .row()
            .items_center()
            .shrink_0()
            .gap(2.0)
            .p(2.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                make_seg(
                    arena,
                    "ui! Macro",
                    self.code_syntax == CodeSyntax::UiMacro,
                    eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Syntax(
                        crate::demo_msg::SyntaxMsg::Ui,
                    ))),
                ),
                make_seg(
                    arena,
                    "Builder",
                    self.code_syntax == CodeSyntax::Builder,
                    eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Syntax(
                        crate::demo_msg::SyntaxMsg::Builder,
                    ))),
                ),
            ])
            .build(arena)
    }

    /// Renders a uniform, line-numbered code card with an inline `ui! Macro | Builder`
    /// syntax switcher and Copy action button.
    pub(crate) fn render_syntax_code_block(
        &self,
        arena: &mut UiArena,
        title: &str,
        code: &str,
        show_line_numbers: bool,
        copy_action: impl Into<eayui_core::Action>,
        is_copied: bool,
    ) -> NodeId {
        let copy_action = copy_action.into();
        let t = &self.theme;
        let c = &t.colors;

        let hdr_title = text_medium(arena, title, c.text_muted, t.type_scale.caption);
        let switcher = self.render_syntax_switcher(arena);
        let copy_lbl = if is_copied {
            "Copied!".to_string()
        } else {
            format!("Copy {}", self.code_syntax.short_label())
        };
        let copy_btn = Button::new(copy_lbl)
            .leading_icon(if is_copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .variant(if is_copied {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(copy_action)
            .build(arena, t);

        let right_controls = div()
            .row()
            .wrap()
            .items_center()
            .gap(8.0)
            .children([switcher, copy_btn])
            .build(arena);

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .px(t.space.md)
            .py(t.space.xs)
            .bg(c.elevated)
            .children([hdr_title, right_controls])
            .build(arena);

        let divider = Separator::horizontal().build(arena, t);

        let lang = if title.ends_with(".toml") {
            Some("toml")
        } else if title.ends_with(".sh") || title.contains("Terminal") {
            Some("bash")
        } else {
            Some("rust")
        };
        let font = t.type_scale.small;
        let line_h = (font * 1.38).ceil();
        let line_nodes: Vec<NodeId> = eayui_components::highlight_code(code, lang)
            .into_iter()
            .enumerate()
            .map(|(idx, spans)| {
                let tokens =
                    eayui_components::render_code_line_nodes(arena, t, &spans, font, None, 0.0);
                let code_row = div()
                    .row()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .pl(if show_line_numbers { 10.0 } else { 0.0 })
                    .items_center()
                    .clip()
                    .accessible(eayui_components::code_line_accessible(&spans))
                    .children(tokens)
                    .build(arena);
                if show_line_numbers {
                    let num_raw = text_mono(
                        arena,
                        format!("{}", idx + 1),
                        c.text_muted,
                        t.type_scale.caption,
                    );
                    let num_lbl = text_no_wrap(arena, num_raw);
                    let num = div()
                        .row()
                        .w(28.0)
                        .shrink_0()
                        .pr(8.0)
                        .justify_end()
                        .items_center()
                        .child(num_lbl)
                        .build(arena);
                    let sep = div()
                        .w(1.0)
                        .h(line_h)
                        .shrink_0()
                        .bg(c.border.with_alpha(0.55))
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .py(1.0)
                        .children([num, sep, code_row])
                        .build(arena)
                } else {
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .py(1.0)
                        .child(code_row)
                        .build(arena)
                }
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .py(t.space.sm)
            .px(t.space.sm)
            .bg(c.canvas)
            .clip()
            .children(line_nodes)
            .build(arena);

        div()
            .col()
            .w_full()
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([header, divider, body])
            .build(arena)
    }
}
