use crate::DocsApp;
use crate::previews::*;
use eayui_components::{DrawerSwipeDirection, SortDirection};
use eayui_core::ActionId;

const PAYMENT_STATUSES: [&str; 8] = [
    "Success",
    "Success",
    "Processing",
    "Success",
    "Failed",
    "Success",
    "Pending",
    "Success",
];

impl DocsApp {
    /// Returns the row IDs currently displayed in the main interactive `DataTable` preview.
    fn visible_main_table_row_ids(&self) -> Vec<usize> {
        let filter_needle: Option<&str> = match self.preview.table_filter_idx {
            1 => Some("Success"),
            2 => Some("Pending"),
            3 => Some("Failed"),
            _ => None,
        };
        let mut ids: Vec<usize> = self
            .preview
            .table_row_order
            .iter()
            .copied()
            .filter(|&row_id| {
                filter_needle
                    .map(|needle| {
                        PAYMENT_STATUSES
                            .get(row_id)
                            .copied()
                            .unwrap_or("")
                            .eq_ignore_ascii_case(needle)
                    })
                    .unwrap_or(true)
            })
            .collect();

        if self.preview.table_sticky_mode == 0 {
            let page_sz = self.preview.table_page_size.max(1);
            let total = ids.len();
            let total_pages = total.div_ceil(page_sz).max(1);
            let page = self.preview.table_page.clamp(1, total_pages);
            let start = (page - 1) * page_sz;
            let end = (start + page_sz).min(total);
            ids = ids[start..end].to_vec();
        }
        ids
    }

    /// Handles vertical row drag and horizontal column drag inside `DataTable` instances.
    pub(crate) fn handle_table_drag(
        &mut self,
        action_id: ActionId,
        ratio_x: f32,
        ratio_y: f32,
    ) -> bool {
        match action_id {
            ACT_PREVIEW_TABLE_ROW_DRAG | ACT_PREVIEW_TABLE_EX_ROW_DRAG => {
                let visible_ids: Vec<usize> = if action_id == ACT_PREVIEW_TABLE_EX_ROW_DRAG {
                    self.preview.table_row_order[..6].to_vec()
                } else {
                    self.visible_main_table_row_ids()
                };
                let count = visible_ids.len();
                if count <= 1 {
                    return true;
                }
                let target_visual = ((ratio_y.clamp(0.0, 0.9999)) * count as f32)
                    .floor()
                    .clamp(0.0, (count - 1) as f32) as usize;

                if self.preview.table_drag_row.is_none() {
                    self.preview.table_sort_enabled = false;
                    self.preview.table_drag_row = Some(visible_ids[target_visual]);
                    self.preview.table_drag_row_visual = Some(target_visual);
                    return true;
                }

                let drag_row_id = self.preview.table_drag_row.unwrap_or(visible_ids[0]);
                let target_row_id = visible_ids[target_visual];
                if drag_row_id != target_row_id
                    && let (Some(from_pos), Some(to_pos)) = (
                        self.preview
                            .table_row_order
                            .iter()
                            .position(|&r| r == drag_row_id),
                        self.preview
                            .table_row_order
                            .iter()
                            .position(|&r| r == target_row_id),
                    )
                {
                    let mut order = self.preview.table_row_order.to_vec();
                    let moved = order.remove(from_pos);
                    order.insert(to_pos, moved);
                    for (slot, val) in self.preview.table_row_order.iter_mut().zip(order) {
                        *slot = val;
                    }
                }
                self.preview.table_drag_row_visual = Some(target_visual);
                true
            }
            ACT_PREVIEW_TABLE_COL_DRAG | ACT_PREVIEW_TABLE_EX_COL_DRAG => {
                let visible_cols: Vec<usize> = if action_id == ACT_PREVIEW_TABLE_EX_COL_DRAG {
                    self.preview.table_col_order.to_vec()
                } else {
                    self.preview
                        .table_col_order
                        .iter()
                        .copied()
                        .filter(|&c| self.preview.table_col_visible[c])
                        .collect()
                };
                let count = visible_cols.len();
                if count == 0 {
                    return true;
                }
                let target_visual = ((ratio_x.clamp(0.0, 0.9999)) * count as f32)
                    .floor()
                    .clamp(0.0, (count - 1) as f32) as usize;

                if self.preview.table_drag_col.is_none() {
                    self.preview.table_drag_col = Some(visible_cols[target_visual]);
                    self.preview.table_drag_col_visual = Some(target_visual);
                    self.preview.table_drag_col_start_rx = ratio_x;
                    self.preview.table_drag_col_moved = false;
                    return true;
                }

                let drag_col_id = self.preview.table_drag_col.unwrap_or(visible_cols[0]);
                let target_col_id = visible_cols[target_visual];
                if (ratio_x - self.preview.table_drag_col_start_rx).abs() > 0.04
                    && drag_col_id != target_col_id
                {
                    self.preview.table_drag_col_moved = true;
                    if let (Some(from_pos), Some(to_pos)) = (
                        self.preview
                            .table_col_order
                            .iter()
                            .position(|&c| c == drag_col_id),
                        self.preview
                            .table_col_order
                            .iter()
                            .position(|&c| c == target_col_id),
                    ) {
                        let mut order = self.preview.table_col_order.to_vec();
                        let moved = order.remove(from_pos);
                        order.insert(to_pos, moved);
                        for (slot, val) in self.preview.table_col_order.iter_mut().zip(order) {
                            *slot = val;
                        }
                    }
                    self.preview.table_drag_col_visual = Some(target_visual);
                }
                true
            }
            _ => false,
        }
    }

