//! Block 12 (`priority-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, BadgeTone, Button, ButtonSize, ButtonVariant, ExpansionTile,
    IconKind, NavRailDestination, NavigationRail, ReorderableItem, ReorderableListView,
};
use eayui_core::{NodeId, UiArena, div, text};

const PRIO_CODE: &str = "div().row().children([\n    NavigationRail::new(dests, sel).extended(ext).build(arena, theme),\n    ReorderableListView::new(sprint_items).build(arena, theme),\n]).build(arena)";

impl DocsApp {
    /// Block 12 (`priority-01`): NavigationRail + ReorderableListView + ExpansionTile sprint queue.
    pub(crate) fn render_block_priority_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 12, max_w);

        let rail = NavigationRail::new(
            [
                NavRailDestination::new(
                    "Queue",
                    IconKind::Grid,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrioRailBase(0),
                    )),
                )
                .badge("4"),
                NavRailDestination::new(
                    "Active",
                    IconKind::Sparkles,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrioRailBase(1),
                    )),
                ),
                NavRailDestination::new(
                    "Shipped",
                    IconKind::Check,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrioRailBase(2),
                    )),
                ),
            ],
            self.blocks.prio_rail_sel,
        )
        .id(0x5052_494F_0001)
        .extended(self.blocks.prio_rail_ext && pw >= 560.0)
        .leading(
            Button::new(if self.blocks.prio_rail_ext { "<" } else { ">" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::block_msg::ExplorerBlockMsg::BlocksPrioRailExt,
                ))
                .build(arena, t),
        )
        .height(280.0)
        .build(arena, t);

        let tasks = [
            (
                "P0 · Instanced SDF Shadows",
                "0.14 ms budget · Shader crate",
                "GPU",
            ),
            (
                "P1 · 100 Component Catalog",
                "All previews + variants verified",
                "Docs",
            ),
            (
                "P2 · Live Props Playground",
                "Auto-generated Rust builder code",
                "DX",
            ),
            (
                "P3 · Keyboard Focus Rings",
                "Tab, Esc, and Arrow key parity",
                "A11y",
            ),
        ];

        let mut reord_items = Vec::with_capacity(4);
        for (vis_idx, &task_id) in self.blocks.prio_order.iter().enumerate() {
            let (title, sub, tag) = tasks[task_id];
            let body = text(
                arena,
                format!(
                    "Rank #{} in sprint queue — click arrows to reprioritize.",
                    vis_idx + 1
                ),
                c.text_secondary,
                t.type_scale.caption,
            );
            let tile_raw = ExpansionTile::new(
                600 + task_id as u64,
                title,
                self.blocks.prio_expanded[task_id],
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksPrioExpBase(
                        (task_id as u64) as usize,
                    ),
                )),
                body,
            )
            .subtitle(sub)
            .badge(tag, BadgeTone::Accent)
            .bordered(false)
            .build(arena, t);
            let tile = div()
                .w_full()
                .layout_key(0xB12_0100 + task_id as u64)
                .child(tile_raw)
                .build(arena);

            reord_items.push(
                ReorderableItem::new(task_id as u64, tile).with_step_actions(
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrioUpBase(
                            (vis_idx as u64) as usize,
                        ),
                    )),
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksPrioDownBase(
                            (vis_idx as u64) as usize,
                        ),
                    )),
                ),
            );
        }

        let list = ReorderableListView::new(reord_items)
            .show_handles(true)
            .show_step_buttons(true)
            .build(arena, t);
        let queue_raw = div().col().grow(1.0).min_w(0.0).child(list).build(arena);
        let queue_col =
            AnimatedSwitcher::new(0xB12_0001, self.blocks.prio_rail_sel as u64, queue_raw)
                .preset(AnimatePreset::SlideUp)
                .distance(8.0)
                .motion(t.motion)
                .build(arena);
        let body = div()
            .row()
            .w_full()
            .items_start()
            .gap(12.0)
            .children([rail, queue_col])
            .build(arena);
        self.block_frame(
            arena,
            BlockMeta {
                index: 12,
                slug: "priority-01",
                title: "Priority Sprint Queue",
                description: "Adaptive NavigationRail + ReorderableListView + collapsible ExpansionTiles.",
                code: PRIO_CODE,
            },
            order,
            pw,
            max_w,
            body,
        )
    }
}
