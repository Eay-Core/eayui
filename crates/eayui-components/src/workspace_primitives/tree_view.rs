use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, UiArena, div,
    text_medium, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

/// A single node inside a collapsible [`TreeView`] hierarchy.
#[derive(Debug, Clone)]
pub struct TreeNode<'a> {
    /// Display label (e.g. `"crates"`, `"lib.rs"`).
    pub label: Cow<'a, str>,
    /// Optional explicit GPU icon override (defaults to `Folder` when it has children, else `File`).
    pub icon: Option<IconKind>,
    /// Optional trailing badge text (e.g. `"rs"`, `"3"`).
    pub badge: Option<Cow<'a, str>>,
    /// Whether this node is currently selected/active.
    pub selected: bool,
    /// Whether child nodes are expanded (only meaningful when `children` is non-empty).
    pub expanded: bool,
    /// Action dispatched when this row is clicked.
    pub on_click: ActionId,
    /// Nested child nodes.
    pub children: Vec<TreeNode<'a>>,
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
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            expanded,
            on_click: on_click.into().id(),
            children: children.into_iter().collect(),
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

    /// Marks this node as selected.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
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
/// folder chevrons, GPU icons, and row selection.
#[derive(Debug, Clone)]
pub struct TreeView<'a> {
    nodes: Vec<TreeNode<'a>>,
    style: TreeViewStyle,
}

impl<'a> TreeView<'a> {
    /// Creates a new [`TreeView`] from root `nodes`.
    #[must_use]
    pub fn new(nodes: impl IntoIterator<Item = TreeNode<'a>>) -> Self {
        Self {
            nodes: nodes.into_iter().collect(),
            style: TreeViewStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TreeViewStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the flattened interactive tree rows into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        crate::auto::tree(arena, &mut self.nodes);
        let s = resolve_tree_view_style(theme, self.style);
        let mut rows = Vec::new();
        for node in &self.nodes {
            emit_tree_node(arena, theme, node, 0, &s, &mut rows);
        }
        div()
            .col()
            .w_full()
            .gap(2.0)
            .p(theme.space.xs)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.md)
            .focus_nav(FocusNav::Vertical)
            .accessible(Accessible::new(AccessRole::Tree, "Tree view"))
            .children(rows)
            .build(arena)
    }
}

fn emit_tree_node(
    arena: &mut UiArena,
    theme: &EayTheme,
    node: &TreeNode<'_>,
    depth: usize,
    style: &ResolvedTreeViewStyle,
    out: &mut Vec<NodeId>,
) {
    let c = &theme.colors;
    let is_branch = !node.children.is_empty();
    let fg = if node.selected {
        c.text
    } else {
        c.text_secondary
    };

    let mut parts = Vec::new();
    if depth > 0 {
        parts.push(div().w(depth as f32 * style.indent).h(1.0).build(arena));
    }

    if is_branch {
        let chev = if node.expanded {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        parts.push(
            Icon::new(chev)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, theme),
        );
    } else {
        parts.push(div().w(11.0).h(11.0).build(arena));
    }

    let icon_kind = node.icon.unwrap_or(if is_branch {
        IconKind::Folder
    } else {
        IconKind::File
    });
    parts.push(
        Icon::new(icon_kind)
            .size(13.0)
            .color(if node.selected {
                c.accent
            } else {
                c.text_muted
            })
            .build(arena, theme),
    );

    let lbl = if node.selected {
        text_semibold(arena, node.label.as_ref(), fg, theme.type_scale.small)
    } else {
        text_medium(arena, node.label.as_ref(), fg, theme.type_scale.small)
    };
    parts.push(div().row().grow(1.0).child(lbl).build(arena));

    if let Some(ref badge) = node.badge {
        parts.push(
            Badge::new(badge.as_ref())
                .tone(BadgeTone::Neutral)
                .build(arena, theme),
        );
    }

    let mut a11y =
        Accessible::new(AccessRole::TreeItem, node.label.as_ref()).selected(node.selected);
    if is_branch {
        a11y = a11y.expanded(node.expanded);
    }
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.hover)
        .on_click(Action::from_id(node.on_click))
        .accessible(a11y)
        .children(parts);

    if node.selected {
        row = row.bg(style.active_bg).border(BORDER_W, c.border);
    }
    out.push(row.build(arena));

    if is_branch
        && let Some(branch_box) = arena.collapsible_box(
            0x72EE_0000_0000_0000 ^ node.on_click,
            node.expanded,
            |arena| {
                let mut child_rows = Vec::new();
                for child in &node.children {
                    emit_tree_node(arena, theme, child, depth + 1, style, &mut child_rows);
                }
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .children(child_rows)
                    .build(arena)
            },
        )
    {
        out.push(branch_box);
    }
}
