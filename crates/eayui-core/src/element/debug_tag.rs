//! Names and source positions of nodes for developer tools. Without the `devtools` feature these
//! functions do nothing, so calls to them can stay in the code.

use super::{DivBuilder, NodeId, UiArena};

impl DivBuilder {
    /// Names this node in developer tools, together with the file and line of this call.
    ///
    /// Does nothing without the `devtools` feature. Widgets built by `ui!` are named already.
    #[track_caller]
    #[must_use]
    #[cfg_attr(not(feature = "devtools"), allow(unused_mut, unused_variables))]
    pub fn debug_label(mut self, name: &'static str) -> Self {
        #[cfg(feature = "devtools")]
        {
            let caller = std::panic::Location::caller();
            self.debug = Some(crate::devtools::DebugTag {
                name,
                file: caller.file(),
                line: caller.line(),
            });
        }
        self
    }
}

/// Names `node` in developer tools; called by code that `ui!` generates.
#[doc(hidden)]
#[cfg_attr(not(feature = "devtools"), allow(unused_variables))]
pub fn debug_tag(
    arena: &mut UiArena,
    node: NodeId,
    name: &'static str,
    file: &'static str,
    line: u32,
) {
    #[cfg(feature = "devtools")]
    if let Some(node) = arena.nodes.get_mut(node) {
        node.debug = Some(crate::devtools::DebugTag { name, file, line });
    }
}
