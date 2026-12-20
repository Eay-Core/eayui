//! Changelog page pieces: copyable command box, summary truncation, live stats strip.

use super::*;

pub(super) fn copy_command_box(
    arena: &mut UiArena,
    t: &EayTheme,
    tag: &str,
    cmd: &str,
    copied: bool,
    action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &t.colors;
    let tag_raw = text_medium(arena, tag, c.text_muted, t.type_scale.caption);
    let tag_lbl = text_no_wrap(arena, tag_raw);
    let cmd_lbl = text_mono(arena, cmd, c.text, t.type_scale.small);
    let copy_btn = Button::new(if copied { "Copied!" } else { "Copy" })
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
        .on_click(action)
        .build(arena, t);
    div()
        .row()
        .grow(1.0)
        .min_w(240.0)
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .bg(c.canvas)
        .border(1.0, c.border)
        .rounded(t.radius.md)
        .children([
            div()
                .row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .gap(8.0)
                .children([tag_lbl, cmd_lbl])
                .build(arena),
            copy_btn,
        ])
        .build(arena)
}

pub(super) fn truncate_summary(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    if let Some(pos) = out.rfind(' ') {
        out.truncate(pos);
    }
    out.push('…');
    out
}

pub(super) fn render_live_stats_strip(
    arena: &mut UiArena,
    t: &EayTheme,
    live: &crate::live_stats::LiveRegistryStats,
) -> NodeId {
    let c = &t.colors;
    let stat_tile = |arena: &mut UiArena, icon: IconKind, label: &str, value: String| -> NodeId {
        let glyph = Icon::new(icon).size(13.0).color(c.accent).build(arena, t);
        let lbl = text(arena, label, c.text_muted, t.type_scale.caption);
        let val = text_semibold(arena, value, c.text, t.type_scale.small);
        div()
            .row()
            .grow(1.0)
            .min_w(150.0)
            .items_center()
            .gap(8.0)
            .px(10.0)
            .py(8.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                glyph,
                div().col().gap(1.0).children([lbl, val]).build(arena),
            ])
            .build(arena)
    };
    let stars_val = match (live.stars, live.forks) {
        (Some(s), Some(f)) => format!(
            "{} stars · {} forks",
            format_compact_count(s),
            format_compact_count(f)
        ),
        (Some(s), None) => format!("{} stars", format_compact_count(s)),
        _ => {
            if live.loading {
                "Syncing…".into()
            } else {
                "Eay-Core/eayui".into()
            }
        }
    };
    let dl_val = match (live.crates_io_downloads, live.crates_io_recent_downloads) {
        (Some(all), Some(rec)) => format!(
            "{} total · {} / 90d",
            format_compact_count(all),
            format_compact_count(rec)
        ),
        (Some(all), None) => format!("{} downloads", format_compact_count(all)),
        _ => {
            if live.loading {
                "Syncing…".into()
            } else {
                "crates.io/crates/eayui".into()
            }
        }
    };
    let gh_tag_val = match (
        live.gh_latest_tag.as_deref(),
        live.gh_published_at.as_deref(),
    ) {
        (Some(tag), Some(date)) => format!("{tag} ({date})"),
        (Some(tag), None) => tag.to_string(),
        _ => format!("v{WORKSPACE_VERSION}"),
    };
    let crate_ver_val = live
        .crates_io_version
        .as_deref()
        .map_or_else(|| format!("v{WORKSPACE_VERSION}"), |v| format!("v{v}"));

    div()
        .row()
        .wrap()
        .w_full()
        .gap(8.0)
        .children([
            stat_tile(arena, IconKind::Star, "GitHub Repo", stars_val),
            stat_tile(arena, IconKind::Download, "crates.io Downloads", dl_val),
            stat_tile(arena, IconKind::GitHub, "GitHub Latest Tag", gh_tag_val),
            stat_tile(arena, IconKind::Package, "crates.io Latest", crate_ver_val),
        ])
        .build(arena)
}
