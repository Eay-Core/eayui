//! Typed messages for the drag-and-drop demo.
//!
//! Each drag source and drop target is a real [`crate::Msg`]; the numeric
//! ids in `previews::drag_drop_demo` stay as the internal routing keys.

use crate::previews::drag_drop_demo::{
    ACT_DND_CANVAS, ACT_DND_CARD, ACT_DND_COL, ACT_DND_FB, ACT_DND_PAL, ACT_DND_PLACED,
    ACT_DND_ROW, ACT_DND_ROW_SLOT, ACT_DND_TRASH, ACT_DND_ZONE,
};
use eayui_core::{ActionId, message_id};

/// Drag-and-drop demo messages (cards, columns, rows, palette, canvas, zones).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DndMsg {
    /// Kanban card `i`.
    Card(usize),
    /// Kanban column `i`.
    Col(usize),
    /// Sortable row `i`.
    Row(usize),
    /// Insertion slot before row `i`.
    RowSlot(usize),
    /// Palette chip `i`.
    Pal(usize),
    /// Free-form canvas.
    Canvas,
    /// Trash target.
    Trash,
    /// Widget `i` placed on the canvas.
    Placed(usize),
    /// Feedback-variant chip `i`.
    Fb(usize),
    /// Drop zone `i`.
    Zone(usize),
}

impl DndMsg {
    /// The numeric routing id this message maps to.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Card(i) => ACT_DND_CARD + i as ActionId,
            Self::Col(i) => ACT_DND_COL + i as ActionId,
            Self::Row(i) => ACT_DND_ROW + i as ActionId,
            Self::RowSlot(i) => ACT_DND_ROW_SLOT + i as ActionId,
            Self::Pal(i) => ACT_DND_PAL + i as ActionId,
            Self::Canvas => ACT_DND_CANVAS,
            Self::Trash => ACT_DND_TRASH,
            Self::Placed(i) => ACT_DND_PLACED + i as ActionId,
            Self::Fb(i) => ACT_DND_FB + i as ActionId,
            Self::Zone(i) => ACT_DND_ZONE + i as ActionId,
        }
    }
}

/// Wraps a drag-and-drop message as an app message.
pub(crate) fn dnd_msg(msg: DndMsg) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Dnd(msg))
}

/// Maps an arena drag id (the hash of a typed message) back to its numeric
/// demo id, so range checks on `DragSession` keep working. Non-demo ids are
/// returned unchanged.
pub(crate) fn dnd_numeric(id: ActionId) -> ActionId {
    const SLOTS: usize = 20;
    let families: [fn(usize) -> DndMsg; 8] = [
        DndMsg::Card,
        DndMsg::Col,
        DndMsg::Row,
        DndMsg::RowSlot,
        DndMsg::Pal,
        DndMsg::Placed,
        DndMsg::Fb,
        DndMsg::Zone,
    ];
    for make in families {
        for i in 0..SLOTS {
            let msg = make(i);
            if message_id(&dnd_msg(msg)) == id {
                return msg.action_id();
            }
        }
    }
    for msg in [DndMsg::Canvas, DndMsg::Trash] {
        if message_id(&dnd_msg(msg)) == id {
            return msg.action_id();
        }
    }
    id
}
