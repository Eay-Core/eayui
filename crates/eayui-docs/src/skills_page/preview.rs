//! Live Rendered Markdown & Raw Source file previewer for `/skills`.

use super::SCROLL_SKILLS_PREVIEW;
use super::data::SkillFile;
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, IconKind, Separator,
    Typeset, TypesetConfig,
};
use eayui_core::{
    EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Renders the right-hand live document previewer (`Rendered` vs `Raw`).
pub(super) fn render_file_preview(
    arena: &mut UiArena,
    t: &EayTheme,
    file: &SkillFile,
    raw_mode: bool,
    copied: bool,
) -> NodeId {
    let c = &t.colors;
    let line_count = file.content.lines().count();
    let kb = (file.content.len() as f32 / 1024.0).max(0.1);

    let file_icon = Icon::new(file.icon)
        .size(14.0)
        .color(c.accent)
        .build(arena, t);
    let path_raw = text_mono(arena, file.path, c.text, t.type_scale.small);
    let path_lbl = text_no_wrap(arena, path_raw);
    let meta_badge = Badge::new(format!("{line_count} lines · {kb:.1} KB"))
        .tone(BadgeTone::Neutral)
        .variant(BadgeVariant::Soft)
        .build(arena, t);

    let left = div()
        .row()
        .wrap()
        .items_center()
        .gap(8.0)
        .min_w(0.0)
        .children([file_icon, path_lbl, meta_badge])
        .build(arena);

    let mode_toggle = div()
        .row()
        .items_center()
        .gap(2.0)
        .p(2.0)
        .bg(c.canvas)
        .border(1.0, c.border)
        .rounded(t.radius.md)
        .children([
            Button::new("Rendered")
                .leading_icon(IconKind::Eye)
                .variant(if !raw_mode {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::page_msg::SkillsPageMsg::SkillsViewRendered,
                ))
                .build(arena, t),
            Button::new("Raw")
                .leading_icon(IconKind::Code)
                .variant(if raw_mode {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::page_msg::SkillsPageMsg::SkillsViewRaw,
                ))
                .build(arena, t),
        ])
        .build(arena);

    let copy_btn = Button::new(if copied { "Copied!" } else { "Copy File" })
        .leading_icon(if copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(if copied {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::from(
            crate::page_msg::SkillsPageMsg::SkillsCopyFile,
        ))
        .build(arena, t);

    let right = div()
        .row()
        .wrap()
        .items_center()
        .gap(8.0)
        .children([mode_toggle, copy_btn])
        .build(arena);

    let header = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(14.0)
        .py(10.0)
        .bg(c.elevated)
        .children([left, right])
        .build(arena);

    let summary_bar = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(14.0)
        .py(8.0)
        .bg(c.surface)
        .children([
            Badge::new(file.badge)
                .tone(BadgeTone::Accent)
                .variant(BadgeVariant::Soft)
                .build(arena, t),
            text(arena, file.summary, c.text_muted, t.type_scale.caption),
        ])
        .build(arena);

    let body_content = if raw_mode {
        render_raw_source(arena, t, file.content)
    } else {
        render_markdown_prose(arena, t, file.content)
    };

    let scroll_viewport = div()
        .col()
        .w_full()
        .h(520.0)
        .min_h(320.0)
        .clip()
        .p(16.0)
        .bg(c.canvas)
        .scroll_y(SCROLL_SKILLS_PREVIEW)
        .child(body_content)
        .build(arena);

    div()
        .col()
        .grow(1.0)
        .min_w(0.0)
        .clip()
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .children([
            header,
            Separator::horizontal().build(arena, t),
            summary_bar,
            Separator::horizontal().build(arena, t),
            scroll_viewport,
        ])
        .build(arena)
}

/// Strips optional YAML frontmatter (`--- ... ---`) into a clean metadata header
/// and renders the remaining Markdown body with GPU `Typeset`.
fn render_markdown_prose(arena: &mut UiArena, t: &EayTheme, src: &str) -> NodeId {
    let c = &t.colors;
    let (frontmatter, body) = split_frontmatter(src);
    let mut blocks = Vec::new();

    if let Some(fm) = frontmatter {
        let mut fm_rows = Vec::new();
        for line in fm.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once(':') {
                let k_raw = text_semibold(arena, format!("{}:", k.trim()), c.accent, 11.5);
                let k_node = text_no_wrap(arena, k_raw);
                let v_node = text_mono(arena, v.trim(), c.text_secondary, 11.5);
                fm_rows.push(
                    div()
                        .row()
                        .w_full()
                        .items_start()
                        .gap(8.0)
                        .children([k_node, v_node])
                        .build(arena),
                );
            }
        }
        if !fm_rows.is_empty() {
            let hdr = text_medium(arena, "SKILL FRONTMATTER", c.text_muted, 10.5);
            blocks.push(
                div()
                    .col()
                    .w_full()
                    .gap(4.0)
                    .p(12.0)
                    .mb(12.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children(std::iter::once(hdr).chain(fm_rows))
                    .build(arena),
            );
        }
    }

    let prose = Typeset::markdown(body)
        .config(TypesetConfig::docs())
        .build(arena, t);
    blocks.push(prose);

    div().col().w_full().gap(4.0).children(blocks).build(arena)
}

fn render_raw_source(arena: &mut UiArena, t: &EayTheme, src: &str) -> NodeId {
    let c = &t.colors;
    let mut rows = Vec::new();
    for (idx, line) in src.lines().enumerate() {
        let num_raw = text_mono(arena, format!("{:>4}", idx + 1), c.text_muted, 11.5);
        let num = div()
            .row()
            .w(36.0)
            .shrink_0()
            .justify_end()
            .child(text_no_wrap(arena, num_raw))
            .build(arena);
        let code_color = if line.starts_with('#') {
            c.accent
        } else if line.starts_with("```") || line.trim_start().starts_with("---") {
            c.text_muted
        } else {
            c.text
        };
        let content = if line.is_empty() { " " } else { line };
        let code = text_mono(arena, content, code_color, 11.5);
        rows.push(
            div()
                .row()
                .w_full()
                .items_start()
                .gap(12.0)
                .children([num, code])
                .build(arena),
        );
    }
    div().col().w_full().gap(2.0).children(rows).build(arena)
}

fn split_frontmatter(src: &str) -> (Option<&str>, &str) {
    let rest = match src.strip_prefix("---\n") {
        Some(r) => r,
        None => match src.strip_prefix("---\r\n") {
            Some(r) => r,
            None => return (None, src),
        },
    };
    if let Some(end) = rest.find("\n---") {
        let fm = &rest[..end];
        let after = &rest[end + 4..];
        let body = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix('\n'))
            .unwrap_or(after);
        return (Some(fm), body);
    }
    (None, src)
}
