//! Nodes the user can drag out of the window into another app (#273).

use super::{Action, ActionId, NodeId, UiArena};
use crate::element::DRAG_SLOP;
use std::path::PathBuf;

/// What another app receives from a node the user drags out of the window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DragOut {
    /// Files and folders. The other app gets their paths and copies them.
    pub files: Vec<PathBuf>,
    /// Text for places that take no files, such as a chat or an editor.
    pub text: Option<String>,
}

impl DragOut {
    /// Files and folders to drag out.
    #[must_use]
    pub fn files(paths: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        Self {
            files: paths.into_iter().map(Into::into).collect(),
            text: None,
        }
    }

    /// Adds text for places that take no files.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    fn is_empty(&self) -> bool {
        self.files.is_empty() && self.text.is_none()
    }
}

/// How dragging a node out of the window ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DragOutcome {
    /// Another app, or a drop area of this one, took it.
    Dropped,
    /// The user let go where nothing takes it or pressed Escape, or the drag could not start.
    Cancelled,
}

/// A press or a drag that began on a drag source.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HeldSource {
    pub(crate) source: ActionId,
    pub(crate) content: DragOut,
    start: (f32, f32),
}

/// Drag sources of the current frame and the one that is held.
#[derive(Debug, Default)]
pub(crate) struct DragSources {
    nodes: Vec<(NodeId, ActionId, DragOut)>,
    held: Option<HeldSource>,
}

impl UiArena {
    /// Lets the user drag `node` out of the window and drop `content` in another app.
    ///
    /// The drag starts once the pointer moved [`DRAG_SLOP`], so a click on the node still works.
    /// When it ends, [`EayApp::on_drag_out`](crate::EayApp::on_drag_out) receives `source`.
    /// Works with a mouse on macOS, Windows and Linux, and does nothing elsewhere.
    ///
    /// The keyboard cannot do this. Offer a button that copies the files with
    /// [`AppHandle::write_clipboard`](crate::AppHandle::write_clipboard) as well, so the user can
    /// paste them in the other app.
    pub fn drag_out(&mut self, node: NodeId, source: impl Into<Action>, content: DragOut) {
        if !content.is_empty() {
            let source = source.into().id();
            self.drag_sources.nodes.push((node, source, content));
        }
    }

    /// Whether this frame has a node that can be dragged out.
    #[cfg(target_os = "linux")]
    pub(crate) fn has_drag_sources(&self) -> bool {
        !self.drag_sources.nodes.is_empty()
    }

    /// Remembers the topmost drag source under a press at `(x, y)`.
    pub(crate) fn hold_drag_source(&mut self, (x, y): (f32, f32)) {
        self.begin_press((x, y));
        self.drag_sources.held = self.drag_source_at((x, y));
    }

    /// The button is up again.
    pub(crate) fn release_drag_source(&mut self) {
        self.drag_sources.held = None;
    }

    /// The held source, once the pointer moved far enough. The press is no click any more then.
    pub(crate) fn take_drag_out(&mut self, (x, y): (f32, f32)) -> Option<HeldSource> {
        let (from_x, from_y) = self.drag_sources.held.as_ref()?.start;
        if (x - from_x).hypot(y - from_y) < DRAG_SLOP {
            return None;
        }
        self.active_node = None;
        self.active_action = None;
        self.clear_repeat_hold();
        self.drag_sources.held.take()
    }

    fn drag_source_at(&self, (x, y): (f32, f32)) -> Option<HeldSource> {
        if self.drag_sources.nodes.is_empty() {
            return None;
        }
        for &id in self.paint_order.iter().rev() {
            let node = &self.nodes[id];
            if !node.contains_point(x, y) || node.clip_rect.is_some_and(|c| !c.contains(x, y)) {
                continue;
            }
            if let Some((_, source, content)) =
                self.drag_sources.nodes.iter().find(|(n, ..)| *n == id)
            {
                return Some(HeldSource {
                    source: *source,
                    content: content.clone(),
                    start: (x, y),
                });
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }

    /// Forgets the sources of the last frame. A press stays held.
    pub(crate) fn clear_drag_sources(&mut self) {
        self.drag_sources.nodes.clear();
    }
}
