//! Drag-and-drop demo state and the docs app's `on_drop` dispatch
//! (DragDrop page, GanttBoard bars, FlowEditor nodes).

use super::spatial_authoring_state::{ACT_SA_FLOW_NODE_DRAG_BASE, ACT_SA_GANTT_DRAG_BASE};
use crate::DocsApp;
use eayui_components::{DragAxis, GanttTask, drop_position, flow_node_move, gantt_edit, move_item};
use eayui_core::{ActionId, DragSession};

/// Board card draggables (`+ card id`).
pub(crate) const ACT_DND_CARD: ActionId = 15_300;
/// Board column drop targets (`+ column`).
pub(crate) const ACT_DND_COL: ActionId = 15_320;
/// Sortable list row draggables (`+ item id`).
pub(crate) const ACT_DND_ROW: ActionId = 15_330;
/// Sortable list row drop targets (`+ item id`).
pub(crate) const ACT_DND_ROW_SLOT: ActionId = 15_350;
/// Palette widget draggables (`+ kind`).
pub(crate) const ACT_DND_PAL: ActionId = 15_370;
/// Canvas drop target.
pub(crate) const ACT_DND_CANVAS: ActionId = 15_380;
/// Trash drop target.
pub(crate) const ACT_DND_TRASH: ActionId = 15_381;
/// Placed canvas widgets (`+ index`).
pub(crate) const ACT_DND_PLACED: ActionId = 15_390;
/// Feedback-variant chips (`+ variant`).
pub(crate) const ACT_DND_FB: ActionId = 15_410;
/// Drop-zone variant targets (`+ variant`).
pub(crate) const ACT_DND_ZONE: ActionId = 15_420;

/// Board card titles; ids index this table.
pub(crate) const CARDS: [(&str, &str); 7] = [
    ("Design tokens audit", "Design"),
    ("WebGPU fallback", "Core"),
    ("Drag & drop API", "Core"),
    ("Docs search", "Docs"),
    ("Release notes", "Docs"),
    ("Crash on resize", "Blocked"),
    ("Theme Studio", "Design"),
];
/// Board column titles.
pub(crate) const COLUMNS: [&str; 3] = ["Backlog", "In progress", "Done"];
/// Sortable list labels; ids index this table.
pub(crate) const ROWS: [&str; 5] = [
    "Inbox zero",
    "Ship v0.16",
    "Write changelog",
    "Review PRs",
    "Plan sprint",
];
/// Palette widget names; kinds index this table.
pub(crate) const PALETTE: [&str; 4] = ["Button", "Badge", "Switch", "Progress"];
/// Canvas size used to clamp placed widgets.
pub(crate) const CANVAS: (f32, f32) = (440.0, 220.0);
const MAX_PLACED: usize = 12;
// Must stay clear of ColorField (15_000..15_192) and below 16_000.
const _: () = assert!(ACT_DND_CARD > 15_192 && ACT_DND_ZONE + 4 < 16_000);

/// Card `id` is blocked and may not be dropped on "Done".
pub(crate) fn card_blocked(id: usize) -> bool {
    CARDS.get(id).is_some_and(|c| c.1 == "Blocked")
}

/// Live state for the DragDrop docs page.
pub(crate) struct DragDropDemo {
    /// Card ids per board column.
    pub board: [Vec<usize>; 3],
    /// Sortable list order (row ids).
    pub list: Vec<usize>,
    /// Placed canvas widgets `(id, kind, x, y)`; `id` is a stable slot in `0..MAX_PLACED`
    /// so actions (and layout animation keys) survive deletions.
    pub placed: Vec<(usize, usize, f32, f32)>,
    /// Drops received per zone variant.
    pub zone_hits: [u32; 4],
    /// Last drop message.
    pub status: String,
}

impl Default for DragDropDemo {
    fn default() -> Self {
        Self {
            board: [vec![0, 3, 6], vec![1, 2, 5], vec![4]],
            list: (0..ROWS.len()).collect(),
            placed: vec![(0, 0, 24.0, 28.0), (1, 1, 180.0, 120.0)],
            zone_hits: [0; 4],
            status: "Drag a card between columns".into(),
        }
    }
}

fn offset(action: ActionId, base: ActionId, n: usize) -> Option<usize> {
    usize::try_from(action.checked_sub(base)?)
        .ok()
        .filter(|i| *i < n)
}

impl DragDropDemo {
    fn placed_mut(&mut self, src: ActionId) -> Option<&mut (usize, usize, f32, f32)> {
        self.placed
            .iter_mut()
            .find(|p| ACT_DND_PLACED + p.0 as u64 == src)
    }

