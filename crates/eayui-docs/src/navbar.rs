//! Docs top chrome in the style of shadcn.io: dismissible announcement bar,
//! frosted sticky header (brand, underlined nav links, search field, GitHub,
//! theme toggle, CTA) and a hamburger menu panel on narrow viewports.

use crate::blocks::Tune;
use crate::changelog::parser::WORKSPACE_VERSION;
use crate::live_stats::{current_live_stats, format_compact_count};
use crate::{
    ACT_CYCLE_THEME, ACT_NAV_BENCHMARKS, ACT_NAV_BLOCKS, ACT_NAV_CHANGELOG, ACT_NAV_CHARTS,
    ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_ICONS, ACT_NAV_MOTION, ACT_NAV_SKILLS,
    ACT_NAV_THEMES, ACT_NAV_TYPESET, ACT_OPEN_GITHUB, ACT_OPEN_PALETTE, DocsApp, Route,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Image, LiquidGlass,
};
use eayui_core::{
    ActionId, BorderSides, EayTheme, Gradient, ImageId, NodeId, UiArena, decode_rgba8, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Header height in logical pixels.
pub(crate) const HEADER_H: f32 = 56.0;
/// Announcement bar height in logical pixels.
const ANNOUNCE_H: f32 = 36.0;
/// Dismisses the announcement bar for this session.
pub(crate) const ACT_DISMISS_ANNOUNCE: ActionId = 50;
/// Opens / closes the narrow-viewport navigation menu.
pub(crate) const ACT_TOGGLE_NAV_MENU: ActionId = 51;
/// Toggles glass mode: a liquid-glass header floating over scrolling content.
pub(crate) const ACT_TOGGLE_GLASS: ActionId = 52;
/// Below this width the nav links move into the hamburger menu.
const NARROW_W: f32 = 960.0;

/// Transparent brand mark for dark canvases (white letters).
const MARK_DARK: ImageId = ImageId(0xEA1B_0002);
/// Brand mark variant with dark letters for light canvases.
const MARK_LIGHT: ImageId = ImageId(0xEA1B_0003);

/// `localStorage` key holding `"1"` while glass mode is on.
pub(crate) const GLASS_PREF_KEY: &str = "eayui.glass.v1";

/// Session state of the top chrome.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct NavChrome {
    pub(crate) menu_open: bool,
    pub(crate) announce_dismissed: bool,
    /// Glass mode: the header floats as liquid glass over the page.
    pub(crate) glass: bool,
    /// Whether the floating Liquid Glass Studio popover is open.
    pub(crate) glass_popover_open: bool,
    /// Active optical preset index in the Liquid Glass Studio (`0..4`).
    pub(crate) glass_preset: usize,
    /// Feedback flag after copying live `BoxDecoration::liquid_glass` Rust code.
    pub(crate) glass_code_copied: bool,
    /// Feedback flag after copying a shareable URL with theme & glass tuning.
    pub(crate) share_url_copied: bool,
}

/// The eayui hexagon mark on a transparent background, tuned for the theme.
pub(crate) fn brand_mark(arena: &mut UiArena, theme: &EayTheme, size: f32) -> NodeId {
    let id = if theme.is_dark() {
        arena.images.ensure_with(MARK_DARK, || {
            decode_rgba8(include_bytes!("../../../assets/brand/eayui-mark-256.png"))
                .expect("bundled brand mark decodes")
        });
        MARK_DARK
    } else {
        arena.images.ensure_with(MARK_LIGHT, || {
            decode_rgba8(include_bytes!(
                "../../../assets/brand/eayui-mark-light-256.png"
            ))
            .expect("bundled light brand mark decodes")
        });
        MARK_LIGHT
    };
    Image::new(id)
        .size(size, size)
        .bordered(false)
        .build(arena, theme)
}

