//! Block 12 (`priority-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, flag, list, pick, put_list, set, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, BadgeTone, Button, ButtonSize, ButtonVariant, ExpansionTile,
    IconKind, NavRailDestination, NavigationRail, ReorderableItem, ReorderableListView, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Block 12 (`priority-01`): NavigationRail + ReorderableListView + ExpansionTile sprint queue.
    pub(crate) fn render_block_priority_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let view = pick(arena, 12, 0, 3, 0);
        let extended = flag(arena, 12, 1, false);
        // The tasks from first to last, counted from 1.
        let mut order_of = list(arena, 12, 2..6, 4, &[1, 2, 3, 4]);
        // A click names the gap it moves a task over: 1 is between the first two.
        if let Some(gap) = asked(arena, 12, 6, 5).filter(|gap| (1..4).contains(gap)) {
            order_of.swap(gap - 1, gap);
            put_list(arena, 12, 2..6, &order_of);
        }
        let ranked: Vec<usize> = order_of.iter().map(|task| task - 1).collect();
        let c = &t.colors;
        let pw = self.block_preview_width(arena, 12, max_w);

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
        for (vis_idx, &task_id) in ranked.iter().enumerate() {
            let (title, sub, tag) = tasks[task_id];
            let tile = ui!(arena, t =>
                Container(
                    w_full,
                    layout_key: 0xB12_0100 + task_id as u64,
                    child: ExpansionTile(
                        600 + task_id as u64,
                        title,
                        flag(arena, 12, 7 + task_id as u64, task_id == 0),
                        toggle(12, 7 + (task_id as u64) as usize as u64),
                        Text(
                            format!(
                                "Rank #{} in sprint queue — click arrows to reprioritize.",
                                vis_idx + 1
                            ),
                            color: c.text_secondary,
                            size: t.type_scale.caption,
                        ),
                        subtitle: sub,
                        badge: (tag, BadgeTone::Accent),
                        bordered: false,
                    ),
                )
            );

            reord_items.push(
                ReorderableItem::new(task_id as u64, tile).with_step_actions(
                    ask(12, 6, (vis_idx as u64) as usize),
                    ask(12, 6, (vis_idx as u64) as usize + 1),
                ),
            );
        }
        let body = ui!(arena, t =>
            Row(
                w_full,
                items_start,
                gap: 12.0,
                children: [
                    NavigationRail(
                        [
                            NavRailDestination::new("Queue", IconKind::Grid, set(12, 0, 0))
                                .badge("4"),
                            NavRailDestination::new("Active", IconKind::Sparkles, set(12, 0, 1)),
                            NavRailDestination::new("Shipped", IconKind::Check, set(12, 0, 2)),
                        ],
                        view,
                        id: 0x5052_494F_0001,
                        extended: extended && pw >= 560.0,
                        leading: Button(
                            if extended { "<" } else { ">" },
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Xs,
                            on_click: toggle(12, 1),
                        ),
                        height: 280.0,
                    ),
                    AnimatedSwitcher(
                        0xB12_0001,
                        view as u64,
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            child: ReorderableListView(
                                reord_items,
                                show_handles: true,
                                show_step_buttons: true,
                            ),
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                ],
            )
        );
        self.block_frame(
            arena,
            BlockMeta {
                index: 12,
                slug: "priority-01",
                title: "Priority Sprint Queue",
            },
            order,
            pw,
            max_w,
            body,
        )
    }
}