    /// Handles live pointer drag-to-resize gestures across all `Resizable` showcases.
    pub(crate) fn handle_resizable_drag(
        &mut self,
        action_id: ActionId,
        ratio_x: f32,
        ratio_y: f32,
    ) -> bool {
        match action_id {
            ACT_RESIZABLE_DEMO_H => {
                self.preview.resizable_ratio = ratio_x.clamp(0.15, 0.85);
                self.preview.resizable_dragging = Some(action_id);
                true
            }
            ACT_RESIZABLE_DEMO_V => {
                self.preview.resizable_nested_ratio = ratio_y.clamp(0.15, 0.85);
                self.preview.resizable_dragging = Some(action_id);
                true
            }
            ACT_RESIZABLE_VERT_DRAG => {
                self.preview.resizable_vert_ratio = ratio_y.clamp(0.15, 0.85);
                self.preview.resizable_dragging = Some(action_id);
                true
            }
            ACT_RESIZABLE_HANDLE_DRAG => {
                self.preview.resizable_handle_ratio = ratio_x.clamp(0.15, 0.85);
                self.preview.resizable_dragging = Some(action_id);
                true
            }
            ACT_RESIZABLE_RTL_DRAG => {
                self.preview.resizable_rtl_ratio = (1.0 - ratio_x).clamp(0.15, 0.85);
                self.preview.resizable_dragging = Some(action_id);
                true
            }
            _ => false,
        }
    }

    /// Finalizes active drag gestures and treats an unmoved column header press as sort toggle.
    pub(crate) fn handle_drag_end(&mut self, action_id: ActionId) {
        if action_id == ACT_PACK_RANGE || action_id == ACT_PACK_RANGE_STEP {
            self.preview.pack.range_high_thumb = None;
            return;
        }
        if self.handle_scroll_gestures_drag_end(action_id)
            || self.handle_spatial_authoring_drag_end(action_id)
        {
            return;
        }
        match action_id {
            ACT_PREVIEW_TABLE_ROW_DRAG | ACT_PREVIEW_TABLE_EX_ROW_DRAG => {
                self.preview.table_drag_row = None;
                self.preview.table_drag_row_visual = None;
            }
            ACT_PREVIEW_TABLE_COL_DRAG | ACT_PREVIEW_TABLE_EX_COL_DRAG => {
                if !self.preview.table_drag_col_moved
                    && let Some(col_id) = self.preview.table_drag_col
                {
                    if self.preview.table_sort_enabled && self.preview.table_sort_col == col_id {
                        self.preview.table_sort_dir = self.preview.table_sort_dir.toggle();
                    } else {
                        self.preview.table_sort_enabled = true;
                        self.preview.table_sort_col = col_id;
                        self.preview.table_sort_dir = SortDirection::Asc;
                    }
                }
                self.preview.table_drag_col = None;
                self.preview.table_drag_col_visual = None;
                self.preview.table_drag_col_moved = false;
            }
            ACT_RESIZABLE_DEMO_H
            | ACT_RESIZABLE_DEMO_V
            | ACT_RESIZABLE_VERT_DRAG
            | ACT_RESIZABLE_HANDLE_DRAG
            | ACT_RESIZABLE_RTL_DRAG => {
                self.preview.resizable_dragging = None;
            }
            _ => {}
        }
    }

