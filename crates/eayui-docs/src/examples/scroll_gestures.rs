use crate::DocsApp;
use crate::previews::*;
use eayui_components::{
    Badge, BadgeTone, DismissAction, DismissDirection, Dismissible, Icon, IconKind,
    RefreshIndicator, RefreshState, ReorderableItem, ReorderableListView, SliverAppBar,
    SliverAppBarMode, compute_pull_progress, evaluate_dismiss_swipe, reorder_slice,
    target_index_from_ratio, ui,
};
use eayui_core::{ActionId, NodeId, UiArena};

impl DocsApp {
    /// Handles click actions for `ReorderableListView`, `SliverAppBar`, `Dismissible`, and `RefreshIndicator`.
    pub(crate) fn handle_scroll_gestures_actions(&mut self, action_id: ActionId) -> bool {
        let sg = &mut self.preview.scroll_gestures;
        match action_id {
            id if (ACT_SG_REORDER_UP_BASE..ACT_SG_REORDER_UP_BASE + 5).contains(&id) => {
                let task_id = (id - ACT_SG_REORDER_UP_BASE) as usize;
                if let Some(pos) = sg.reorder_order.iter().position(|&x| x == task_id)
                    && pos > 0
                {
                    reorder_slice(&mut sg.reorder_order, pos, pos - 1);
                }
            }
            id if (ACT_SG_REORDER_DOWN_BASE..ACT_SG_REORDER_DOWN_BASE + 5).contains(&id) => {
                let task_id = (id - ACT_SG_REORDER_DOWN_BASE) as usize;
                if let Some(pos) = sg.reorder_order.iter().position(|&x| x == task_id)
                    && pos + 1 < sg.reorder_order.len()
                {
                    reorder_slice(&mut sg.reorder_order, pos, pos + 1);
                }
            }
            ACT_SG_REORDER_RESET => {
                sg.reorder_order = [0, 1, 2, 3, 4];
                sg.reorder_drag_id = None;
                sg.reorder_drag_visual = None;
            }
            ACT_SG_REORDER_HANDLES => {
                sg.reorder_show_handles = !sg.reorder_show_handles;
            }
            id if (ACT_SG_SLIVER_MODE_BASE..ACT_SG_SLIVER_MODE_BASE + 3).contains(&id) => {
                sg.sliver_mode = match id - ACT_SG_SLIVER_MODE_BASE {
                    1 => SliverAppBarMode::Floating,
                    2 => SliverAppBarMode::Stretch,
                    _ => SliverAppBarMode::Pinned,
                };
            }
            id if (ACT_SG_SLIVER_SNAP_BASE..ACT_SG_SLIVER_SNAP_BASE + 4).contains(&id) => {
                sg.sliver_snap_idx = (id - ACT_SG_SLIVER_SNAP_BASE) as usize;
            }
            id if (ACT_SG_VIRTUAL_ROW_BASE
                ..ACT_SG_VIRTUAL_ROW_BASE + VIRTUAL_PREVIEW_ROWS as u64)
                .contains(&id) =>
            {
                sg.virtual_selected = Some((id - ACT_SG_VIRTUAL_ROW_BASE) as usize);
            }
            id if (ACT_SG_VIRTUAL_JUMP_BASE..ACT_SG_VIRTUAL_JUMP_BASE + 3).contains(&id) => {
                let row = VIRTUAL_JUMPS[(id - ACT_SG_VIRTUAL_JUMP_BASE) as usize];
                sg.virtual_selected = Some(row);
                sg.virtual_jump.set(Some(row));
            }
            ACT_SG_VIRTUAL_CLEAR => sg.virtual_selected = None,
            ACT_SG_SLIVER_BANNER => {
                sg.sliver_banner = !sg.sliver_banner;
            }
            id if (ACT_SG_DISMISS_ARCHIVE_BASE..ACT_SG_DISMISS_ARCHIVE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_SG_DISMISS_ARCHIVE_BASE) as usize;
                sg.dismiss_removed[idx] = Some(DismissDirection::StartToEnd);
                sg.dismiss_offsets[idx] = 0.0;
                sg.dismiss_last_event = format!("Archived row #{} (StartToEnd).", idx + 1);
            }
            id if (ACT_SG_DISMISS_DELETE_BASE..ACT_SG_DISMISS_DELETE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_SG_DISMISS_DELETE_BASE) as usize;
                sg.dismiss_removed[idx] = Some(DismissDirection::EndToStart);
                sg.dismiss_offsets[idx] = 0.0;
                sg.dismiss_last_event = format!("Deleted row #{} (EndToStart).", idx + 1);
            }
            ACT_SG_DISMISS_RESTORE => {
                sg.dismiss_removed = [None; 4];
                sg.dismiss_offsets = [0.0; 4];
                sg.dismiss_drag_row = None;
                sg.dismiss_last_event = "Restored all 4 inbox rows.".to_string();
            }
            id if (ACT_SG_DISMISS_DIR_BASE..ACT_SG_DISMISS_DIR_BASE + 3).contains(&id) => {
                sg.dismiss_dir = match id - ACT_SG_DISMISS_DIR_BASE {
                    1 => DismissDirection::StartToEnd,
                    2 => DismissDirection::EndToStart,
                    _ => DismissDirection::Horizontal,
                };
                sg.dismiss_offsets = [0.0; 4];
            }
            ACT_SG_REFRESH_TRIGGER => {
                sg.refresh_state = RefreshState::Refreshing;
                sg.refresh_pull_progress = 1.0;
            }
            ACT_SG_REFRESH_FINISH => {
                sg.refresh_count = sg.refresh_count.saturating_add(1);
                sg.refresh_state = RefreshState::Done;
                sg.refresh_pull_progress = 0.0;
            }
            ACT_SG_REFRESH_IDLE => {
                sg.refresh_state = RefreshState::Idle;
                sg.refresh_pull_progress = 0.0;
            }
            ACT_SG_REFRESH_RESET => {
                sg.refresh_state = RefreshState::Idle;
                sg.refresh_count = 1;
                sg.refresh_pull_progress = 0.0;
            }
            _ => return false,
        }
        true
    }

    /// Handles live vertical & horizontal pointer drag gestures for scroll/gesture previews.
    pub(crate) fn handle_scroll_gestures_drag(
        &mut self,
        action_id: ActionId,
        ratio_x: f32,
        ratio_y: f32,
    ) -> bool {
        let sg = &mut self.preview.scroll_gestures;
        match action_id {
            ACT_SG_REORDER_DRAG => {
                let len = sg.reorder_order.len();
                let target = target_index_from_ratio(ratio_y, len);
                if sg.reorder_drag_id.is_none() {
                    sg.reorder_drag_id = Some(sg.reorder_order[target]);
                    sg.reorder_drag_visual = Some(target);
                    return true;
                }
                let drag_id = sg.reorder_drag_id.unwrap_or(0);
                if let Some(from) = sg.reorder_order.iter().position(|&x| x == drag_id)
                    && from != target
                {
                    reorder_slice(&mut sg.reorder_order, from, target);
                }
                sg.reorder_drag_visual = Some(target);
                true
            }
            id if (ACT_SG_DISMISS_DRAG_BASE..ACT_SG_DISMISS_DRAG_BASE + 4).contains(&id) => {
                let idx = (id - ACT_SG_DISMISS_DRAG_BASE) as usize;
                if sg.dismiss_drag_row != Some(idx) {
                    sg.dismiss_drag_row = Some(idx);
                    sg.dismiss_drag_start_rx = ratio_x;
                    return true;
                }
                let delta = (ratio_x - sg.dismiss_drag_start_rx) * 1.9;
                sg.dismiss_offsets[idx] = match sg.dismiss_dir {
                    DismissDirection::Horizontal => delta.clamp(-1.0, 1.0),
                    DismissDirection::StartToEnd => delta.clamp(0.0, 1.0),
                    DismissDirection::EndToStart => delta.clamp(-1.0, 0.0),
                };
                true
            }
            ACT_SG_REFRESH_PULL_DRAG => {
                let progress = compute_pull_progress(ratio_y, 0.72);
                sg.refresh_pull_progress = progress;
                sg.refresh_state = RefreshState::Pulling(progress);
                true
            }
            _ => false,
        }
    }

    /// Completes drag gestures, committing thresholded swipes/pulls or springing back cleanly.
    pub(crate) fn handle_scroll_gestures_drag_end(&mut self, action_id: ActionId) -> bool {
        let sg = &mut self.preview.scroll_gestures;
        match action_id {
            ACT_SG_REORDER_DRAG => {
                sg.reorder_drag_id = None;
                sg.reorder_drag_visual = None;
                true
            }
            id if (ACT_SG_DISMISS_DRAG_BASE..ACT_SG_DISMISS_DRAG_BASE + 4).contains(&id) => {
                let idx = (id - ACT_SG_DISMISS_DRAG_BASE) as usize;
                let off = sg.dismiss_offsets[idx];
                if let Some(dir) = evaluate_dismiss_swipe(off, 0.35, sg.dismiss_dir) {
                    sg.dismiss_removed[idx] = Some(dir);
                    sg.dismiss_last_event = match dir {
                        DismissDirection::StartToEnd => {
                            format!("Swiped right — archived row #{}.", idx + 1)
                        }
                        _ => format!("Swiped left — deleted row #{}.", idx + 1),
                    };
                }
                sg.dismiss_offsets[idx] = 0.0;
                sg.dismiss_drag_row = None;
                true
            }
            ACT_SG_REFRESH_PULL_DRAG => {
                if sg.refresh_pull_progress >= 0.75 {
                    sg.refresh_state = RefreshState::Refreshing;
                } else {
                    sg.refresh_state = RefreshState::Idle;
                }
                sg.refresh_pull_progress = 0.0;
                true
            }
            _ => false,
        }
    }

    pub(super) fn examples_reorderable_list_view(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let queue_items: Vec<ReorderableItem> = [
            ("1. Compile Shaders", "12ms"),
            ("2. Layout Taffy Flex", "0.4ms"),
            ("3. Rasterize Glyphs", "1.1ms"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (step, dur))| {
            let row = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text(step, color: c.text, size: t.type_scale.small, weight: Medium),
                        Badge(dur, tone: BadgeTone::Neutral),
                    ],
                )
            );
            ReorderableItem::new(100 + i as u64, row)
        })
        .collect();
        let handle_only = ui!(arena, t =>
            ReorderableListView(
                queue_items,
                show_handles: true,
                show_step_buttons: false,
                width: 420.0,
            )
        );

        let elevated_items: Vec<ReorderableItem> = [
            ("P0 · Fix WebGPU surface resize", BadgeTone::Danger),
            ("P1 · Add spring velocity clamp", BadgeTone::Warning),
            ("P2 · Export theme TOML preset", BadgeTone::Success),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (lbl, tone))| {
            let row = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text(lbl, color: c.text, size: t.type_scale.small, weight: Medium),
                        Badge(if i == 1 { "Dragging" } else { "Queued" }, tone: tone),
                    ],
                )
            );
            ReorderableItem::new(200 + i as u64, row)
        })
        .collect();
        let lifted = ui!(arena, t =>
            ReorderableListView(
                elevated_items,
                dragging_index: Some(1),
                show_step_buttons: false,
                width: 420.0,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Handle-Only Pipeline Queue",
                "Minimal drag-handle rows with step buttons hidden for compact sidebars.",
                handle_only,
            ),
            self.example_frame(
                arena,
                "Active Drag Lift Elevation",
                "Passing dragging_index highlights the lifted row with accent border and GPU spring elevation.",
                lifted,
            ),
        ]
    }

    pub(super) fn examples_sliver_app_bar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let make_rows = |arena: &mut UiArena, prefix: &str| -> Vec<NodeId> {
            (1..=6)
                .map(|i| {
                    ui!(arena, t =>
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            px: 10.0,
                            py: 8.0,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            children: [
                                Text(
                                    format!("{prefix} #{i}"),
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: Medium,
                                ),
                                Text("Ready", color: c.text_muted, size: t.type_scale.caption),
                            ],
                        )
                    )
                })
                .collect()
        };

        let floating_rows = make_rows(arena, "Project Item");
        let floating = ui!(arena, t =>
            SliverAppBar(
                "Workspace Feed",
                SCROLL_SG_SLIVER_EX1,
                floating_rows,
                subtitle: "Floating mode compacts cleanly on scroll.",
                mode: SliverAppBarMode::Floating,
                expanded_height: 120.0,
                collapsed_height: 44.0,
                viewport_height: 220.0,
                width: 420.0,
                accent_banner: false,
                scroll_override: Some(50.0),
            )
        );

        let stretch_rows = make_rows(arena, "Album Track");
        let stretch = ui!(arena, t =>
            SliverAppBar(
                "Featured Collection",
                SCROLL_SG_SLIVER_EX2,
                stretch_rows,
                subtitle: "Stretch mode uses a higher-contrast tinted hero wash.",
                mode: SliverAppBarMode::Stretch,
                expanded_height: 136.0,
                collapsed_height: 46.0,
                viewport_height: 230.0,
                width: 420.0,
                leading: Icon(IconKind::Star, size: 14.0, color: c.accent),
                accent_banner: true,
                scroll_override: Some(0.0),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Floating Mode (Mid-Scroll)",
                "Neutral surface header smoothly transitioning toward its compact toolbar.",
                floating,
            ),
            self.example_frame(
                arena,
                "Stretch Accent Hero",
                "Expanded flexible hero wash with leading icon and subtitle cross-fade.",
                stretch,
            ),
        ]
    }

    pub(super) fn examples_dismissible(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let make_card = |arena: &mut UiArena, title: &str, sub: &str| {
            ui!(arena, t =>
                Column(
                    gap: 2.0,
                    children: [
                        Text(title, color: c.text, size: t.type_scale.small, weight: SemiBold),
                        Text(sub, color: c.text_muted, size: t.type_scale.caption),
                    ],
                )
            )
        };

        let archive_card = make_card(
            arena,
            "Invoice #2049 Paid",
            "Swiped right (+48%) — Archive armed",
        );
        let right_armed = ui!(arena, t =>
            Dismissible(
                501,
                archive_card,
                direction: DismissDirection::StartToEnd,
                offset: 0.48,
                start_background: DismissAction::new("Archive", IconKind::Check, BadgeTone::Success),
                width: 420.0,
                height: 56.0,
            )
        );

        let delete_card = make_card(
            arena,
            "Stale Preview Branch",
            "Swiped left (-52%) — Delete armed",
        );
        let left_armed = ui!(arena, t =>
            Dismissible(
                502,
                delete_card,
                direction: DismissDirection::EndToStart,
                offset: -0.52,
                end_background: DismissAction::new("Delete", IconKind::Close, BadgeTone::Danger),
                width: 420.0,
                height: 56.0,
            )
        );

        let snooze_card = make_card(
            arena,
            "Standup Reminder",
            "Custom Warning & Accent action rails",
        );
        let custom_rail = ui!(arena, t =>
            Dismissible(
                503,
                snooze_card,
                direction: DismissDirection::Horizontal,
                offset: -0.42,
                start_background: DismissAction::new("Pin", IconKind::Star, BadgeTone::Accent),
                end_background: DismissAction::new("Snooze", IconKind::Clock, BadgeTone::Warning),
                width: 420.0,
                height: 56.0,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Start-to-End Archive Rail",
                "Swiping past the 35% threshold illuminates the emerald Archive rail.",
                right_armed,
            ),
            self.example_frame(
                arena,
                "End-to-Start Destructive Rail",
                "Restrict direction to EndToStart for one-way delete confirmations.",
                left_armed,
            ),
            self.example_frame(
                arena,
                "Custom Semantic Action Rails",
                "Pair any IconKind and BadgeTone for Pin, Snooze, or Mute swipe workflows.",
                custom_rail,
            ),
        ]
    }

    pub(super) fn examples_refresh_indicator(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let mini_body = |arena: &mut UiArena, note: &str| {
            ui!(arena, t =>
                Column(
                    w_full,
                    p: 8.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    child: Text(note, color: c.text_muted, size: t.type_scale.caption),
                )
            )
        };

        let b1 = mini_body(arena, "Pull progress meter fills toward 100%");
        let pulling = ui!(arena, t =>
            RefreshIndicator(601, RefreshState::Pulling(0.65), b1, width: 420.0, height: 116.0)
        );

        let b2 = mini_body(arena, "GPU Spinner stays pinned while async work runs");
        let refreshing = ui!(arena, t =>
            RefreshIndicator(
                602,
                RefreshState::Refreshing,
                b2,
                label: "Fetching latest commits...",
                width: 420.0,
                height: 126.0,
            )
        );

        let b3 = mini_body(
            arena,
            "Green confirmation tray settles smoothly back to Idle",
        );
        let done = ui!(arena, t =>
            RefreshIndicator(
                603,
                RefreshState::Done,
                b3,
                label: "Up to date · 0 new items",
                width: 420.0,
                height: 126.0,
                scroll_id: SCROLL_SG_REFRESH_EX,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Pulling Phase (65%)",
                "Visual feedback bar grows smoothly with pull distance before arming.",
                pulling,
            ),
            self.example_frame(
                arena,
                "Active Refreshing Spinner",
                "Animated GPU Spinner with customizable status caption.",
                refreshing,
            ),
            self.example_frame(
                arena,
                "Completed Confirmation State",
                "Semantic success check state shown once sync finishes.",
                done,
            ),
        ]
    }
}
