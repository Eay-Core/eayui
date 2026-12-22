use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, ScrollId, UiArena,
    div,
};

use crate::{BORDER_W, IconKind};

#[path = "tree_view_rows.rs"]
mod rows;

/// Checked state of a checkable [`TreeNode`]. Branches derive it from their children (#217).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeCheckState {
    /// Nothing below (or at) this node is checked.
    Unchecked,
    /// Some, but not all, checkable descendants are checked.
    Indeterminate,
    /// Every checkable descendant (or the leaf itself) is checked.
    Checked,
}

/// A single node inside a collapsible [`TreeView`] hierarchy.
#[derive(Debug, Clone)]
pub struct TreeNode<'a> {
    /// Display label (e.g. `"crates"`, `"lib.rs"`).
    pub label: Cow<'a, str>,
    /// Optional explicit GPU icon override (defaults to `Folder` when it has children, else `File`).
    pub icon: Option<IconKind>,
    /// Optional trailing badge text (e.g. `"rs"`, `"3"`).
    pub badge: Option<Cow<'a, str>>,
    /// Whether this node is currently selected/active (for checkable leaves: checked).
    pub selected: bool,
    /// Whether child nodes are expanded (only meaningful for branches).
    pub expanded: bool,
    /// Action dispatched when this row is clicked (selects the node; toggles a branch when no
    /// separate [`TreeNode::on_toggle`] is set).
    pub on_click: ActionId,
    /// Nested child nodes.
    pub children: Vec<TreeNode<'a>>,
    /// Branch whose children arrive on demand (see [`TreeNode::lazy_branch`]).
    pub(crate) expandable: bool,
    /// Shows a loading row under an expanded branch.
    pub(crate) loading: bool,
    /// Separate expand/collapse action for the chevron.
    pub(crate) on_toggle: Option<ActionId>,
    /// Checkbox action; presence makes the node checkable.
    pub(crate) on_check: Option<ActionId>,
    /// Rename action bound to `F2` while the row has keyboard focus.
    pub(crate) on_rename: Option<ActionId>,
}

impl<'a> TreeNode<'a> {
    /// Creates a leaf [`TreeNode`] with `label` and `on_click` action.
    #[must_use]
    pub fn leaf(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            expanded: false,
            on_click: on_click.into().id(),
            children: Vec::new(),
            expandable: false,
            loading: false,
            on_toggle: None,
            on_check: None,
            on_rename: None,
        }
    }

    /// Creates a branch/folder [`TreeNode`] containing `children`.
    #[must_use]
    pub fn branch(
        label: impl Into<Cow<'a, str>>,
        expanded: bool,
        on_click: impl Into<Action>,
        children: impl IntoIterator<Item = TreeNode<'a>>,
    ) -> Self {
        Self {
            expanded,
            children: children.into_iter().collect(),
            ..Self::leaf(label, on_click)
        }
    }

    /// Creates a branch whose children are loaded when it is expanded (#217).
    ///
    /// The branch shows an expand chevron even with no children yet. Supply the children on
    /// the next frame, and use [`TreeNode::loading`] to show a "Loading…" row meanwhile.
    #[must_use]
    pub fn lazy_branch(
        label: impl Into<Cow<'a, str>>,
        expanded: bool,
        on_click: impl Into<Action>,
    ) -> Self {
        Self {
            expandable: true,
            ..Self::branch(label, expanded, on_click, std::iter::empty())
        }
    }

    /// Overrides the node icon.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a trailing badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this node as selected (for checkable leaves, marks it checked).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Gives the expand/collapse chevron its own action, so clicking the label selects while
    /// clicking the chevron toggles (#217).
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Shows a "Loading…" row under this branch while its children are being fetched (#217).
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Adds a checkbox that dispatches `on_check`. Branch checkboxes reflect their children
    /// through [`TreeNode::check_state`] (#217).
    #[must_use]
    pub fn checkable(mut self, on_check: impl Into<Action>) -> Self {
        self.on_check = Some(on_check.into().id());
        self
    }

    /// Binds `F2` to `action` while this row has keyboard focus (rename, #217).
    #[must_use]
    pub fn on_rename(mut self, action: impl Into<Action>) -> Self {
        self.on_rename = Some(action.into().id());
        self
    }

    /// Whether this node can expand: it has children or is a [`TreeNode::lazy_branch`].
    #[must_use]
    pub(crate) fn is_branch(&self) -> bool {
        self.expandable || !self.children.is_empty()
    }

    /// Checked state: leaves use [`TreeNode::selected`]; branches summarise their children.
    #[must_use]
    pub fn check_state(&self) -> TreeCheckState {
        if self.children.is_empty() {
            return if self.selected {
                TreeCheckState::Checked
            } else {
                TreeCheckState::Unchecked
            };
        }
        let states: Vec<TreeCheckState> = self.children.iter().map(Self::check_state).collect();
        if states.iter().all(|s| *s == TreeCheckState::Checked) {
            TreeCheckState::Checked
        } else if states.iter().all(|s| *s == TreeCheckState::Unchecked) {
            TreeCheckState::Unchecked
        } else {
            TreeCheckState::Indeterminate
        }
    }
}

