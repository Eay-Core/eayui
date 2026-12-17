//! Ready-to-use UI template blocks (`/blocks`) mirroring `ui.shadcn.com/blocks`:
//! Dashboard, Collapsible Sidebar, Split-Screen Auth & 2FA, AI Chat Workspace,
//! Multi-Tab Settings, Sprint Kanban, SaaS Pricing, Calendar Scheduler, and Footer.

mod auth_settings;
mod chrome;
mod commerce_booking;
mod dashboard;
mod devtools_blocks;
mod dock_workspace;
mod finance_ops_blocks;
mod footer;
mod glass_block;
mod glass_tuning;
mod glass_widgets;
mod glass_windows;
mod handlers;
mod mobile_priority;
mod mobile_views;
mod settings;
mod sidebar_block;
mod snippets;
mod snippets_builder;
mod state;
mod studio_blocks;
mod workspace_kanban;

pub(crate) use glass_tuning::{Tune, tuning_card_body};
pub(crate) use state::BlocksState;

use crate::previews::ACT_CHARTS_TOGGLE_TOOLTIPS;
use crate::{ACT_NAV_CHARTS, ACT_NAV_COMPONENTS, DocsApp, SCROLL_MAIN};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Separator, Switch,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_no_wrap};
use state::ACT_BLOCKS_CAT_BASE;

const BLOCK_CATEGORIES: [(&str, &str); 11] = [
    ("Featured", "20"),
    ("Liquid Glass", "1"),
    ("Dashboard", "1"),
    ("Sidebar", "1"),
    ("Authentication", "1"),
    ("Workspace", "4"),
    ("DevTools", "2"),
    ("Media Studio", "1"),
    ("Finance & Ops", "2"),
    ("Commerce", "3"),
    ("Mobile & Views", "4"),
];

impl DocsApp {
    /// Renders the `/blocks` showcase gallery with category filtering, Preview/Code toggles,
    /// spring-animated Desktop/Tablet/Mobile viewport reflow, and 9 deeply interactive blocks.
    pub(crate) fn render_blocks_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vw = arena.viewport_width;
        let page_px = if arena.is_compact() {
            t.space.md
        } else {
            t.space.xl
        };
        let content_w = (vw - page_px * 2.0).clamp(320.0, 1240.0);
        let max_preview_w = (content_w - 34.0).max(300.0);

