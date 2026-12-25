//! "On this page" links of the docs portal: the right-hand sidebar, and a folding row for
//! windows too narrow for it.

use crate::chrome_sidebar::PANEL_INSET;
use crate::{DocsApp, Msg, Nav};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, CursorStyle, NodeId, UiArena, auto_toggle_action, div, text,
    text_medium, text_mono, text_semibold,
};

const MENU_KEY: u64 = 0x544F_434D_454E_5500;

impl DocsApp {
    pub(crate) fn render_right_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "On This Page", c.text, t.type_scale.caption);
        let mut links = vec![div().row().w_full().py(4.0).px(6.0).child(hdr).build(arena)];
        links.extend(self.toc_links(arena));

        // Feature highlight card in right rail
        let promo_title = text_semibold(arena, "Pure Rust GPU UI", c.text, t.type_scale.small);
        let promo_desc = text(
            arena,
            "Zero WebView. 120 FPS instanced SDF rendering across macOS, Windows, Linux & WASM.",
            c.text_muted,
            t.type_scale.caption,
        );
        let promo_cta = Button::new("Explore Themes")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(Msg::Nav(Nav::Themes))
            .build(arena, t);
        let promo_card = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([promo_title, promo_desc, promo_cta])
            .build(arena);

        let toc_col = crate::chrome_sidebar::floating_panel(arena, t, self.nav.glass)
            .p(t.space.sm)
            .gap(2.0)
            .children(links)
            .build(arena);

        div()
            .col()
            .w(220.0)
            .min_w(220.0)
            .max_w(220.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .clip()
            .pr(PANEL_INSET)
            .pl(t.space.sm)
            .py(PANEL_INSET)
            .pt(PANEL_INSET + self.glass_top())
            .gap(PANEL_INSET)
            .children([toc_col, promo_card])
            .build(arena)
    }

    /// A row that unfolds into the links of this page.
    pub(crate) fn render_toc_menu(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let open = arena.auto_bool(MENU_KEY, false);
        let count = self.current_toc_entries().len();
        let chevron = Icon::new(if open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        })
        .size(14.0)
        .color(c.text_muted)
        .build(arena, t);
        let kids = [
            chevron,
            text_medium(arena, "On this page", c.text, t.type_scale.small),
            text_mono(arena, count.to_string(), c.text_muted, t.type_scale.caption),
        ];
        let row = div()
            .row()
            .w_full()
            .h(44.0)
            .items_center()
            .gap(8.0)
            .px(14.0)
            .rounded(t.radius.lg)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(Action::from_id(auto_toggle_action(MENU_KEY)))
            .accessible(Accessible::new(AccessRole::Button, "On this page").expanded(open))
            .children(kids)
            .build(arena);
        let links = arena.collapsible_box(MENU_KEY, open, |arena| {
            let links = self.toc_links(arena);
            div()
                .col()
                .w_full()
                .gap(2.0)
                .px(6.0)
                .pb(6.0)
                .children(links)
                .build(arena)
        });
        div()
            .col()
            .w_full()
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .child(row)
            .children(links)
            .build(arena)
    }

    /// One link per section, with the one in view marked.
    fn toc_links(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let entries = self.current_toc_entries();
        let keys: Vec<u64> = entries.iter().map(|&(_, k)| k).collect();
        let active_idx = arena.active_anchor(self.current_main_scroll_id(), &keys);

        let mut links = Vec::with_capacity(entries.len());

        for (idx, &(label, _)) in entries.iter().enumerate() {
            let is_active = idx == active_idx;
            let txt = if is_active {
                text_medium(arena, label, c.text, t.type_scale.caption)
            } else {
                text(arena, label, c.text_muted, t.type_scale.caption)
            };
            let mut item = div()
                .row()
                .w_full()
                .items_center()
                .px(10.0)
                .py(6.0)
                .rounded(t.radius.md)
                .hover_bg(c.elevated)
                .on_click(Msg::TocSection(idx))
                .accessible(Accessible::new(AccessRole::Link, label).current(is_active))
                .child(txt);
            if is_active {
                item = item.bg(c.elevated).border(1.0, c.border);
            }
            links.push(item.build(arena));
        }
        links
    }
}
