//! Areas that take files dragged in from the OS, such as `Dropzone` (#272).

use super::{NodeId, UiArena};

/// Drop areas of the current frame and where dragged files are.
#[derive(Debug, Default)]
pub(crate) struct FileZones {
    zones: Vec<(u64, NodeId)>,
    over: Option<u64>,
}

impl UiArena {
    /// Makes `node` a drop area named `zone` for this frame.
    ///
    /// While files hover over it, [`Self::files_over`] is `true` for `zone`, and
    /// [`EayApp::on_file_drop_in`](crate::EayApp::on_file_drop_in) receives `zone` with the file.
    pub fn file_zone(&mut self, zone: u64, node: NodeId) {
        self.file_zones.zones.push((zone, node));
    }

    /// Whether files dragged from the OS hover over the drop area `zone`. Where the platform does
    /// not report their position, this is `true` for every area while files are over the window.
    #[must_use]
    pub fn files_over(&self, zone: u64) -> bool {
        self.files_hovering
            && (self.files_hover_pos.is_none() || self.file_zones.over == Some(zone))
    }

    /// The topmost drop area at a logical position. An overlay that blocks the pointer hides the
    /// areas below it.
    pub(crate) fn file_zone_at(&self, (x, y): (f32, f32)) -> Option<u64> {
        for &id in self.paint_order.iter().rev() {
            let node = &self.nodes[id];
            if !node.contains_point(x, y) || node.clip_rect.is_some_and(|c| !c.contains(x, y)) {
                continue;
            }
            if let Some((zone, _)) = self.file_zones.zones.iter().find(|(_, n)| *n == id) {
                return Some(*zone);
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }

    /// Files are over the window, at `pos` if the platform says where. Returns whether that
    /// changed anything, which it can without a move when the layout under the files changed.
    pub(crate) fn set_files_hover(&mut self, pos: Option<(f32, f32)>) -> bool {
        let over = pos.and_then(|pos| self.file_zone_at(pos));
        let before = (
            std::mem::replace(&mut self.files_hovering, true),
            std::mem::replace(&mut self.files_hover_pos, pos),
            std::mem::replace(&mut self.file_zones.over, over),
        );
        before != (true, pos, over)
    }

    /// The files left the window or were dropped.
    pub(crate) fn clear_files_hover(&mut self) {
        self.files_hovering = false;
        self.files_hover_pos = None;
        self.file_zones.over = None;
    }

    /// Forgets the areas of the last frame.
    pub(crate) fn clear_file_zones(&mut self) {
        self.file_zones.zones.clear();
    }
}