/// Per-instance style overrides for [`TreeView`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TreeViewStyle {
    /// Override outer container background colour.
    pub bg: Option<Rgba>,
    /// Override outer container border colour.
    pub border: Option<Rgba>,
    /// Override active row background fill.
    pub active_bg: Option<Rgba>,
    /// Override indentation per nesting level in logical pixels.
    pub indent: Option<f32>,
}

/// Fully resolved visual properties for [`TreeView`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTreeViewStyle {
    /// Container background colour.
    pub bg: Rgba,
    /// Container border colour.
    pub border: Rgba,
    /// Selected row fill colour.
    pub active_bg: Rgba,
    /// Indentation step per depth level in logical pixels.
    pub indent: f32,
}

/// Pure style-resolution function for [`TreeView`].
#[must_use]
pub fn resolve_tree_view_style(
    theme: &EayTheme,
    overrides: TreeViewStyle,
) -> ResolvedTreeViewStyle {
    let c = &theme.colors;
    ResolvedTreeViewStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        active_bg: overrides.active_bg.unwrap_or(c.elevated),
        indent: overrides.indent.unwrap_or(16.0).max(8.0),
    }
}

/// Collapsible hierarchical [`TreeView`] explorer with depth indentation,
/// folder chevrons, GPU icons, row selection, checkboxes, and keyboard navigation.
///
/// Keyboard: `↓`/`↑` move, `→` expands a collapsed branch or enters its first child, `←`
/// collapses an expanded branch or returns to the parent, `Enter` activates, `F2` renames,
/// and typing a letter jumps to the next matching row.
#[derive(Debug, Clone)]
pub struct TreeView<'a> {
    nodes: Vec<TreeNode<'a>>,
    style: TreeViewStyle,
    window: Option<(f32, ScrollId)>,
}

impl<'a> TreeView<'a> {
    /// Creates a new [`TreeView`] from root `nodes`.
    #[must_use]
    pub fn new(nodes: impl IntoIterator<Item = TreeNode<'a>>) -> Self {
        Self {
            nodes: nodes.into_iter().collect(),
            style: TreeViewStyle::default(),
            window: None,
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TreeViewStyle) -> Self {
        self.style = style;
        self
    }

    /// Scrolls the tree inside a fixed `height` and builds only the rows in view (#217).
    ///
    /// Rows get a fixed height, so rich row content is clipped to it. Without this, every
    /// visible row is built and the tree grows with its content.
    #[must_use]
    pub const fn fixed_height(mut self, height: f32, scroll_id: ScrollId) -> Self {
        self.window = Some((height, scroll_id));
        self
    }

    /// Emits the flattened interactive tree rows into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::tree(arena, &mut self.nodes);
        let s = resolve_tree_view_style(theme, self.style);
        let mut root = div()
            .col()
            .w_full()
            .p(theme.space.xs)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.md)
            .focus_nav(FocusNav::Vertical)
            .accessible(Accessible::new(AccessRole::Tree, "Tree view"));
        let children = match self.window {
            None => {
                root = root.gap(2.0);
                let mut out = Vec::new();
                rows::emit_siblings(arena, theme, &self.nodes, 0, None, &s, &mut out);
                out
            }
            Some((height, scroll_id)) => {
                root = root.h(height).min_h(0.0).scroll_y(scroll_id);
                rows::emit_windowed(arena, theme, &self.nodes, &s, height, scroll_id)
            }
        };
        root.children(children).build(arena)
    }
}
