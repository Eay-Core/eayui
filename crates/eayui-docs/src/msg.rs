//! Typed messages of the docs portal: what a click means, instead of a number.
//!
//! The portal moved from numeric action ids to messages one area at a time
//! (state model RFC, step 5). Nodes carry a [`Msg`] and [`DocsApp::update`]
//! handles it. Some demos still route through numeric ids internally, but no
//! numeric id reaches the app directly.

use crate::{DocsApp, Route};
use eayui_core::Message;

/// Everything a migrated part of the portal can ask the app to do.
///
/// Public only because it is the [`eayui_core::EayApp::Msg`] of [`DocsApp`].
/// Every payload is `Copy`, so `Msg` is too and can sit in tables of nav entries.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Msg {
    /// Go to a top-level route.
    Nav(Nav),
    /// Dismiss the announcement bar.
    DismissAnnounce,
    /// Open or close the menu on narrow viewports.
    ToggleNavMenu,
    /// A click on this navbar link: opens its menu, or its page when the menu is open.
    MegaLink(usize),
    /// The button in this navbar menu, which opens its page.
    MegaOpen(usize),
    /// Open or close this part of the menu on narrow viewports.
    NavSection(usize),
    /// Close the navbar menu.
    MegaClose,
    /// Open the blocks gallery at this category.
    BlockCategory(usize),
    /// Turn liquid glass on or off.
    ToggleGlass,
    /// Open or close the Liquid Glass Studio.
    ToggleGlassPopover,
    /// Switch between dark and light.
    CycleTheme,
    /// Open the repository on GitHub.
    OpenGithub,
    /// Open the repository of an app built with eayui, or its latest release.
    OpenApp {
        /// Index of the app in the Home section.
        index: usize,
        /// Whether to open the download page.
        download: bool,
    },
    /// Open the command palette.
    OpenPalette,
    /// Close the command palette.
    ClosePalette,
    /// Copy the code of the open component page.
    CopyCode,
    /// Clear the sidebar search.
    ClearSidebarSearch,
    /// Show or hide the docs sidebar.
    ToggleDocsSidebar,
    /// Open or close the sidebar switcher.
    ToggleSidebarSwitcher,
    /// Open the component page at this catalog index.
    /// Open the component page at this catalog index.
    SelectComponent(usize),
    /// Fold or unfold the sidebar section at this index.
    /// Fold or unfold the sidebar section at this index.
    SidebarSection(usize),
    /// Scroll to the table-of-contents entry at this index.
    /// Scroll to the table-of-contents entry at this index.
    TocSection(usize),
    /// An entry picked in the command palette.
    /// Run the command palette entry that was picked.
    Palette(PaletteItem),
    /// A click inside a playground that needs no answer.
    Press,
    /// A click on part `i` of a component in a playground. Needs no answer.
    Pick(usize),
    /// Something on a component page: the preview matrix, a preview, an example.
    Preview(crate::PreviewMsg),
    /// A remaining component-page demo that still maps back to a numeric id.
    Demo(crate::DemoMsg),
    /// A standalone docs page action (`home`, `themes`, `icons`, `charts`,
    /// `motion`, `ai`, `changelog`, `skills`, `starter`, `typeset`,
    /// `benchmarks`, popovers, and detail views).
    Page(crate::PageMsg),
    /// A `/blocks` explorer or block template action.
    Block(crate::BlockMsg),
}

impl Message for Msg {}

/// A top-level route reachable from the navbar and the sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Nav {
    /// The landing page.
    Home,
    /// The documentation index.
    Docs,
    /// The component catalog.
    Components,
    /// The blocks gallery.
    Blocks,
    /// The AI components page.
    Ai,
    /// The charts gallery.
    Charts,
    /// The icon gallery.
    Icons,
    /// The theme studio.
    Themes,
    /// The typeset page.
    Typeset,
    /// The motion page.
    Motion,
    /// The benchmarks page.
    Benchmarks,
    /// The agent skills page.
    Skills,
    /// The changelog.
    Changelog,
    /// The docs page, scrolled to the starter section.
    /// The docs page, scrolled to the starter section.
    Starter,
}

impl Nav {
    fn route(self) -> Route {
        match self {
            Self::Home => Route::Home,
            Self::Docs | Self::Starter => Route::Docs,
            Self::Components => Route::ComponentsIndex,
            Self::Blocks => Route::Blocks,
            Self::Ai => Route::Ai,
            Self::Charts => Route::Charts,
            Self::Icons => Route::Icons,
            Self::Themes => Route::Themes,
            Self::Typeset => Route::Typeset,
            Self::Motion => Route::Motion,
            Self::Benchmarks => Route::Benchmarks,
            Self::Skills => Route::Skills,
            Self::Changelog => Route::Changelog,
        }
    }
}