    /// Handles Columns dropdown, Dialog presets, and Base UI Drawer showcase actions.
    pub(crate) fn handle_dialog_drawer_actions(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_PREVIEW_TABLE_COLS_MENU => {
                self.preview.table_cols_menu_open = !self.preview.table_cols_menu_open;
            }
            id if (ACT_PREVIEW_DIALOG_PRESET_BASE..ACT_PREVIEW_DIALOG_PRESET_BASE + 6)
                .contains(&id) =>
            {
                self.preview.dialog_demo_preset = (id - ACT_PREVIEW_DIALOG_PRESET_BASE) as usize;
                self.preview.dialog_demo_open = true;
            }
            ACT_PREVIEW_DIALOG_CLOSE => {
                self.preview.dialog_demo_open = false;
            }
            ACT_PREVIEW_SHADCN_DRAWER_OPEN => {
                self.preview.shadcn_drawer_open = true;
                self.preview.shadcn_drawer_nested_open = false;
            }
            ACT_PREVIEW_SHADCN_DRAWER_OPEN_NESTED_DEMO => {
                self.preview.shadcn_drawer_dir = DrawerSwipeDirection::Down;
                self.preview.shadcn_drawer_modal = true;
                self.preview.shadcn_drawer_handle = true;
                self.preview.shadcn_drawer_lock_dismiss = false;
                self.preview.shadcn_drawer_snap_enabled = false;
                self.preview.shadcn_drawer_open = true;
                self.preview.shadcn_drawer_nested_open = true;
            }
            ACT_PREVIEW_SHADCN_DRAWER_CLOSE => {
                self.preview.shadcn_drawer_nested_open = false;
                self.preview.shadcn_drawer_open = false;
            }
            id if (ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE..ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE + 4)
                .contains(&id) =>
            {
                self.preview.shadcn_drawer_dir = match id - ACT_PREVIEW_SHADCN_DRAWER_DIR_BASE {
                    1 => DrawerSwipeDirection::Up,
                    2 => DrawerSwipeDirection::Right,
                    3 => DrawerSwipeDirection::Left,
                    _ => DrawerSwipeDirection::Down,
                };
                self.preview.shadcn_drawer_open = true;
                self.preview.shadcn_drawer_nested_open = false;
            }
            ACT_PREVIEW_SHADCN_DRAWER_HANDLE => {
                self.preview.shadcn_drawer_handle = !self.preview.shadcn_drawer_handle;
            }
            ACT_PREVIEW_SHADCN_DRAWER_MODAL => {
                self.preview.shadcn_drawer_modal = !self.preview.shadcn_drawer_modal;
            }
            ACT_PREVIEW_SHADCN_DRAWER_LOCK => {
                self.preview.shadcn_drawer_lock_dismiss = !self.preview.shadcn_drawer_lock_dismiss;
            }
            ACT_PREVIEW_SHADCN_DRAWER_NESTED_OPEN => {
                self.preview.shadcn_drawer_open = true;
                self.preview.shadcn_drawer_nested_open = true;
            }
            ACT_PREVIEW_SHADCN_DRAWER_NESTED_CLOSE => {
                self.preview.shadcn_drawer_nested_open = false;
            }
            ACT_PREVIEW_SHADCN_DRAWER_SNAP_TOGGLE => {
                self.preview.shadcn_drawer_snap_enabled = !self.preview.shadcn_drawer_snap_enabled;
                if self.preview.shadcn_drawer_snap_enabled {
                    self.preview.shadcn_drawer_dir = DrawerSwipeDirection::Down;
                    self.preview.shadcn_drawer_open = true;
                }
            }
            id if (ACT_PREVIEW_SHADCN_DRAWER_SNAP_BASE
                ..ACT_PREVIEW_SHADCN_DRAWER_SNAP_BASE + 3)
                .contains(&id) =>
            {
                self.preview.shadcn_drawer_snap_idx =
                    (id - ACT_PREVIEW_SHADCN_DRAWER_SNAP_BASE) as usize;
                self.preview.shadcn_drawer_snap_enabled = true;
            }
            ACT_PREVIEW_SHADCN_DRAWER_GOAL_DEC => {
                self.preview.shadcn_drawer_goal = (self.preview.shadcn_drawer_goal - 10).max(200);
            }
            ACT_PREVIEW_SHADCN_DRAWER_GOAL_INC => {
                self.preview.shadcn_drawer_goal = (self.preview.shadcn_drawer_goal + 10).min(600);
            }
            ACT_RESIZABLE_DEMO_RESET => {
                self.preview.resizable_ratio = 0.50;
                self.preview.resizable_nested_ratio = 0.25;
                self.preview.resizable_vert_ratio = 0.35;
                self.preview.resizable_handle_ratio = 0.35;
                self.preview.resizable_rtl_ratio = 0.35;
                self.preview.resizable_dragging = None;
            }
            _ => return false,
        }
        true
    }
}
