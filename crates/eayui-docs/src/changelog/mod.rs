//! Dedicated `/changelog` release notes, crates.io registry & version history page.

mod crates_grid;
mod history;
pub(crate) mod parser;

use crate::live_stats::{current_live_stats, format_compact_count};
use crate::{
    ACT_COPY_CARGO_ADD, ACT_LIVE_STATS_REFRESH, ACT_NAV_HOME, ACT_OPEN_CRATES_IO, ACT_OPEN_DOCS_RS,
    ACT_OPEN_GITHUB, ANCHOR_CL_LATEST, DocsApp, copy_to_clipboard,
};
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, BorderRadius, BorderSides, BoxDecoration, BoxShadow,
    Breadcrumb, BreadcrumbItem, Button, ButtonSize, ButtonVariant, ControlSize, Gradient, Icon,
    IconKind, Separator, decorate_node,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono,
    text_no_wrap, text_semibold,
};
use parser::{
    GITHUB_RELEASES_URL, PUBLISHED_CRATES, SectionKind, WORKSPACE_VERSION, latest_release, releases,
};

pub(crate) const ACT_CL_FILTER_ALL: ActionId = 18_600;
pub(crate) const ACT_CL_FILTER_ADDED: ActionId = 18_601;
pub(crate) const ACT_CL_FILTER_CHANGED: ActionId = 18_602;
pub(crate) const ACT_CL_FILTER_FIXED: ActionId = 18_603;
pub(crate) const ACT_CL_EXPAND_ALL: ActionId = 18_604;
pub(crate) const ACT_CL_COLLAPSE_OLDER: ActionId = 18_605;
pub(crate) const ACT_CL_COPY_CARGO_TOML: ActionId = 18_606;
pub(crate) const ACT_CL_OPEN_RELEASES: ActionId = 18_607;
pub(crate) const ACT_CL_CRATE_COPY_BASE: ActionId = 18_610;
pub(crate) const ACT_CL_CRATE_CRATES_IO_BASE: ActionId = 18_620;
pub(crate) const ACT_CL_CRATE_DOCS_RS_BASE: ActionId = 18_630;
pub(crate) const ACT_CL_TOGGLE_RELEASE_BASE: ActionId = 18_640;
pub(crate) const ACT_CL_OPEN_TAG_BASE: ActionId = 18_700;
pub(crate) const ACT_CL_OPEN_COMPARE_BASE: ActionId = 18_740;

const DEFAULT_EXPANDED_MASK: u64 = 0b0000_0111; // Top 3 releases expanded by default.

/// Active category filter for the release history timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ChangelogFilter {
    #[default]
    All,
    Added,
    Changed,
    Fixed,
}

impl ChangelogFilter {
    pub(super) fn matches(self, kind: SectionKind) -> bool {
        match self {
            Self::All => true,
            Self::Added => kind == SectionKind::Added,
            Self::Changed => kind == SectionKind::Changed,
            Self::Fixed => kind == SectionKind::Fixed,
        }
    }
}

/// Interactive state for the `/changelog` page.
#[derive(Debug, Clone)]
pub(crate) struct ChangelogState {
    pub(crate) filter: ChangelogFilter,
    pub(crate) expanded_mask: u64,
    /// Tracks which copy action succeeded most recently:
    /// `0` = `cargo add eayui`, `1` = `Cargo.toml` line, `10..15` = per-crate `cargo add`.
    pub(crate) copied_key: Option<u8>,
}

impl Default for ChangelogState {
    fn default() -> Self {
        Self {
            filter: ChangelogFilter::All,
            expanded_mask: DEFAULT_EXPANDED_MASK,
            copied_key: None,
        }
    }
}

impl ChangelogState {
    pub(super) fn is_expanded(&self, idx: usize) -> bool {
        idx < 64 && (self.expanded_mask & (1u64 << idx)) != 0
    }

    fn toggle(&mut self, idx: usize) {
        if idx < 64 {
            self.expanded_mask ^= 1u64 << idx;
        }
    }
}