        // --- Centered shadcn-style Hero ---
        let hero = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .py(t.space.md)
            .children([
                Badge::new("20 Interactive Pure-Rust Blocks")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                text_bold(arena, "Building Blocks for Native & Web", c.text, 34.0),
                div()
                    .max_w(700.0)
                    .child(text(
                        arena,
                        "Clean, composable, GPU-accelerated application templates powered by all 141 eayui components. Test every block live across Desktop, Tablet, and Mobile viewports, then copy the Rust code straight into your app.",
                        c.text_muted,
                        t.type_scale.body,
                    ))
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .justify_center()
                    .gap(t.space.sm)
                    .py(4.0)
                    .children([
                        Button::new("Browse 141 Components")
                            .leading_icon(IconKind::Grid)
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(ACT_NAV_COMPONENTS)
                            .build(arena, t),
                        Button::new("Explore Charts")
                            .leading_icon(IconKind::Sparkles)
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(ACT_NAV_CHARTS)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        // --- Responsive Category Filter Bar + Global Chart Tooltips Toggle ---
        let active_cat = self.blocks.active_category % BLOCK_CATEGORIES.len();
        let cat_pills: Vec<NodeId> = BLOCK_CATEGORIES
            .iter()
            .enumerate()
            .map(|(i, &(lbl, count))| {
                let is_active = i == active_cat;
                let txt_raw = text_medium(
                    arena,
                    lbl,
                    if is_active { c.text } else { c.text_muted },
                    t.type_scale.small,
                );
                let txt = text_no_wrap(arena, txt_raw);
                let cnt_raw = text(arena, count, c.text_muted, 10.5);
                let cnt = text_no_wrap(arena, cnt_raw);
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .gap(6.0)
                    .px(12.0)
                    .py(6.0)
                    .rounded(t.radius.full)
                    .bg(if is_active { c.elevated } else { c.canvas })
                    .border(
                        if is_active { 1.0 } else { 0.0 },
                        if is_active { c.border_strong } else { c.canvas },
                    )
                    .hover_bg(c.hover)
                    .on_click(ACT_BLOCKS_CAT_BASE + i as u64)
                    .children([txt, cnt])
                    .build(arena)
            })
            .collect();

        let tooltip_switch = Switch::new(
            if self.preview.charts.tooltips_enabled {
                "Chart Tooltips: On"
            } else {
                "Chart Tooltips: Off"
            },
            self.preview.charts.tooltips_enabled,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_CHARTS_TOGGLE_TOOLTIPS)
        .build(arena, t);

        let filter_bar = div()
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
                    .gap(4.0)
                    .children(cat_pills)
                    .build(arena),
                tooltip_switch,
            ])
            .build(arena);

        // --- Filtered Block List ---
        let mut block_nodes: Vec<NodeId> = Vec::new();
        let mut order = 0usize;

        let mut push_block =
            |arena: &mut UiArena, builder: fn(&Self, &mut UiArena, f32, usize) -> NodeId| {
                let node = builder(self, arena, max_preview_w, order);
                block_nodes.push(node);
                order += 1;
            };

        match active_cat {
            1 => {
                push_block(arena, Self::render_block_glass_01);
            }
            2 => {
                push_block(arena, Self::render_block_dashboard_01);
            }
            3 => {
                push_block(arena, Self::render_block_sidebar_07);
            }
            4 => {
                push_block(arena, Self::render_block_login_04);
            }
            5 => {
                push_block(arena, Self::render_block_chat_01);
                push_block(arena, Self::render_block_settings_01);
                push_block(arena, Self::render_block_kanban_01);
                push_block(arena, Self::render_block_dock_01);
            }
            6 => {
                push_block(arena, Self::render_block_ide_01);
                push_block(arena, Self::render_block_workflow_01);
            }
            7 => {
                push_block(arena, Self::render_block_studio_01);
            }
            8 => {
                push_block(arena, Self::render_block_checkout_01);
                push_block(arena, Self::render_block_data_ops_01);
            }
            9 => {
                push_block(arena, Self::render_block_pricing_01);
                push_block(arena, Self::render_block_booking_01);
                push_block(arena, Self::render_block_footer_01);
            }
            10 => {
                push_block(arena, Self::render_block_media_feed_01);
                push_block(arena, Self::render_block_inbox_01);
                push_block(arena, Self::render_block_onboarding_01);
                push_block(arena, Self::render_block_priority_01);
            }
            _ => {
                push_block(arena, Self::render_block_dashboard_01);
                push_block(arena, Self::render_block_glass_01);
                push_block(arena, Self::render_block_sidebar_07);
                push_block(arena, Self::render_block_login_04);
                push_block(arena, Self::render_block_chat_01);
                push_block(arena, Self::render_block_settings_01);
                push_block(arena, Self::render_block_kanban_01);
                push_block(arena, Self::render_block_dock_01);
                push_block(arena, Self::render_block_ide_01);
                push_block(arena, Self::render_block_workflow_01);
                push_block(arena, Self::render_block_studio_01);
                push_block(arena, Self::render_block_checkout_01);
                push_block(arena, Self::render_block_data_ops_01);
                push_block(arena, Self::render_block_pricing_01);
                push_block(arena, Self::render_block_booking_01);
                push_block(arena, Self::render_block_footer_01);
                push_block(arena, Self::render_block_media_feed_01);
                push_block(arena, Self::render_block_inbox_01);
                push_block(arena, Self::render_block_onboarding_01);
                push_block(arena, Self::render_block_priority_01);
            }
        }

        let mut page_items = vec![hero, Separator::horizontal().build(arena, t), filter_bar];
        page_items.extend(block_nodes);

        let container = div()
            .col()
            .w_full()
            .max_w(1240.0)
            .gap(t.space.lg)
            .px(page_px)
            .py(t.space.lg)
            .children(page_items)
            .build(arena);

        let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .pt(self.glass_top())
            .scroll_y(SCROLL_MAIN + 102)
            .child(container)
            .build(arena)
    }
}
