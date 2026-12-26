//! Shared navigation chrome: sidebars, code blocks, and command palette items (top bar lives in `navbar.rs`).

use crate::catalog::COMPONENTS;
use crate::{DocsApp, Msg, PaletteItem};
use eayui_components::{Button, ButtonVariant, CommandItem, ControlSize, Separator};
use eayui_core::{NodeId, UiArena, div, text_medium, text_mono, text_no_wrap};

/// Palette detail for the icon gallery entry; built once so the palette can borrow it.
static ICON_SEARCH_DETAIL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

impl DocsApp {
    /// Renders a uniform, line-numbered code block with a header bar and Copy button.
    pub(crate) fn render_code_block(
        &self,
        arena: &mut UiArena,
        title: &str,
        code: &str,
        show_line_numbers: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr_title = text_medium(arena, title, c.text_muted, t.type_scale.caption);
        let copy_btn = Button::new(if self.code_copied { "Copied!" } else { "Copy" })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(Msg::CopyCode)
            .build(arena, t);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(t.space.md)
            .py(t.space.xs)
            .bg(c.elevated)
            .children([hdr_title, copy_btn])
            .build(arena);

        let divider = Separator::horizontal().build(arena, t);

        let lang = if title.ends_with(".toml") {
            Some("toml")
        } else if title.contains("Terminal") || title.ends_with(".sh") {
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

    pub(crate) fn palette_items(&self) -> Vec<CommandItem<'static>> {
        let mut items: Vec<CommandItem<'static>> = Vec::with_capacity(COMPONENTS.len() + 48);

        // Quick Actions (Glass, Share URL, Theme Mode, CLI)
        items.push(
            CommandItem::new(
                if self.nav.glass {
                    "Liquid Glass: Turn Off"
                } else {
                    "Liquid Glass: Turn On"
                },
                Msg::Palette(PaletteItem::Extra(20)),
            )
            .detail("Toggle seamless GPU refraction across every route & overlay")
            .shortcut("Glass"),
        );
        items.push(
            CommandItem::new(
                "Open Liquid Glass Studio",
                Msg::Palette(PaletteItem::Extra(21)),
            )
            .detail("Adjust refraction, blur, dispersion, presets & export Rust code")
            .shortcut("Studio"),
        );
        items.push(
            CommandItem::new(
                "Copy Shareable Theme & Glass URL",
                Msg::Palette(PaletteItem::Extra(22)),
            )
            .detail("Copy a deep link preserving active theme, density & glass tuning")
            .shortcut("Share"),
        );
        items.push(
            CommandItem::new(
                "Switch Dark / Light Mode",
                Msg::Palette(PaletteItem::Extra(1)),
            )
            .detail("Toggle between Dark and Light appearance")
            .shortcut("Theme"),
        );
        items.push(
            CommandItem::new(
                "Copy: cargo add eayui",
                Msg::Palette(PaletteItem::Extra(23)),
            )
            .detail("Copy Cargo install command to clipboard")
            .shortcut("CLI"),
        );
        items.push(
            CommandItem::new(
                "Copy: npx skills add eay-core/eayui",
                Msg::Palette(PaletteItem::Extra(24)),
            )
            .detail("Install the official eayui AI agent skill package")
            .shortcut("Skill"),
        );

        // Curated NamedTheme recipes (25..31)
        const RECIPES: [(&str, &str); 6] = [
            (
                "Theme Recipe: Ocean",
                "Cool slate surfaces with sky-blue accent",
            ),
            (
                "Theme Recipe: Forest",
                "Organic neutral surfaces with emerald accent",
            ),
            (
                "Theme Recipe: Sunset",
                "Warm stone surfaces with amber-orange accent",
            ),
            (
                "Theme Recipe: Grape",
                "Zinc surfaces with vibrant violet accent",
            ),
            (
                "Theme Recipe: Rose",
                "Neutral surfaces with crimson-rose accent",
            ),
            (
                "Theme Recipe: Graphite",
                "Pure monochrome high-contrast palette",
            ),
        ];
        for (i, &(label, detail)) in RECIPES.iter().enumerate() {
            items.push(
                CommandItem::new(label, Msg::Palette(PaletteItem::Extra(25 + i as u8)))
                    .detail(detail)
                    .shortcut("Recipe"),
            );
        }

        // Density presets (31..34)
        const DENSITIES: [(&str, &str); 3] = [
            (
                "Density: Compact",
                "Tighter 0.75x spacing for dense IDE & data views",
            ),
            ("Density: Default", "Balanced 1.0x spacing scale"),
            (
                "Density: Comfortable",
                "Airy 1.25x spacing for editorial & touch layouts",
            ),
        ];
        for (i, &(label, detail)) in DENSITIES.iter().enumerate() {
            items.push(
                CommandItem::new(label, Msg::Palette(PaletteItem::Extra(31 + i as u8)))
                    .detail(detail)
                    .shortcut("Density"),
            );
        }

        // Pages
        items.push(
            CommandItem::new("Components Directory", Msg::Palette(PaletteItem::Extra(0)))
                .detail("Browse all eayui-components widgets")
                .shortcut("/docs/components"),
        );
        items.push(
            CommandItem::new("UI Blocks", Msg::Palette(PaletteItem::Extra(6)))
                .detail("Whole screens to copy, by category")
                .shortcut("/blocks"),
        );
        items.push(
            CommandItem::new("AI Agent Skills", Msg::Palette(PaletteItem::Extra(12)))
                .detail("Multi-agent CLI install tabs & live SKILL.md explorer")
                .shortcut("/skills"),
        );
        items.push(
            CommandItem::new(
                "Starter App Generator",
                Msg::Palette(PaletteItem::Extra(13)),
            )
            .detail("Generate Cargo.toml, src/main.rs & WASM starter scaffold")
            .shortcut("/docs"),
        );
        items.push(
            CommandItem::new("Icons Gallery", Msg::Palette(PaletteItem::Extra(5)))
                .detail(
                    ICON_SEARCH_DETAIL
                        .get_or_init(|| {
                            format!(
                                "Search {} GPU SDF icons across {} categories",
                                crate::stats::thousands(crate::stats::ICON_COUNT),
                                crate::stats::ICON_CATEGORY_COUNT
                            )
                        })
                        .as_str(),
                )
                .shortcut("/icons"),
        );
        items.push(
            CommandItem::new("Charts Gallery", Msg::Palette(PaletteItem::Extra(7)))
                .detail("GPU-accelerated area, bar, line, pie & radar charts")
                .shortcut("/charts"),
        );
        items.push(
            CommandItem::new("Theme Studio", Msg::Palette(PaletteItem::Extra(8)))
                .detail("Live colour palettes, NamedTheme recipes & WCAG audit")
                .shortcut("/themes"),
        );
        items.push(
            CommandItem::new("Motion & Transitions", Msg::Palette(PaletteItem::Extra(9)))
                .detail("120 FPS springs, choreography & reduced-motion")
                .shortcut("/motion"),
        );
        items.push(
            CommandItem::new(
                "Typeset Docs & Builder",
                Msg::Palette(PaletteItem::Extra(2)),
            )
            .detail("Pure Rust typographic rhythm & Markdown builder")
            .shortcut("/typeset"),
        );
        items.push(
            CommandItem::new("GPU Stress Benchmarks", Msg::Palette(PaletteItem::Extra(3)))
                .detail("10K VirtualList, 500 SDF Cards & Spring Storm")
                .shortcut("/benchmarks"),
        );
        items.push(
            CommandItem::new("AI Components", Msg::Palette(PaletteItem::Extra(4)))
                .detail("Agent thread patterns composed from eayui widgets")
                .shortcut("/ai"),
        );
        items.push(
            CommandItem::new("Changelog & Releases", Msg::Palette(PaletteItem::Extra(10)))
                .detail("Live GitHub & crates.io synced release notes & version history")
                .shortcut("/changelog"),
        );
        items.push(
            CommandItem::new("Open on crates.io", Msg::Palette(PaletteItem::Extra(11)))
                .detail("View published eayui crate registry page on crates.io")
                .shortcut("crates.io"),
        );

        // Featured Blocks quick-jumps (34..42)
        const FEATURED_BLOCKS: [(&str, &str); 8] = [
            (
                "Block: PR Code Review (review-01)",
                "CodeDiff + JsonTree AST inspector",
            ),
            (
                "Block: Revenue Query Console (analytics-01)",
                "QueryBuilder + Sparklines + DataTable",
            ),
            (
                "Block: Liquid Glass Desktop (glass-01)",
                "Refracting cards, dock & optical sliders",
            ),
            (
                "Block: SaaS Dashboard (dashboard-01)",
                "Sidebar + KPI tiles + Area chart + Table",
            ),
            (
                "Block: AI Chat Workspace (chat-01)",
                "Threads, prompt composer & attachments",
            ),
            (
                "Block: Developer IDE (ide-01)",
                "CodeEditor + API console + Terminal",
            ),
            (
                "Block: Checkout & Sign-Off (checkout-01)",
                "Multi-currency input + SignaturePad + QR",
            ),
            (
                "Block: Mobile Sliver Feed (media-feed-01)",
                "SliverAppBar + MasonryGrid + Pull-to-refresh",
            ),
        ];
        for (i, &(label, detail)) in FEATURED_BLOCKS.iter().enumerate() {
            items.push(
                CommandItem::new(label, Msg::Palette(PaletteItem::Extra(34 + i as u8)))
                    .detail(detail)
                    .shortcut("Block"),
            );
        }

        // Icon gallery quick-searches (42..48)
        const ICON_SEARCHES: [(&str, &str); 6] = [
            (
                "Icons Search: arrows",
                "Jump to /icons filtered by arrow glyphs",
            ),
            (
                "Icons Search: chart",
                "Jump to /icons filtered by chart & analytics icons",
            ),
            (
                "Icons Search: git",
                "Jump to /icons filtered by git & code review icons",
            ),
            (
                "Icons Search: sparkle",
                "Jump to /icons filtered by AI & magic icons",
            ),
            (
                "Icons Search: file",
                "Jump to /icons filtered by file & document icons",
            ),
            (
                "Icons Search: play",
                "Jump to /icons filtered by media playback icons",
            ),
        ];
        for (i, &(label, detail)) in ICON_SEARCHES.iter().enumerate() {
            items.push(
                CommandItem::new(label, Msg::Palette(PaletteItem::Extra(42 + i as u8)))
                    .detail(detail)
                    .shortcut("Icons"),
            );
        }

        // All 161 components
        for (idx, c) in COMPONENTS.iter().enumerate() {
            items.push(
                CommandItem::new(c.name, Msg::Palette(PaletteItem::Component(idx)))
                    .detail(c.category.label())
                    .shortcut("Component"),
            );
        }
        items
    }

    /// Executes an item picked from the `⌘K` Command Palette.
    /// Runs a command palette entry.
    pub(crate) fn run_palette_item(&mut self, item: PaletteItem) {
        let n = match item {
            PaletteItem::Component(idx) => {
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(crate::Route::ComponentDetail(doc.id));
                }
                return;
            }
            PaletteItem::Extra(n) => usize::from(n),
        };
        match n {
            0 => self.navigate_to(crate::Route::ComponentsIndex),
            1 => self.apply(Msg::CycleTheme),
            2 => self.navigate_to(crate::Route::Typeset),
            3 => self.navigate_to(crate::Route::Benchmarks),
            4 => self.navigate_to(crate::Route::Ai),
            5 => self.navigate_to(crate::Route::Icons),
            6 => self.navigate_to(crate::Route::Blocks),
            7 => self.navigate_to(crate::Route::Charts),
            8 => self.navigate_to(crate::Route::Themes),
            9 => self.navigate_to(crate::Route::Motion),
            10 => self.navigate_to(crate::Route::Changelog),
            11 => crate::browser_interop::open_external_url(
                crate::changelog::parser::CRATES_IO_ROOT_URL,
            ),
            12 => self.navigate_to(crate::Route::Skills),
            13 => {
                self.navigate_to(crate::Route::Docs);
                self.pending_toc_anchor
                    .set(Some((crate::SCROLL_MAIN, crate::ANCHOR_DOCS_STARTER)));
            }
            20 => {
                self.nav.glass = !self.nav.glass;
                crate::browser_interop::save_pref(
                    crate::navbar::GLASS_PREF_KEY,
                    if self.nav.glass { "1" } else { "0" },
                );
            }
            21 => {
                self.nav.glass_popover_open = true;
            }
            22 => {
                let url = self.build_share_url();
                crate::copy_to_clipboard(&url);
                self.nav.share_url_copied = true;
            }
            23 => crate::copy_to_clipboard("cargo add eayui"),
            24 => crate::copy_to_clipboard("npx skills add eay-core/eayui --skill eayui"),
            n @ 25..=30 => {
                let named = eayui_core::NamedTheme::ALL[n - 25];
                self.apply_named_theme(named);
            }
            n @ 31..=33 => {
                self.theme_studio.adv.opts[crate::themes::advanced::ROW_SPACE] = n - 31;
                self.rebuild_theme();
            }
            n @ 34..=41 => {
                const BLOCK_IDS: [usize; 8] = [21, 20, 19, 0, 3, 13, 16, 9];
                let idx = BLOCK_IDS[n - 34];
                self.blocks.selected_block = Some(idx);
                if let Some(entry) = crate::blocks::catalog::find_block_by_index(idx) {
                    self.blocks.cats_open[entry.category.index()] = true;
                }
                self.navigate_to(crate::Route::Blocks);
            }
            n @ 42..=47 => {
                const QUERIES: [&str; 6] = ["arrow", "chart", "git", "sparkle", "file", "play"];
                self.icons.query = QUERIES[n - 42].to_string();
                self.icons.pending_scroll_reset.set(true);
                self.navigate_to(crate::Route::Icons);
            }
            _ => {}
        }
        self.palette_open = false;
    }
}
