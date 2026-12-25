//! URL hash routing and in-app navigation for the docs portal.

use crate::catalog::{ComponentId, find_by_id, find_by_slug};
use crate::{DetailTab, DocsApp, Route, blocks, browser_interop, share_url};

impl DocsApp {
    /// Parses a hash fragment like `#/docs/components/button` into a [`Route`].
    #[must_use]
    pub fn parse_hash(hash: &str) -> Route {
        let trimmed = share_url::strip_query(hash)
            .trim_start_matches('#')
            .trim_matches('/');
        match trimmed {
            "" => Route::Home,
            "docs" => Route::Docs,
            "docs/components" => Route::ComponentsIndex,
            "blocks" => Route::Blocks,
            "charts" => Route::Charts,
            "icons" => Route::Icons,
            "typeset" | "docs/typeset" => Route::Typeset,
            "motion" => Route::Motion,
            "themes" => Route::Themes,
            "benchmarks" => Route::Benchmarks,
            "ai" => Route::Ai,
            "changelog" | "releases" => Route::Changelog,
            "skills" | "skill" | "docs/skills" => Route::Skills,
            _ => {
                if let Some(slug) = trimmed.strip_prefix("blocks/")
                    && blocks::catalog::find_block_by_slug(slug).is_some()
                {
                    return Route::Blocks;
                }
                if let Some(slug) = trimmed.strip_prefix("docs/components/") {
                    if slug == "field" {
                        return Route::ComponentDetail(ComponentId::FormField);
                    }
                    if let Some(doc) = find_by_slug(slug) {
                        return Route::ComponentDetail(doc.id);
                    }
                }
                Route::Home
            }
        }
    }

    /// Formats the current route as a URL hash fragment.
    #[must_use]
    pub fn route_hash(&self) -> String {
        match self.route {
            Route::Home => "#/".to_string(),
            Route::Docs => "#/docs".to_string(),
            Route::ComponentsIndex => "#/docs/components".to_string(),
            Route::ComponentDetail(id) => format!("#/docs/components/{}", find_by_id(id).slug),
            Route::Blocks => self
                .blocks
                .selected_block
                .and_then(blocks::catalog::find_block_by_index)
                .map_or_else(
                    || "#/blocks".to_string(),
                    |b| format!("#/blocks/{}", b.slug),
                ),
            Route::Charts => "#/charts".to_string(),
            Route::Icons => "#/icons".to_string(),
            Route::Typeset => "#/typeset".to_string(),
            Route::Motion => "#/motion".to_string(),
            Route::Themes => "#/themes".to_string(),
            Route::Benchmarks => "#/benchmarks".to_string(),
            Route::Ai => "#/ai".to_string(),
            Route::Changelog => "#/changelog".to_string(),
            Route::Skills => "#/skills".to_string(),
        }
    }

    pub(crate) fn sync_browser_hash(&self) {
        browser_interop::push_browser_hash(&self.route_hash());
    }

    pub(crate) fn navigate_to(&mut self, route: Route) {
        self.navigate_internal(route, true);
    }

    /// A number for the open page, different for each row of the components sidebar.
    pub(crate) fn sidebar_page(&self) -> u32 {
        match self.route {
            Route::Home => 1,
            Route::Docs => 2,
            Route::ComponentsIndex => 3,
            Route::Typeset => 4,
            Route::Motion => 5,
            Route::Themes => 6,
            Route::Benchmarks => 7,
            Route::Skills => 8,
            Route::Changelog => 9,
            // These have a sidebar of their own.
            Route::Blocks | Route::Charts | Route::Icons => 0,
            Route::Ai => 100 + self.ai_pattern as u32,
            Route::ComponentDetail(id) => 1000 + id as u32,
        }
    }

    pub(crate) fn navigate_from_external_hash(&mut self, route: Route) {
        self.navigate_internal(route, false);
    }

    fn navigate_internal(&mut self, route: Route, push_hash: bool) {
        self.route = route;
        // The row of the new page must be there to be seen.
        let section = match route {
            Route::ComponentDetail(id) => 1 + find_by_id(id).category as usize,
            _ => 0,
        };
        self.sidebar_sections_open[section] = true;
        self.nav.menu_open = false;
        self.nav.glass_popover_open = false;
        self.detail_tab = DetailTab::Preview;
        self.code_copied = false;
        self.skill_copied = false;
        self.changelog.copied_key = None;
        self.skills.copied_key = None;
        self.starter_gen.copied_kind = None;
        self.focused_field = None;
        self.preview.md_editor_focused = false;
        self.preview.app_chrome.tag_focused = false;
        self.preview.select_open = false;
        self.preview.avatar_popup_open = false;
        self.preview.avatar_dropdown_open = false;
        self.preview.table_cols_menu_open = false;
        self.preview.dialog_demo_open = false;
        self.preview.shadcn_drawer_open = false;
        self.preview.shadcn_drawer_nested_open = false;
        self.preview.ig_item.ig_focused_slot = None;
        self.preview.ig_item.ig_mode_open = false;
        self.preview.ig_item.ig_dropdown_open = false;
        self.preview.ig_item.item_dropdown_open = false;
        self.close_qpn_overlays();
        self.close_ft_overlays();
        self.close_all_comboboxes();
        if push_hash {
            self.sync_browser_hash();
        }
    }
}
