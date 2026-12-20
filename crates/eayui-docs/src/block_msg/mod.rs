//! Typed messages for the `/blocks` gallery and block templates.

use crate::Msg;

mod explorer;
mod misc;

pub use explorer::ExplorerBlockMsg;
pub use misc::MiscBlockMsg;

/// Typed messages for `/blocks` explorer and block templates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum BlockMsg {
    Explorer(ExplorerBlockMsg),
    Misc(MiscBlockMsg),
}

impl BlockMsg {
    /// Maps this typed block message to its legacy numeric action ID.
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::Explorer(m) => m.action_id(),
            Self::Misc(m) => m.action_id(),
        }
    }
}

impl From<BlockMsg> for Msg {
    fn from(m: BlockMsg) -> Self {
        Msg::Block(m)
    }
}

impl From<ExplorerBlockMsg> for Msg {
    fn from(m: ExplorerBlockMsg) -> Self {
        Msg::Block(BlockMsg::Explorer(m))
    }
}
impl From<MiscBlockMsg> for Msg {
    fn from(m: MiscBlockMsg) -> Self {
        Msg::Block(BlockMsg::Misc(m))
    }
}