/// `(label, route-active, action)` for every top-level page, in menu order.
fn nav_entries(route: Route) -> [(&'static str, bool, ActionId); 10] {
    let comp = matches!(route, Route::ComponentsIndex | Route::ComponentDetail(_));
    [
        ("Docs", route == Route::Docs, ACT_NAV_DOCS),
        ("Components", comp, ACT_NAV_COMPONENTS),
        ("Blocks", route == Route::Blocks, ACT_NAV_BLOCKS),
        ("Charts", route == Route::Charts, ACT_NAV_CHARTS),
        ("Icons", route == Route::Icons, ACT_NAV_ICONS),
        ("Themes", route == Route::Themes, ACT_NAV_THEMES),
        ("Skills", route == Route::Skills, ACT_NAV_SKILLS),
        ("Typeset", route == Route::Typeset, ACT_NAV_TYPESET),
        ("Motion", route == Route::Motion, ACT_NAV_MOTION),
        ("Benchmarks", route == Route::Benchmarks, ACT_NAV_BENCHMARKS),
    ]
}

impl DocsApp {
    /// Total height of the top chrome (announcement bar + header).
    pub(crate) fn chrome_h(&self) -> f32 {
        if self.nav.glass {
            0.0
        } else {
            self.overlay_h()
        }
    }

    /// Visual height of the top chrome, whether it takes layout space or floats.
    pub(crate) fn overlay_h(&self) -> f32 {
        HEADER_H
            + if self.nav.announce_dismissed {
                0.0
            } else {
                ANNOUNCE_H
            }
    }

    /// Top padding scroll areas need so content starts below the floating
    /// glass header (and scrolls underneath it). `0` outside glass mode.
    pub(crate) fn glass_top(&self) -> f32 {
        if self.nav.glass {
            self.overlay_h()
        } else {
            0.0
        }
    }

    /// Announcement bar + header, stacked.
    pub(crate) fn render_navbar(&self, arena: &mut UiArena) -> NodeId {
        let mut kids = Vec::with_capacity(2);
        if !self.nav.announce_dismissed {
            kids.push(self.render_announce(arena));
        }
        kids.push(self.render_header(arena));
        div().col().w_full().shrink_0().children(kids).build(arena)
    }

    fn render_announce(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let compact = arena.is_compact();
        let msg = if compact {
            "Breakpoints, dock layouts & effects"
        } else {
            "Responsive breakpoints, dock layouts, named themes & GPU effect components"
        };
        let msg = text(arena, msg, c.text_secondary, t.type_scale.small);
        let link = text_medium(arena, "See what's new", c.text, t.type_scale.small);
        let arrow = Icon::new(IconKind::ArrowRight)
            .size(12.0)
            .color(c.text)
            .build(arena, t);
        let cta = div()
            .row()
            .items_center()
            .gap(4.0)
            .shrink_0()
            .px(6.0)
            .py(2.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(ACT_NAV_CHANGELOG)
            .children([text_no_wrap(arena, link), arrow])
            .build(arena);
        let center = div()
            .row()
            .items_center()
            .justify_center()
            .gap(10.0)
            .grow(1.0)
            .min_w(0.0)
            .clip()
            .children([
                Badge::new("New").tone(BadgeTone::Accent).build(arena, t),
                text_no_wrap(arena, msg),
                cta,
            ])
            .build(arena);
        let close = div()
            .row()
            .w(24.0)
            .h(24.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(ACT_DISMISS_ANNOUNCE)
            .child(
                Icon::new(IconKind::Close)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);
        let wash = c.accent.with_alpha(if t.is_dark() { 0.16 } else { 0.10 });
        let bar = div()
            .row()
            .w_full()
            .h(ANNOUNCE_H)
            .shrink_0()
            .items_center()
            .px(t.space.md)
            .gap(t.space.sm)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border.with_alpha(if self.nav.glass { 0.55 } else { 1.0 })))
            .children([div().w(24.0).shrink_0().build(arena), center, close]);
        if self.nav.glass {
            let glass = Tune::read(arena).tuned(
                LiquidGlass::REGULAR.dark(t.is_dark()).tinted(wash),
                false,
            );
            return bar.liquid_glass(glass).build(arena);
        }
        bar.bg(c.canvas)
            .bg_gradient(Gradient::linear_stops(
                90.0,
                &[c.accent.with_alpha(0.0), wash, c.accent.with_alpha(0.0)],
            ))
            .build(arena)
    }

    fn render_header(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let narrow = vw < NARROW_W;
        let show_all_links = vw >= 1340.0;
        let show_mid_links = vw >= 1140.0;
        let show_search_input = vw >= 1100.0;
        let show_gh_meta = vw >= 1200.0;

        // --- Brand ---
        let mark = brand_mark(arena, t, 28.0);
        let word = text_semibold(arena, "eayui", c.text, 16.0);
        let brand = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(8.0)
            .px(4.0)
            .py(2.0)
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(ACT_NAV_HOME)
            .children([mark, text_no_wrap(arena, word)])
            .build(arena);
        let mut left = Vec::with_capacity(4);
        if narrow {
            left.push(self.icon_btn(
                arena,
                if self.nav.menu_open {
                    IconKind::Close
                } else {
                    IconKind::Menu
                },
                ACT_TOGGLE_NAV_MENU,
            ));
        }
        left.push(brand);
        if !arena.is_compact() {
            left.push(self.version_pill(arena));
        }
        if !narrow {
            let links: Vec<NodeId> = nav_entries(self.route)
                .into_iter()
                .filter(|&(label, active, _)| {
                    active
                        || show_all_links
                        || (show_mid_links && !matches!(label, "Typeset" | "Benchmarks"))
                        || !matches!(label, "Typeset" | "Motion" | "Benchmarks")
                })
                .map(|(label, active, act)| self.nav_link(arena, label, active, act))
                .collect();
            left.push(
                div()
                    .row()
                    .items_center()
                    .gap(2.0)
                    .ml(t.space.xs)
                    .min_w(0.0)
                    .clip()
                    .children(links)
                    .build(arena),
            );
        }
        let left = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .clip()
            .items_center()
            .gap(6.0)
            .children(left)
            .build(arena);

        // --- Right cluster ---
        let mut right = vec![self.search_field(arena, show_search_input, vw >= 1360.0)];
        let live = current_live_stats();
        let gh_icon = Icon::new(IconKind::GitHub)
            .size(15.0)
            .color(c.text_secondary)
            .build(arena, t);
        let mut gh_kids = vec![gh_icon];
        if show_gh_meta {
            if let Some(s) = live.stars {
                let star_icon = Icon::new(IconKind::Star)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t);
                let count = text_mono(arena, format_compact_count(s), c.text_secondary, 12.0);
                gh_kids.push(star_icon);
                gh_kids.push(text_no_wrap(arena, count));
            } else {
                let txt = text_medium(arena, "GitHub", c.text_secondary, 12.5);
                gh_kids.push(text_no_wrap(arena, txt));
            }
        }
        right.push(
            div()
                .row()
                .h(32.0)
                .min_w(32.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .gap(5.0)
                .px(if show_gh_meta { 9.0 } else { 0.0 })
                .rounded(t.radius.md)
                .hover_bg(c.hover)
                .on_click(ACT_OPEN_GITHUB)
                .children(gh_kids)
                .build(arena),
        );
        let glass_active = self.nav.glass || self.nav.glass_popover_open;
        let glass_icon = Icon::new(IconKind::Droplet)
            .size(15.0)
            .color(if glass_active { c.accent } else { c.text_secondary })
            .build(arena, t);
        let glass_btn = div()
            .row()
            .w(32.0)
            .h(32.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(if glass_active { c.accent.with_alpha(0.14) } else { c.canvas.with_alpha(0.0) })
            .border(if glass_active { 1.0 } else { 0.0 }, c.accent.with_alpha(0.45))
            .hover_bg(c.hover)
            .on_click(crate::glass_popover::ACT_TOGGLE_GLASS_POPOVER)
            .child(glass_icon)
            .build(arena);
        right.push(glass_btn);
        right.push(self.render_theme_studio_nav_btn(arena));
        let th_pop = if self.theme_pulse_gen == 0 { 1.0 } else {
            arena.animate_spring_from(0x5355_4E4D ^ self.theme_pulse_gen, 0.64, 1.0)
        };
        let th_ic = Icon::new(if self.theme_studio.mode.is_dark() { IconKind::Moon } else { IconKind::Sun })
            .size(15.0).color(c.text_secondary).build(arena, t);
        let th_wrap = div().row().items_center().justify_center().scale(th_pop).child(th_ic).build(arena);
        right.push(self.icon_btn_node(arena, th_wrap, ACT_CYCLE_THEME));
        if !arena.is_compact() {
            right.push(
                Button::new("Get Started")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_DOCS)
                    .build(arena, t),
            );
        }
        let right = div()
            .row()
            .shrink_0()
            .items_center()
            .gap(4.0)
            .children(right)
            .build(arena);

        let inner = div()
            .row()
            .w_full()
            .max_w(1440.0)
            .items_center()
            .justify_between()
            .gap(12.0)
            .px(if narrow { t.space.md } else { t.space.xl })
            .children([left, right])
            .build(arena);
        let bar = div()
            .row()
            .w_full()
            .h(HEADER_H)
            .shrink_0()
            .items_center()
            .justify_center()
            .child(inner);
        if self.nav.glass {
            // Liquid glass that bends the page scrolling underneath it and follows live Tune settings.
            let glass = Tune::read(arena).tuned(LiquidGlass::REGULAR.dark(t.is_dark()), false);
            return bar.liquid_glass(glass).build(arena);
        }
        // Frosted glass over the page backdrop glow; skip expensive blur copy during active theme morph.
        let transitioning = self.theme != self.target_theme;
        let base = bar
            .bg(c.canvas.with_alpha(if transitioning { 0.92 } else if t.is_dark() { 0.72 } else { 0.8 }))
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border));
        if transitioning { base.build(arena) } else { base.backdrop_blur(14.0).build(arena) }
    }

    /// Full-width menu panel under the header on narrow viewports.
    pub(crate) fn render_nav_menu(&self, arena: &mut UiArena) -> Option<NodeId> {
        if !self.nav.menu_open || arena.viewport_width >= NARROW_W {
            return None;
        }
        let t = &self.theme;
        let c = &t.colors;
        let rows: Vec<NodeId> = nav_entries(self.route)
            .into_iter()
            .map(|(label, active, act)| {
                let lbl = if active {
                    text_semibold(arena, label, c.text, t.type_scale.label)
                } else {
                    text(arena, label, c.text_secondary, t.type_scale.label)
                };
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(t.space.md)
                    .py(10.0)
                    .rounded(t.radius.md)
                    .hover_bg(c.hover)
                    .on_click(act)
                    .child(lbl);
                if active {
                    row = row
                        .bg(c.elevated)
                        .child(div().w(6.0).h(6.0).rounded(3.0).bg(c.accent).build(arena));
                }
                row.build(arena)
            })
            .collect();
        let mut panel = div()
            .col()
            .w_full()
            .gap(2.0)
            .p(t.space.sm)
            .border_sides(BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .box_shadow(t.shadow.lg)
            .blocks_pointer()
            .children(rows);
        panel = if self.nav.glass {
            let glass = Tune::read(arena).tuned(LiquidGlass::THICK.dark(t.is_dark()), false);
            panel.liquid_glass(glass)
        } else {
            panel.bg(c.surface)
        };
        let panel = panel.build(arena);
        let scrim = div()
            .w_full()
            .grow(1.0)
            .bg(c.canvas.with_alpha(0.55))
            .on_click(ACT_TOGGLE_NAV_MENU)
            .build(arena);
        Some(
            div()
                .col()
                .absolute()
                .inset(Some(self.overlay_h()), Some(0.0), Some(0.0), Some(0.0))
                .z_index(60)
                .children([panel, scrim])
                .build(arena),
        )
    }

    fn version_pill(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.route == Route::Changelog;
        let ver = text_mono(
            arena,
            format!("v{WORKSPACE_VERSION}"),
            if active { c.accent } else { c.text_muted },
            11.0,
        );
        div()
            .row()
            .shrink_0()
            .items_center()
            .px(7.0)
            .py(2.5)
            .bg(if active {
                c.accent.with_alpha(0.16)
            } else if self.nav.glass {
                c.surface.with_alpha(0.28)
            } else {
                c.surface
            })
            .hover_bg(c.hover)
            .border(1.0, if active { c.accent.with_alpha(0.55) } else { c.border.with_alpha(if self.nav.glass { 0.6 } else { 1.0 }) })
            .rounded(99.0)
            .on_click(ACT_NAV_CHANGELOG)
            .child(text_no_wrap(arena, ver))
            .build(arena)
    }

    /// Text link with an accent underline when its page is active.
    fn nav_link(&self, arena: &mut UiArena, label: &str, active: bool, act: ActionId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let lbl = if active {
            text_medium(arena, label, c.text, 13.0)
        } else {
            text(arena, label, c.text_muted, 13.0)
        };
        let bar = div()
            .w_full()
            .h(2.0)
            .rounded(1.0)
            .bg(if active {
                c.accent
            } else {
                c.accent.with_alpha(0.0)
            })
            .build(arena);
        div()
            .col()
            .shrink_0()
            .items_center()
            .gap(4.0)
            .px(7.0)
            .pt(8.0)
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(act)
            .children([text_no_wrap(arena, lbl), bar])
            .build(arena)
    }

    /// Input-looking search trigger with a `⌘K` key cap; icon-only when `full` is false.
    fn search_field(&self, arena: &mut UiArena, full: bool, wide_input: bool) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let icon = Icon::new(IconKind::Search)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, t);
        if !full {
            return self.icon_btn_node(arena, icon, ACT_OPEN_PALETTE);
        }
        let hint_str = if wide_input {
            "Search documentation..."
        } else {
            "Search docs..."
        };
        let hint = text(arena, hint_str, c.text_muted, 12.5);
        let cmd = Icon::new(IconKind::Command).size(10.0).color(c.text_muted).build(arena, t);
        let k = text_mono(arena, "K", c.text_muted, 10.5);
        let cap = div()
            .row().items_center().shrink_0().gap(1.5).px(5.0).py(1.5)
            .bg(c.elevated).border(1.0, c.border).rounded(4.0)
            .children([cmd, text_no_wrap(arena, k)])
            .build(arena);
        div()
            .row().w(if wide_input { 220.0 } else { 172.0 }).h(32.0).shrink_0()
            .items_center().gap(8.0).pl(10.0).pr(6.0)
            .bg(c.surface.with_alpha(if self.nav.glass { 0.28 } else { 0.7 }))
            .hover_bg(c.hover)
            .border(1.0, c.border.with_alpha(if self.nav.glass { 0.6 } else { 1.0 }))
            .rounded(t.radius.md)
            .on_click(ACT_OPEN_PALETTE)
            .children([
                icon,
                div().grow(1.0).min_w(0.0).clip().child(text_no_wrap(arena, hint)).build(arena),
                cap,
            ])
            .build(arena)
    }

    fn icon_btn(&self, arena: &mut UiArena, kind: IconKind, act: ActionId) -> NodeId {
        let icon = Icon::new(kind).size(15.0).color(self.theme.colors.text_secondary).build(arena, &self.theme);
        self.icon_btn_node(arena, icon, act)
    }

    fn icon_btn_node(&self, arena: &mut UiArena, icon: NodeId, act: ActionId) -> NodeId {
        div()
            .row().w(32.0).h(32.0).shrink_0().items_center().justify_center()
            .rounded(self.theme.radius.md).hover_bg(self.theme.colors.hover)
            .on_click(act).child(icon)
            .build(arena)
    }
}
