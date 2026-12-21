//! Header tab bar, diagnostic banner, and IDE status bar builders for [`super::CodeEditor`].

use eayui_core::Action;
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono, text_no_wrap,
};

use super::code_editor::{CodeDiagnostic, CodeEditorTab, ResolvedCodeEditorStyle};
use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

pub(super) struct HeaderSpec<'a> {
    pub tabs: &'a [CodeEditorTab<'a>],
    pub active_tab: usize,
    pub filename: Option<&'a str>,
    pub active_lang: Option<&'a str>,
    pub modified: bool,
    pub line_numbers: bool,
    pub copied: bool,
    pub on_toggle_lines: Option<ActionId>,
    pub on_reset: Option<ActionId>,
    pub on_copy: Option<ActionId>,
}

pub(super) fn build_editor_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeEditorStyle,
    h: &HeaderSpec<'_>,
) -> NodeId {
    let c = &theme.colors;
    let left = if !h.tabs.is_empty() {
        let tab_nodes: Vec<NodeId> = h
            .tabs
            .iter()
            .enumerate()
            .map(|(i, tab)| {
                let is_act = i == h.active_tab;
                let tab_ic = Icon::new(IconKind::File)
                    .size(11.5)
                    .color(if is_act { c.accent } else { c.text_muted })
                    .build(arena, theme);
                let tab_raw = text_mono(
                    arena,
                    tab.label.as_ref(),
                    if is_act { c.text } else { c.text_muted },
                    theme.type_scale.caption,
                );
                let mut kids = vec![tab_ic, text_no_wrap(arena, tab_raw)];
                if tab.modified {
                    kids.push(
                        div()
                            .w(6.0)
                            .h(6.0)
                            .shrink_0()
                            .rounded(theme.radius.full)
                            .bg(c.warning)
                            .build(arena),
                    );
                }
                let top_bar = div()
                    .w_full()
                    .h(2.0)
                    .bg(if is_act {
                        c.accent
                    } else {
                        Rgba::rgba8(0, 0, 0, 0)
                    })
                    .build(arena);
                let content = div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .children(kids)
                    .build(arena);
                div()
                    .col()
                    .shrink_0()
                    .bg(if is_act { s.bg } else { s.chrome_bg })
                    .hover_bg(if is_act { s.bg } else { c.hover })
                    .on_click(Action::from_id(tab.on_select))
                    .accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Tab,
                            tab.label.as_ref(),
                        )
                        .selected(is_act),
                    )
                    .children([top_bar, content])
                    .build(arena)
            })
            .collect();
        div()
            .row()
            .wrap()
            .items_center()
            .children(tab_nodes)
            .build(arena)
    } else {
        let file_ic = Icon::new(IconKind::File)
            .size(12.0)
            .color(c.accent)
            .build(arena, theme);
        let file_raw = text_mono(
            arena,
            h.filename.unwrap_or("untitled.rs"),
            c.text,
            theme.type_scale.caption,
        );
        let mut kids = vec![file_ic, text_no_wrap(arena, file_raw)];
        if h.modified {
            kids.push(
                div()
                    .w(6.0)
                    .h(6.0)
                    .shrink_0()
                    .rounded(theme.radius.full)
                    .bg(c.warning)
                    .build(arena),
            );
        }
        if let Some(lang) = h.active_lang {
            kids.push(
                Badge::new(lang)
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
            );
        }
        div()
            .row()
            .items_center()
            .gap(7.0)
            .px(12.0)
            .py(7.0)
            .children(kids)
            .build(arena)
    };

    let mut tools = Vec::new();
    if let Some(act) = h.on_toggle_lines {
        tools.push(toolbar_chip(
            arena,
            theme,
            s,
            None,
            if h.line_numbers { "# On" } else { "# Off" },
            h.line_numbers,
            act,
        ));
    }
    if let Some(act) = h.on_reset {
        tools.push(toolbar_chip(arena, theme, s, None, "Reset", false, act));
    }
    if let Some(act) = h.on_copy {
        tools.push(toolbar_chip(
            arena,
            theme,
            s,
            Some(if h.copied {
                IconKind::Check
            } else {
                IconKind::Copy
            }),
            if h.copied { "Copied" } else { "Copy" },
            h.copied,
            act,
        ));
    }

    let right = div()
        .row()
        .items_center()
        .gap(5.0)
        .px(10.0)
        .py(4.0)
        .children(tools)
        .build(arena);

    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .bg(s.chrome_bg)
        .children([left, right])
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_editor_status_bar(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeEditorStyle,
    read_only: bool,
    focused: bool,
    diagnostics: &[CodeDiagnostic<'_>],
    lang: Option<&str>,
    ln: usize,
    col: usize,
    total_lines: usize,
) -> NodeId {
    let c = &theme.colors;
    let (mode_lbl, mode_tone) = if read_only {
        ("READ ONLY", BadgeTone::Neutral)
    } else if focused {
        ("INSERT", BadgeTone::Accent)
    } else {
        ("CLICK TO EDIT", BadgeTone::Neutral)
    };

    let errs = diagnostics.iter().filter(|d| d.is_error).count();
    let warns = diagnostics.len().saturating_sub(errs);
    let diag_col = if errs > 0 {
        c.danger
    } else if warns > 0 {
        c.warning
    } else {
        c.text_muted
    };
    let diag_lbl = if errs == 0 && warns == 0 {
        "0 issues".to_string()
    } else {
        format!("{errs} err · {warns} warn")
    };

    let mode_badge = Badge::new(mode_lbl).tone(mode_tone).build(arena, theme);
    let diag_raw = text_mono(arena, diag_lbl, diag_col, 10.5);
    let diag_node = text_no_wrap(arena, diag_raw);
    let left = div()
        .row()
        .wrap()
        .items_center()
        .gap(8.0)
        .children([mode_badge, diag_node])
        .build(arena);

    let pos_raw = text_mono(arena, format!("Ln {ln}, Col {col}"), c.text_secondary, 10.5);
    let pos_node = text_no_wrap(arena, pos_raw);
    let sp_raw = text_mono(arena, "Spaces: 4", c.text_muted, 10.5);
    let sp_node = text_no_wrap(arena, sp_raw);
    let lang_raw = text_mono(arena, pretty_lang(lang), c.text_secondary, 10.5);
    let lang_node = text_no_wrap(arena, lang_raw);
    let cnt_raw = text_mono(arena, format!("{total_lines} ln"), c.text_muted, 10.5);
    let cnt_node = text_no_wrap(arena, cnt_raw);
    let right = div()
        .row()
        .wrap()
        .items_center()
        .gap(10.0)
        .children([pos_node, sp_node, lang_node, cnt_node])
        .build(arena);

    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(10.0)
        .py(5.0)
        .bg(s.chrome_bg)
        .children([left, right])
        .build(arena)
}

pub(super) fn build_diag_strip(
    arena: &mut UiArena,
    theme: &EayTheme,
    diag: &CodeDiagnostic<'_>,
) -> NodeId {
    let c = &theme.colors;
    let tone = if diag.is_error {
        BadgeTone::Danger
    } else {
        BadgeTone::Warning
    };
    let tint = if diag.is_error { c.danger } else { c.warning };
    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(10.0)
        .py(5.0)
        .bg(tint.with_alpha(0.08))
        .children([
            Badge::new(if diag.is_error { "Error" } else { "Warn" })
                .tone(tone)
                .build(arena, theme),
            text_mono(arena, format!("Ln {}", diag.line), tint, 11.0),
            text_mono(arena, diag.message.as_ref(), c.text, 11.0),
        ])
        .build(arena)
}

fn toolbar_chip(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedCodeEditorStyle,
    icon: Option<IconKind>,
    label: &str,
    active: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let fg = if active { c.success } else { c.text_secondary };
    let mut kids = Vec::new();
    if let Some(ic) = icon {
        kids.push(Icon::new(ic).size(11.5).color(fg).build(arena, theme));
    }
    let lbl_raw = text_medium(arena, label, fg, 11.0);
    kids.push(text_no_wrap(arena, lbl_raw));
    div()
        .row()
        .items_center()
        .shrink_0()
        .gap(4.0)
        .px(7.0)
        .py(3.0)
        .bg(s.bg)
        .hover_bg(c.hover)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.sm)
        .on_click(Action::from_id(action))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Button,
            label,
        ))
        .children(kids)
        .build(arena)
}

fn pretty_lang(lang: Option<&str>) -> &'static str {
    match lang.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("rs" | "rust") => "Rust",
        Some("wgsl") => "WGSL",
        Some("ts" | "tsx" | "typescript") => "TypeScript",
        Some("js" | "jsx" | "javascript") => "JavaScript",
        Some("toml") => "TOML",
        Some("json") => "JSON",
        Some("sh" | "bash" | "zsh") => "Shell",
        Some("md" | "markdown") => "Markdown",
        _ => "Plain Text",
    }
}