    /// Applies a finished drag; returns `true` when it belonged to this demo.
    pub(crate) fn handle_drop(&mut self, drop: &DragSession) -> bool {
        let (src, target) = (drop.source, drop.target);
        let ours = (ACT_DND_CARD..ACT_DND_ZONE + 4).contains(&src);
        if !ours || !drop.is_dragging() {
            return ours;
        }
        let Some(target) = target else {
            self.status = "Dropped outside any target — nothing changed".into();
            return true;
        };
        if let (Some(card), Some(col)) = (
            offset(src, ACT_DND_CARD, CARDS.len()),
            offset(target, ACT_DND_COL, COLUMNS.len()),
        ) {
            if col == 2 && card_blocked(card) {
                self.status = format!("\"{}\" is blocked and can't move to Done", CARDS[card].0);
            } else {
                for c in &mut self.board {
                    c.retain(|x| *x != card);
                }
                self.board[col].push(card);
                self.status = format!("Moved \"{}\" to {}", CARDS[card].0, COLUMNS[col]);
            }
        } else if let (Some(row), Some(slot)) = (
            offset(src, ACT_DND_ROW, ROWS.len()),
            offset(target, ACT_DND_ROW_SLOT, ROWS.len()),
        ) {
            let from = self.list.iter().position(|r| *r == row);
            let to = self.list.iter().position(|r| *r == slot);
            if let (Some(from), Some(to), Some(pos)) =
                (from, to, drop_position(drop, DragAxis::Vertical))
                && from != to
            {
                let at = move_item(&mut self.list, from, to, pos);
                self.status = format!("\"{}\" moved to position {}", ROWS[row], at + 1);
            }
        } else if target == ACT_DND_CANVAS {
            let Some(tb) = drop.target_bounds else {
                return true;
            };
            let x = (drop.pos.0 - (drop.start.0 - drop.source_bounds.x) - tb.x)
                .clamp(0.0, CANVAS.0 - 80.0);
            let y = (drop.pos.1 - (drop.start.1 - drop.source_bounds.y) - tb.y)
                .clamp(0.0, CANVAS.1 - 36.0);
            if let Some(kind) = offset(src, ACT_DND_PAL, PALETTE.len()) {
                if let Some(id) = (0..MAX_PLACED).find(|i| self.placed.iter().all(|p| p.0 != *i)) {
                    self.placed.push((id, kind, x, y));
                    self.status = format!("Added a {} to the canvas", PALETTE[kind]);
                }
            } else if let Some(p) = self.placed_mut(src) {
                (p.2, p.3) = (x, y);
                self.status = format!("Moved the {}", PALETTE[p.1]);
            }
        } else if target == ACT_DND_TRASH {
            if let Some(i) = self
                .placed
                .iter()
                .position(|p| ACT_DND_PLACED + p.0 as u64 == src)
            {
                let (_, kind, ..) = self.placed.remove(i);
                self.status = format!("Deleted the {}", PALETTE[kind]);
            }
        } else if let (Some(_), Some(zone)) =
            (offset(src, ACT_DND_FB, 4), offset(target, ACT_DND_ZONE, 4))
        {
            self.zone_hits[zone] += 1;
        }
        true
    }
}

impl DocsApp {
    /// Routes [`eayui_core::EayApp::on_drop`] to the demo that owns the drag source.
    pub(crate) fn handle_drop(&mut self, drop: DragSession) {
        if self.preview.spatial_authoring.drag_drop.handle_drop(&drop) {
            return;
        }
        let sa = &mut self.preview.spatial_authoring;
        let rows = sa.gantt_sched.len();
        if let Some(edit) = gantt_edit(&drop, ACT_SA_GANTT_DRAG_BASE, sa.gantt_zoom, rows) {
            let (start, dur) = sa.gantt_sched[edit.index];
            let mut t = GanttTask::new("", "", "", start, dur);
            edit.apply(&mut t);
            sa.gantt_sched[edit.index] = (t.start_day, t.duration_days);
            sa.gantt_selected = Some(edit.index);
            return;
        }
        let n = sa.flow_nodes.len();
        if let Some(i) = offset(drop.source, ACT_SA_FLOW_NODE_DRAG_BASE, n) {
            sa.flow_selected = Some(i);
            let z = sa.flow_zoom;
            let node = &mut sa.flow_nodes[i];
            let mut fnode = eayui_components::FlowNode::new("", "", "", node.x, node.y);
            if let Some(m) = flow_node_move(&drop, ACT_SA_FLOW_NODE_DRAG_BASE, n, z, true) {
                m.apply(&mut fnode);
                (node.x, node.y) = (fnode.x, fnode.y);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::Rect;

    fn drop(source: ActionId, target: ActionId, ry: f32) -> DragSession {
        DragSession {
            source,
            source_bounds: Rect::default(),
            start: (0.0, 0.0),
            pos: (20.0, ry * 40.0),
            target: Some(target),
            target_bounds: Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 40.0,
            }),
        }
    }

    #[test]
    fn board_should_move_cards_and_reject_blocked_into_done() {
        let mut d = DragDropDemo::default();
        assert!(d.handle_drop(&drop(ACT_DND_CARD, ACT_DND_COL + 1, 0.5)));
        assert!(d.board[1].contains(&0) && !d.board[0].contains(&0));
        d.handle_drop(&drop(ACT_DND_CARD + 5, ACT_DND_COL + 2, 0.5));
        assert!(!d.board[2].contains(&5));
    }

    #[test]
    fn sortable_list_should_insert_after_lower_half() {
        let mut d = DragDropDemo::default();
        d.handle_drop(&drop(ACT_DND_ROW, ACT_DND_ROW_SLOT + 2, 0.9));
        assert_eq!(d.list, [1, 2, 0, 3, 4]);
    }

    #[test]
    fn deleting_a_placed_widget_should_keep_other_ids() {
        let mut d = DragDropDemo::default();
        d.handle_drop(&drop(ACT_DND_PLACED, ACT_DND_TRASH, 0.5));
        assert_eq!(d.placed.iter().map(|p| p.0).collect::<Vec<_>>(), [1]);
        d.handle_drop(&drop(ACT_DND_PAL + 2, ACT_DND_CANVAS, 0.5));
        assert_eq!(d.placed.iter().map(|p| p.0).collect::<Vec<_>>(), [1, 0]);
    }
}