/// An entry of the command palette.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaletteItem {
    /// The component at this catalog index.
    /// The component at this catalog index.
    /// The component at this catalog index.
    Component(usize),
    /// One of the fixed commands and shortcuts (formerly `extra_base + n`).
    /// One of the fixed commands and shortcuts.
    /// One of the fixed commands and shortcuts.
    Extra(u8),
}

impl DocsApp {
    /// Handles a message from a migrated part of the portal.
    pub(crate) fn apply(&mut self, msg: Msg) {
        self.kbd_focus_ring_active = false;
        if !matches!(msg, Msg::MegaLink(_)) {
            self.mega_close();
        }
        match msg {
            Msg::MegaLink(i) => self.mega_click(i),
            Msg::MegaOpen(i) => self.apply(Msg::Nav(Self::mega_page(i))),
            Msg::MegaClose | Msg::Press | Msg::Pick(_) => {}
            Msg::BlockCategory(i) => {
                self.apply(Msg::Nav(Nav::Blocks));
                self.apply(crate::block_msg::ExplorerBlockMsg::BlocksShowCatBase(i).into());
            }
            Msg::Nav(nav) => {
                if matches!(nav, Nav::Components | Nav::Blocks) {
                    self.detail_ui.switcher_open = false;
                    self.blocks.switcher_open = false;
                }
                self.navigate_to(nav.route());
                if nav == Nav::Starter {
                    self.pending_toc_anchor
                        .set(Some((crate::SCROLL_MAIN, crate::ANCHOR_DOCS_STARTER)));
                }
            }
            Msg::DismissAnnounce => self.nav.announce_dismissed = true,
            Msg::ToggleNavMenu => {
                self.nav.menu_open = !self.nav.menu_open;
                self.nav.menu_section = None;
            }
            Msg::NavSection(i) => {
                let open = self.nav.menu_section == Some(i);
                self.nav.menu_section = (!open).then_some(i);
            }
            Msg::ToggleGlass => {
                self.nav.glass = !self.nav.glass;
                crate::browser_interop::save_pref(
                    crate::navbar::GLASS_PREF_KEY,
                    if self.nav.glass { "1" } else { "0" },
                );
            }
            Msg::ToggleGlassPopover => {
                self.nav.menu_open = false;
                self.nav.glass_popover_open = !self.nav.glass_popover_open;
                self.nav.glass_code_copied = false;
                self.nav.share_url_copied = false;
            }
            Msg::CycleTheme => self.toggle_theme_mode(),
            Msg::OpenGithub => {
                crate::browser_interop::open_external_url(
                    crate::changelog::parser::GITHUB_REPO_URL,
                );
            }
            Msg::OpenApp { index, download } => {
                if let Some(url) = crate::home::app_url(index, download) {
                    crate::browser_interop::open_external_url(url);
                }
            }
            Msg::OpenPalette => {
                self.palette_open = true;
                self.palette_query.clear();
                self.palette_selected = 0;
                self.palette_scroll_sync.set(true);
            }
            Msg::ClosePalette => self.palette_open = false,
            Msg::CopyCode => {
                self.code_copied = true;
                if let Route::ComponentDetail(id) = self.route {
                    crate::copy_to_clipboard(&crate::source::component_code(id).full);
                }
            }
            Msg::ClearSidebarSearch => self.sidebar_query.clear(),
            Msg::ToggleDocsSidebar => {
                self.detail_ui.sidebar_open = !self.detail_ui.sidebar_open;
                self.detail_ui.switcher_open = false;
            }
            Msg::ToggleSidebarSwitcher => {
                self.detail_ui.switcher_open = !self.detail_ui.switcher_open;
            }
            Msg::SelectComponent(idx) => {
                if let Some(doc) = crate::catalog::COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                }
            }
            Msg::SidebarSection(idx) => {
                if let Some(open) = self.sidebar_sections_open.get_mut(idx) {
                    *open = !*open;
                }
            }
            Msg::TocSection(idx) => {
                let entries = self.current_toc_entries();
                if let Some(&(_, anchor)) = entries.get(idx) {
                    self.pending_toc_anchor
                        .set(Some((self.current_main_scroll_id(), anchor)));
                }
            }
            Msg::Palette(item) => {
                self.run_palette_item(item);
                self.palette_open = false;
            }
            // Component pages still handle their actions by the numeric id
            // each message stands for; their handlers move later in step 5.
            Msg::Preview(preview) => self.handle_action(preview.action_id()),
            Msg::Demo(demo) => self.handle_action(demo.action_id()),
            Msg::Page(page) => self.handle_action(page.action_id()),
            Msg::Block(block) => self.handle_action(block.action_id()),
        }
    }

    /// Switches between dark and light, keeping the current preset family.
    fn toggle_theme_mode(&mut self) {
        self.theme_studio.mode = self.theme_studio.mode.toggle();
        self.preset = if self.theme_studio.mode.is_dark() {
            crate::ThemePreset::Dark
        } else {
            crate::ThemePreset::Light
        };
        self.rebuild_theme();
    }
}