impl DocsApp {
    /// Handles `/changelog` filter, expand/collapse, copy, and external link actions.
    pub(crate) fn handle_changelog_action(&mut self, action_id: ActionId) -> bool {
        let crate_count = PUBLISHED_CRATES.len() as ActionId;
        let rels = releases();
        let rel_count = rels.len().min(40) as ActionId;
        match action_id {
            ACT_CL_FILTER_ALL => self.changelog.filter = ChangelogFilter::All,
            ACT_CL_FILTER_ADDED => self.changelog.filter = ChangelogFilter::Added,
            ACT_CL_FILTER_CHANGED => self.changelog.filter = ChangelogFilter::Changed,
            ACT_CL_FILTER_FIXED => self.changelog.filter = ChangelogFilter::Fixed,
            ACT_CL_EXPAND_ALL => {
                let n = rels.len().min(63);
                self.changelog.expanded_mask = if n == 0 { 0 } else { (1u64 << n) - 1 };
            }
            ACT_CL_COLLAPSE_OLDER => {
                self.changelog.expanded_mask = DEFAULT_EXPANDED_MASK;
            }
            ACT_CL_COPY_CARGO_TOML => {
                let dep = format!("eayui = \"{WORKSPACE_VERSION}\"");
                copy_to_clipboard(&dep);
                self.changelog.copied_key = Some(1);
            }
            ACT_CL_OPEN_RELEASES => {
                crate::browser_interop::open_external_url(GITHUB_RELEASES_URL);
            }
            id if (ACT_CL_CRATE_COPY_BASE..ACT_CL_CRATE_COPY_BASE + crate_count).contains(&id) => {
                let idx = (id - ACT_CL_CRATE_COPY_BASE) as usize;
                copy_to_clipboard(PUBLISHED_CRATES[idx].cargo_add);
                self.changelog.copied_key = Some(10 + idx as u8);
            }
            id if (ACT_CL_CRATE_CRATES_IO_BASE..ACT_CL_CRATE_CRATES_IO_BASE + crate_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_CL_CRATE_CRATES_IO_BASE) as usize;
                crate::browser_interop::open_external_url(PUBLISHED_CRATES[idx].crates_io_url);
            }
            id if (ACT_CL_CRATE_DOCS_RS_BASE..ACT_CL_CRATE_DOCS_RS_BASE + crate_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_CL_CRATE_DOCS_RS_BASE) as usize;
                crate::browser_interop::open_external_url(PUBLISHED_CRATES[idx].docs_rs_url);
            }
            id if (ACT_CL_TOGGLE_RELEASE_BASE..ACT_CL_TOGGLE_RELEASE_BASE + rel_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_CL_TOGGLE_RELEASE_BASE) as usize;
                self.changelog.toggle(idx);
            }
            id if (ACT_CL_OPEN_TAG_BASE..ACT_CL_OPEN_TAG_BASE + rel_count).contains(&id) => {
                let idx = (id - ACT_CL_OPEN_TAG_BASE) as usize;
                crate::browser_interop::open_external_url(&rels[idx].tag_url);
            }
            id if (ACT_CL_OPEN_COMPARE_BASE..ACT_CL_OPEN_COMPARE_BASE + rel_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_CL_OPEN_COMPARE_BASE) as usize;
                if let Some(url) = rels[idx].compare_url.as_deref() {
                    crate::browser_interop::open_external_url(url);
                }
            }
            _ => return false,
        }
        true
    }

    /// Renders the complete `/changelog` page: Latest Release hero card, Published
    /// Workspace Crates registry grid, and interactive Release History timeline.
    pub(crate) fn render_changelog_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
            BreadcrumbItem::current("Changelog"),
        ])
        .build(arena, t);

        let title_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children([
                text_bold(arena, "Changelog & Releases", c.text, 28.0),
                Badge::new(format!("v{WORKSPACE_VERSION}"))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new("Keep a Changelog · SemVer")
                    .tone(BadgeTone::Neutral)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            ])
            .build(arena);

        let lead = text(
            arena,
            "Release notes, published crates.io packages, and GitHub version history compiled directly from the repository CHANGELOG.md.",
            c.text_muted,
            t.type_scale.body,
        );

        let hero = self.render_latest_release_hero(arena);
        let crates_section = self.render_published_crates_section(arena);
        let history_section = self.render_release_history_section(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([
                crumb,
                title_row,
                lead,
                hero,
                Separator::horizontal().margin(2.0).build(arena, t),
                crates_section,
                Separator::horizontal().margin(2.0).build(arena, t),
                history_section,
            ])
            .build(arena)
    }

    fn render_latest_release_hero(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let is_dark = t.is_dark();
        let latest = latest_release();
        let release_date = latest.map_or("2026-12-16", |r| r.date.as_str());

        let live = current_live_stats();
        let synced_ver = live
            .crates_io_version
            .as_deref()
            .unwrap_or(WORKSPACE_VERSION);
        let in_sync = synced_ver == WORKSPACE_VERSION;
        let sync_badge = if live.loading {
            Badge::new("Syncing GitHub & crates.io…")
                .tone(BadgeTone::Info)
                .variant(BadgeVariant::Soft)
                .build(arena, t)
        } else if live.loaded {
            Badge::new(if in_sync {
                format!("Live Sync · v{synced_ver}")
            } else {
                format!("crates.io v{synced_ver} available")
            })
            .tone(if in_sync {
                BadgeTone::Success
            } else {
                BadgeTone::Warning
            })
            .variant(BadgeVariant::Soft)
            .build(arena, t)
        } else {
            Badge::new("Compile-time Baseline")
                .tone(BadgeTone::Neutral)
                .variant(BadgeVariant::Outline)
                .build(arena, t)
        };

        let meta_badges = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new("Latest Release")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("v{WORKSPACE_VERSION}"))
                    .tone(BadgeTone::Info)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
                Badge::new(release_date)
                    .tone(BadgeTone::Neutral)
                    .variant(BadgeVariant::Outline)
                    .build(arena, t),
                sync_badge,
                Badge::new("MIT")
                    .tone(BadgeTone::Neutral)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
            ])
            .build(arena);

        let headline = text_bold(
            arena,
            format!("eayui v{WORKSPACE_VERSION} is live on crates.io & GitHub"),
            c.text,
            19.0,
        );

        let live_strip = render_live_stats_strip(arena, t, &live);

        let mut highlight_rows = Vec::new();
        if let Some(rel) = latest {
            for item in rel
                .sections
                .iter()
                .flat_map(|s| s.items.iter())
                .filter(|it| it.lead.is_some())
                .take(3)
            {
                let star = Icon::new(IconKind::Sparkles)
                    .size(13.0)
                    .color(c.accent)
                    .build(arena, t);
                let title_txt = item.lead.as_deref().unwrap_or("");
                let short_body = truncate_summary(&item.body, 118);
                let copy = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .children([
                        text_semibold(arena, title_txt, c.text, t.type_scale.small),
                        text(arena, short_body, c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena);
                highlight_rows.push(
                    div()
                        .row()
                        .w_full()
                        .items_start()
                        .gap(8.0)
                        .children([star, copy])
                        .build(arena),
                );
            }
        }
        let highlights = div()
            .col()
            .w_full()
            .gap(8.0)
            .p(12.0)
            .bg(c.canvas.with_alpha(if is_dark { 0.72 } else { 0.85 }))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(highlight_rows)
            .build(arena);

        let add_copied = self.changelog.copied_key == Some(0);
        let toml_copied = self.changelog.copied_key == Some(1);
        let install_row = div()
            .row()
            .wrap()
            .w_full()
            .gap(t.space.sm)
            .children([
                copy_command_box(
                    arena,
                    t,
                    "CLI",
                    "cargo add eayui",
                    add_copied,
                    ACT_COPY_CARGO_ADD,
                ),
                copy_command_box(
                    arena,
                    t,
                    "Cargo.toml",
                    &format!("eayui = \"{WORKSPACE_VERSION}\""),
                    toml_copied,
                    ACT_CL_COPY_CARGO_TOML,
                ),
            ])
            .build(arena);

        let actions_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Button::new("GitHub Releases")
                    .leading_icon(IconKind::GitHub)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_CL_OPEN_RELEASES)
                    .build(arena, t),
                Button::new("crates.io")
                    .leading_icon(IconKind::Package)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_OPEN_CRATES_IO)
                    .build(arena, t),
                Button::new("docs.rs")
                    .leading_icon(IconKind::BookOpen)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_OPEN_DOCS_RS)
                    .build(arena, t),
                Button::new("Repository")
                    .leading_icon(IconKind::ExternalLink)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_OPEN_GITHUB)
                    .build(arena, t),
                Button::new(if live.loading {
                    "Syncing..."
                } else {
                    "Refresh Live Stats"
                })
                .leading_icon(IconKind::RefreshCw)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(ACT_LIVE_STATS_REFRESH)
                .build(arena, t),
            ])
            .build(arena);

        let raw = div()
            .col()
            .w_full()
            .anchor(ANCHOR_CL_LATEST)
            .gap(14.0)
            .p(20.0)
            .children([
                meta_badges,
                headline,
                live_strip,
                highlights,
                install_row,
                actions_row,
            ])
            .build(arena);

        let top_bg = if is_dark {
            c.elevated.with_alpha(0.95)
        } else {
            c.surface
        };
        let dec = BoxDecoration::new()
            .gradient(Gradient::linear(180.0, top_bg, c.surface))
            .border_radius(BorderRadius::circular(t.radius.lg.max(12.0)))
            .border(BorderSides::all(1.0, c.accent.with_alpha(0.45)))
            .shadow(BoxShadow::inset(
                0.0,
                1.0,
                0.0,
                0.0,
                if is_dark {
                    Rgba::rgba8(255, 255, 255, 28)
                } else {
                    Rgba::rgba8(255, 255, 255, 210)
                },
            ))
            .shadow(BoxShadow::new(
                0.0,
                12.0,
                28.0,
                -8.0,
                c.accent.with_alpha(if is_dark { 0.16 } else { 0.10 }),
            ));
        decorate_node(arena, raw, dec)
    }
}

fn copy_command_box(
    arena: &mut UiArena,
    t: &EayTheme,
    tag: &str,
    cmd: &str,
    copied: bool,
    action: ActionId,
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

fn truncate_summary(s: &str, max_chars: usize) -> String {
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

fn render_live_stats_strip(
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
        (Some(s), Some(f)) => format!("{} stars · {} forks", format_compact_count(s), format_compact_count(f)),
        (Some(s), None) => format!("{} stars", format_compact_count(s)),
        _ => if live.loading { "Syncing…".into() } else { "Eay-Core/eayui".into() },
    };
    let dl_val = match (live.crates_io_downloads, live.crates_io_recent_downloads) {
        (Some(all), Some(rec)) => format!("{} total · {} / 90d", format_compact_count(all), format_compact_count(rec)),
        (Some(all), None) => format!("{} downloads", format_compact_count(all)),
        _ => if live.loading { "Syncing…".into() } else { "crates.io/crates/eayui".into() },
    };
    let gh_tag_val = match (live.gh_latest_tag.as_deref(), live.gh_published_at.as_deref()) {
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
