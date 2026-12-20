//! Dedicated `/themes` Visual Theme Studio & shadcn-grade Theming Documentation.

pub(crate) mod advanced;
mod advanced_view;
mod contrast;
mod docs_sections;
mod export;
mod handlers;
mod preview;
pub(crate) mod state;
mod studio;
mod tokens_table;

pub(crate) use state::{ACCENT_PRESETS, RADIUS_PRESETS, ThemeStudioState};

use crate::{
    ANCHOR_THEMES_BASE_COLORS, ANCHOR_THEMES_CONVENTION, ANCHOR_THEMES_CUSTOMIZE,
    ANCHOR_THEMES_NEW_TOKENS, ANCHOR_THEMES_PREVIEW, ANCHOR_THEMES_RADIUS, ANCHOR_THEMES_SCAFFOLD,
    ANCHOR_THEMES_TOKENS, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, ControlSize, Icon,
    IconKind, Separator,
};
use eayui_core::{ColorRole, EayTheme, NodeId, UiArena, div, text, text_bold};

/// Theme preset options cycled by the top-right theme switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    /// Default monochrome dark preset.
    Dark,
    /// Monochrome light preset.
    Light,
    /// Cobalt accent dark preset.
    Cobalt,
}

impl ThemePreset {
    #[allow(dead_code)]
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Cobalt,
            Self::Cobalt => Self::Dark,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Cobalt => "Cobalt",
        }
    }

    pub(crate) fn build_theme(self) -> EayTheme {
        match self {
            Self::Dark => EayTheme::dark(),
            Self::Light => EayTheme::light(),
            Self::Cobalt => EayTheme::dark()
                .to_builder()
                .accent_hex("#3E63DD")
                .color_hex(ColorRole::FocusRing, "#3E63DD")
                .build()
                .unwrap_or_else(|_| EayTheme::dark()),
        }
    }
}

impl DocsApp {
    /// Renders the complete `/themes` page: Visual Theme Studio, Live Preview Matrix,
    /// Token Convention (with WCAG contrast ratios), Complete Theme Tokens Table,
    /// Radius Scale visualizer, 7 Base Colors gallery, Adding Tokens guide, and
    /// collapsible Default Theme Scaffold.
    pub(crate) fn render_themes_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::Msg::Nav(crate::Nav::Home)),
            BreadcrumbItem::current("Theming"),
        ])
        .build(arena, t);

        let share_btn = Button::new(if self.nav.share_url_copied {
            "Link Copied!"
        } else {
            "Share Theme URL"
        })
        .leading_icon(if self.nav.share_url_copied {
            IconKind::Check
        } else {
            IconKind::Share
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Page(crate::PageMsg::Glass(
            crate::page_msg::GlassPageMsg::GlassCopyShare,
        )))
        .build(arena, t);

        let title_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(t.space.sm)
                    .children([
                        text_bold(arena, "Theming", c.text, 28.0),
                        Badge::new("7 Base Palettes • Live GPU Tokens")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                share_btn,
            ])
            .build(arena);

        let lead = text(
            arena,
            "Semantic design tokens, 7 official base colour families, single-source derived corner radii, and instant Dark / Light switching across all 161 native Rust components.",
            c.text_muted,
            t.type_scale.body,
        );

        let hero_callout = div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .p(12.0)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(t.radius.lg)
            .children([
                Icon::new(IconKind::Sparkles)
                    .size(16.0)
                    .color(c.accent)
                    .build(arena, t),
                div()
                    .grow(1.0)
                    .child(text(
                        arena,
                        "Build your theme visually right below — preview base colours, primary accents, and --radius live across every widget, then copy the Rust, TOML, or CSS token scaffold.",
                        c.text_secondary,
                        t.type_scale.small,
                    ))
                    .build(arena),
            ])
            .build(arena);

        let anchor_wrap = |arena: &mut UiArena, anchor: u64, child: NodeId| {
            div()
                .col()
                .w_full()
                .anchor(anchor)
                .child(child)
                .build(arena)
        };

        let s_customizer = self.render_theme_customizer(arena);
        let s_customizer = anchor_wrap(arena, ANCHOR_THEMES_CUSTOMIZE, s_customizer);
        let s_advanced = self.render_theme_advanced(arena);

        let s_preview = self.render_theme_live_preview(arena);
        let s_preview = anchor_wrap(arena, ANCHOR_THEMES_PREVIEW, s_preview);

        let s_wcag = self.render_wcag_contrast_checker(arena);

        let s_convention = self.render_token_convention(arena);
        let s_convention = anchor_wrap(arena, ANCHOR_THEMES_CONVENTION, s_convention);

        let s_tokens = self.render_theme_tokens_table(arena);
        let s_tokens = anchor_wrap(arena, ANCHOR_THEMES_TOKENS, s_tokens);

        let s_radius = self.render_radius_scale_section(arena);
        let s_radius = anchor_wrap(arena, ANCHOR_THEMES_RADIUS, s_radius);

        let s_base_colors = self.render_base_colors_section(arena);
        let s_base_colors = anchor_wrap(arena, ANCHOR_THEMES_BASE_COLORS, s_base_colors);

        let s_new_tokens = self.render_adding_tokens_section(arena);
        let s_new_tokens = anchor_wrap(arena, ANCHOR_THEMES_NEW_TOKENS, s_new_tokens);

        let s_scaffold = self.render_default_scaffold_section(arena);
        let s_scaffold = anchor_wrap(arena, ANCHOR_THEMES_SCAFFOLD, s_scaffold);

        let sep1 = Separator::horizontal().margin(4.0).build(arena, t);
        let sep2 = Separator::horizontal().margin(4.0).build(arena, t);
        let sep3 = Separator::horizontal().margin(4.0).build(arena, t);

        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([
                crumb,
                title_row,
                lead,
                hero_callout,
                s_customizer,
                s_advanced,
                s_preview,
                s_wcag,
                sep1,
                s_convention,
                s_tokens,
                sep2,
                s_radius,
                s_base_colors,
                sep3,
                s_new_tokens,
                s_scaffold,
            ])
            .build(arena)
    }
}
