//! Workspace, developer, and productivity components completing the `eayui` catalog:
//! [`Sheet`], [`CodeBlock`], [`TreeView`], [`Steps`], [`Timeline`], [`Rating`],
//! [`ColorPicker`], and [`Meter`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, ControlSize, FOCUS_RING_W, Icon, IconKind};

/// Default z-index for [`Sheet`] overlays (above sidebars, below modals).
pub const SHEET_Z_INDEX: i32 = 220;
/// Default backdrop scrim opacity behind a [`Sheet`].
const SHEET_BACKDROP_ALPHA: f32 = 0.52;
/// Default side-sheet width in logical pixels.
pub const SHEET_DEFAULT_WIDTH: f32 = 380.0;
/// Default top/bottom sheet height in logical pixels.
pub const SHEET_DEFAULT_HEIGHT: f32 = 280.0;

// ---------------------------------------------------------------------------
// Sheet (4-edge Slide-Over Overlay)
// ---------------------------------------------------------------------------

/// Viewport edge from which a [`Sheet`] anchors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetSide {
    /// Anchored to the right edge of the viewport (default).
    #[default]
    Right,
    /// Anchored to the left edge of the viewport.
    Left,
    /// Anchored to the top edge of the viewport.
    Top,
    /// Anchored to the bottom edge of the viewport.
    Bottom,
}

/// Per-instance style overrides for [`Sheet`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetStyle {
    /// Override sheet panel background colour.
    pub bg: Option<Rgba>,
    /// Override sheet panel border colour.
    pub border: Option<Rgba>,
    /// Override backdrop scrim colour.
    pub scrim_bg: Option<Rgba>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override panel thickness (width for Left/Right, height for Top/Bottom).
    pub extent: Option<f32>,
    /// Override base z-index layer.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`Sheet`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSheetStyle {
    /// Panel surface background colour.
    pub bg: Rgba,
    /// Panel hairline border colour.
    pub border: Rgba,
    /// Backdrop scrim colour.
    pub scrim_bg: Rgba,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Panel width (Left/Right) or height (Top/Bottom).
    pub extent: f32,
    /// Base z-index for the backdrop scrim (`panel` uses `z_index + 1`).
    pub z_index: i32,
}

/// Pure style-resolution function for [`Sheet`].
#[must_use]
pub fn resolve_sheet_style(
    theme: &EayTheme,
    side: SheetSide,
    overrides: SheetStyle,
) -> ResolvedSheetStyle {
    let c = &theme.colors;
    let default_extent = match side {
        SheetSide::Left | SheetSide::Right => SHEET_DEFAULT_WIDTH,
        SheetSide::Top | SheetSide::Bottom => SHEET_DEFAULT_HEIGHT,
    };
    ResolvedSheetStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(c.border_strong),
        scrim_bg: overrides
            .scrim_bg
            .unwrap_or_else(|| c.canvas.with_alpha(SHEET_BACKDROP_ALPHA)),
        padding: overrides.padding.unwrap_or(theme.space.lg),
        extent: overrides.extent.unwrap_or(default_extent).max(200.0),
        z_index: overrides.z_index.unwrap_or(SHEET_Z_INDEX),
    }
}

/// Edge-anchored slide-over [`Sheet`] panel supporting all four viewport sides
/// (`Left`, `Right`, `Top`, `Bottom`), backdrop dismissal, body content, and footer actions.
#[derive(Debug, Clone)]
pub struct Sheet<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    side: SheetSide,
    body: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    style: SheetStyle,
}

impl<'a> Sheet<'a> {
    /// Creates a new right-anchored [`Sheet`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: ActionId) -> Self {
        Self {
            title: title.into(),
            description: None,
            side: SheetSide::Right,
            body: Vec::new(),
            footer: Vec::new(),
            on_dismiss,
            style: SheetStyle::default(),
        }
    }

    /// Sets the anchor edge (`Left`, `Right`, `Top`, or `Bottom`).
    #[must_use]
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Sets an optional muted description under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a child node to the sheet body.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.body.push(node);
        self
    }

    /// Appends multiple child nodes to the sheet body.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.body.extend(nodes);
        self
    }

    /// Appends footer action buttons (e.g. Cancel / Save).
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(actions);
        self
    }

    /// Overrides the panel width (for `Left`/`Right`) or height (for `Top`/`Bottom`).
    #[must_use]
    pub fn extent(mut self, extent: f32) -> Self {
        self.style.extent = Some(extent);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SheetStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the full-viewport scrim and edge-anchored sheet panel into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_sheet_style(theme, self.side, self.style);
        let c = &theme.colors;

        let mut title_parts = vec![text_semibold(
            arena,
            self.title,
            c.text,
            theme.type_scale.heading,
        )];
        if let Some(desc) = self.description {
            title_parts.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let title_col = div()
            .col()
            .grow(1.0)
            .gap(theme.space.xs)
            .children(title_parts)
            .build(arena);

        let close_icon = Icon::new(IconKind::Close)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, theme);
        let close_btn = div()
            .row()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(self.on_dismiss)
            .child(close_icon)
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([title_col, close_btn])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .gap(theme.space.sm)
            .children(self.body)
            .build(arena);

        let mut panel_children = vec![header, body];
        if !self.footer.is_empty() {
            panel_children.push(
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .gap(theme.space.sm)
                    .children(self.footer)
                    .build(arena),
            );
        }

        let mut panel = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .shadow_lg()
            .absolute()
            .z_index(s.z_index + 1);

        panel = match self.side {
            SheetSide::Right => panel
                .w(s.extent)
                .inset(Some(0.0), Some(0.0), Some(0.0), None),
            SheetSide::Left => panel
                .w(s.extent)
                .inset(Some(0.0), None, Some(0.0), Some(0.0)),
            SheetSide::Top => panel
                .h(s.extent)
                .inset(Some(0.0), Some(0.0), None, Some(0.0)),
            SheetSide::Bottom => panel
                .h(s.extent)
                .inset(None, Some(0.0), Some(0.0), Some(0.0)),
        };

        let panel_node = panel.children(panel_children).build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(s.scrim_bg)
            .z_index(s.z_index)
            .on_click(self.on_dismiss)
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .z_index(s.z_index)
            .children([scrim, panel_node])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// CodeBlock
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CodeBlockStyle {
    /// Override code canvas background colour.
    pub bg: Option<Rgba>,
    /// Override header strip background colour.
    pub header_bg: Option<Rgba>,
    /// Override hairline border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`CodeBlock`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCodeBlockStyle {
    /// Code body background colour.
    pub bg: Rgba,
    /// Header bar background colour.
    pub header_bg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`CodeBlock`].
#[must_use]
pub fn resolve_code_block_style(
    theme: &EayTheme,
    overrides: CodeBlockStyle,
) -> ResolvedCodeBlockStyle {
    let c = &theme.colors;
    ResolvedCodeBlockStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_bg: overrides.header_bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Monospace [`CodeBlock`] container with optional filename/language header,
/// line numbers, and interactive copy button.
#[derive(Debug, Clone)]
pub struct CodeBlock<'a> {
    code: Cow<'a, str>,
    language: Option<Cow<'a, str>>,
    filename: Option<Cow<'a, str>>,
    line_numbers: bool,
    copied: bool,
    on_copy: Option<ActionId>,
    style: CodeBlockStyle,
}

impl<'a> CodeBlock<'a> {
    /// Creates a new [`CodeBlock`] displaying `code`.
    #[must_use]
    pub fn new(code: impl Into<Cow<'a, str>>) -> Self {
        Self {
            code: code.into(),
            language: None,
            filename: None,
            line_numbers: true,
            copied: false,
            on_copy: None,
            style: CodeBlockStyle::default(),
        }
    }

    /// Sets the language badge label (e.g. `"rust"`, `"wgsl"`, `"toml"`).
    #[must_use]
    pub fn language(mut self, language: impl Into<Cow<'a, str>>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Sets an optional filename in the header bar (e.g. `"src/main.rs"`).
    #[must_use]
    pub fn filename(mut self, filename: impl Into<Cow<'a, str>>) -> Self {
        self.filename = Some(filename.into());
        self
    }

    /// Enables or disables left gutter line numbers (default `true`).
    #[must_use]
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Displays copied confirmation state (`"Copied"` + checkmark icon).
    #[must_use]
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Attaches a copy button action ID to the header bar.
    #[must_use]
    pub fn on_copy(mut self, action: ActionId) -> Self {
        self.on_copy = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CodeBlockStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the code block into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_code_block_style(theme, self.style);
        let c = &theme.colors;
        let mut sections = Vec::new();

        if self.filename.is_some() || self.language.is_some() || self.on_copy.is_some() {
            let mut left_parts = Vec::new();
            if let Some(fname) = self.filename {
                left_parts.push(
                    Icon::new(IconKind::File)
                        .size(12.0)
                        .color(c.text_muted)
                        .build(arena, theme),
                );
                left_parts.push(text_mono(arena, fname, c.text, theme.type_scale.caption));
            }
            if let Some(lang) = self.language {
                left_parts.push(Badge::new(lang).tone(BadgeTone::Neutral).build(arena, theme));
            }
            let left = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(left_parts)
                .build(arena);

            let mut hdr_parts = vec![left];
            if let Some(copy_act) = self.on_copy {
                let ic = if self.copied {
                    IconKind::Check
                } else {
                    IconKind::Copy
                };
                let lbl = if self.copied { "Copied" } else { "Copy" };
                let fg = if self.copied {
                    c.success
                } else {
                    c.text_secondary
                };
                let copy_btn = div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(theme.space.sm)
                    .py(3.0)
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .on_click(copy_act)
                    .children([
                        Icon::new(ic).size(12.0).color(fg).build(arena, theme),
                        text_medium(arena, lbl, fg, theme.type_scale.caption),
                    ])
                    .build(arena);
                hdr_parts.push(copy_btn);
            }

            sections.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(theme.space.md)
                    .py(theme.space.xs)
                    .bg(s.header_bg)
                    .border(BORDER_W, s.border)
                    .children(hdr_parts)
                    .build(arena),
            );
        }

        let lines: Vec<NodeId> = self
            .code
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                let mut row_parts = Vec::new();
                if self.line_numbers {
                    let num = div()
                        .row()
                        .w(26.0)
                        .justify_end()
                        .child(text_mono(
                            arena,
                            format!("{}", idx + 1),
                            c.text_muted,
                            theme.type_scale.caption,
                        ))
                        .build(arena);
                    row_parts.push(num);
                }
                let content = if line.is_empty() { " " } else { line };
                row_parts.push(text_mono(
                    arena,
                    content,
                    c.text_secondary,
                    theme.type_scale.small,
                ));
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(theme.space.sm)
                    .children(row_parts)
                    .build(arena)
            })
            .collect();

        sections.push(
            div()
                .col()
                .w_full()
                .gap(3.0)
                .p(theme.space.md)
                .bg(s.bg)
                .children(lines)
                .build(arena),
        );

        div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip()
            .children(sections)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// TreeView
// ---------------------------------------------------------------------------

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
    pub fn leaf(label: impl Into<Cow<'a, str>>, on_click: ActionId) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            expanded: false,
            on_click,
            children: Vec::new(),
        }
    }

    /// Creates a branch/folder [`TreeNode`] containing `children`.
    #[must_use]
    pub fn branch(
        label: impl Into<Cow<'a, str>>,
        expanded: bool,
        on_click: ActionId,
        children: impl IntoIterator<Item = TreeNode<'a>>,
    ) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            expanded,
            on_click,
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
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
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
            .color(if node.selected { c.accent } else { c.text_muted })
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

    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.hover)
        .on_click(node.on_click)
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

// ---------------------------------------------------------------------------
// Steps (Multi-Step Wizard / Pipeline Progress)
// ---------------------------------------------------------------------------

/// Completion state of a single step inside [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepStatus {
    /// Step has completed successfully.
    Completed,
    /// Step is currently active.
    #[default]
    Current,
    /// Step has not started yet.
    Upcoming,
    /// Step encountered an error.
    Error,
}

/// Layout direction for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepsOrientation {
    /// Side-by-side horizontal progress stepper (default).
    #[default]
    Horizontal,
    /// Stacked vertical progress stepper.
    Vertical,
}

/// A single stage inside a [`Steps`] indicator.
#[derive(Debug, Clone)]
pub struct StepItem<'a> {
    /// Stage title.
    pub title: Cow<'a, str>,
    /// Optional concise description.
    pub description: Option<Cow<'a, str>>,
    /// Completion status of this stage.
    pub status: StepStatus,
    /// Optional click action to jump to this step.
    pub on_click: Option<ActionId>,
}

impl<'a> StepItem<'a> {
    /// Creates a new [`StepItem`] with `title` and `status`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, status: StepStatus) -> Self {
        Self {
            title: title.into(),
            description: None,
            status,
            on_click: None,
        }
    }

    /// Sets an optional description beneath the step title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attaches a click action ID to navigate to this step.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }
}

/// Per-instance style overrides for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StepsStyle {
    /// Override active/completed circle fill colour.
    pub active_bg: Option<Rgba>,
    /// Override active/completed foreground colour.
    pub active_fg: Option<Rgba>,
    /// Override connector track colour.
    pub track_color: Option<Rgba>,
}

/// Fully resolved visual properties for [`Steps`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStepsStyle {
    /// Fill colour for active/completed step badges.
    pub active_bg: Rgba,
    /// Foreground colour inside active/completed step badges.
    pub active_fg: Rgba,
    /// Connector track colour.
    pub track_color: Rgba,
}

/// Pure style-resolution function for [`Steps`].
#[must_use]
pub fn resolve_steps_style(theme: &EayTheme, overrides: StepsStyle) -> ResolvedStepsStyle {
    let c = &theme.colors;
    ResolvedStepsStyle {
        active_bg: overrides.active_bg.unwrap_or(c.accent),
        active_fg: overrides.active_fg.unwrap_or(c.on_accent),
        track_color: overrides.track_color.unwrap_or(c.border_strong),
    }
}

/// Multi-step progress tracker (`Horizontal` or `Vertical`) for onboarding flows,
/// release pipelines, and checkout wizards.
#[derive(Debug, Clone)]
pub struct Steps<'a> {
    items: Vec<StepItem<'a>>,
    orientation: StepsOrientation,
    style: StepsStyle,
}

impl<'a> Steps<'a> {
    /// Creates a new horizontal [`Steps`] bar from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = StepItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            orientation: StepsOrientation::Horizontal,
            style: StepsStyle::default(),
        }
    }

    /// Sets the layout orientation (`Horizontal` or `Vertical`).
    #[must_use]
    pub fn orientation(mut self, orientation: StepsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: StepsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the steps indicator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_steps_style(theme, self.style);
        let c = &theme.colors;
        let count = self.items.len();

        let mut children = Vec::new();
        for (idx, item) in self.items.into_iter().enumerate() {
            let (badge_bg, badge_border, badge_inner) = match item.status {
                StepStatus::Completed => (
                    s.active_bg,
                    s.active_bg,
                    Icon::new(IconKind::Check)
                        .size(12.0)
                        .color(s.active_fg)
                        .build(arena, theme),
                ),
                StepStatus::Current => (
                    c.elevated,
                    s.active_bg,
                    text_semibold(
                        arena,
                        format!("{}", idx + 1),
                        c.text,
                        theme.type_scale.caption,
                    ),
                ),
                StepStatus::Error => (
                    c.danger.with_alpha(0.16),
                    c.danger,
                    text_semibold(arena, "!", c.danger, theme.type_scale.caption),
                ),
                StepStatus::Upcoming => (
                    c.surface,
                    c.border_strong,
                    text_medium(
                        arena,
                        format!("{}", idx + 1),
                        c.text_muted,
                        theme.type_scale.caption,
                    ),
                ),
            };

            let circle = div()
                .row()
                .w(24.0)
                .h(24.0)
                .items_center()
                .justify_center()
                .bg(badge_bg)
                .border(
                    if item.status == StepStatus::Current {
                        FOCUS_RING_W
                    } else {
                        BORDER_W
                    },
                    badge_border,
                )
                .rounded(theme.radius.full)
                .child(badge_inner)
                .build(arena);

            let title_fg = match item.status {
                StepStatus::Upcoming => c.text_muted,
                StepStatus::Error => c.danger,
                StepStatus::Completed | StepStatus::Current => c.text,
            };
            let mut label_col = vec![text_semibold(
                arena,
                item.title,
                title_fg,
                theme.type_scale.small,
            )];
            if let Some(desc) = item.description {
                label_col.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
            }
            let labels = div().col().gap(2.0).children(label_col).build(arena);

            let mut step_node = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .px(theme.space.xs)
                .py(4.0)
                .rounded(theme.radius.sm)
                .children([circle, labels]);
            if let Some(act) = item.on_click {
                step_node = step_node.hover_bg(c.hover).on_click(act);
            }
            children.push(step_node.build(arena));

            if idx + 1 < count {
                let conn_col = if item.status == StepStatus::Completed {
                    s.active_bg
                } else {
                    s.track_color
                };
                match self.orientation {
                    StepsOrientation::Horizontal => {
                        children.push(div().grow(1.0).h(2.0).bg(conn_col).rounded(1.0).build(arena));
                    }
                    StepsOrientation::Vertical => {
                        children.push(
                            div()
                                .row()
                                .px(15.0)
                                .child(div().w(2.0).h(14.0).bg(conn_col).rounded(1.0).build(arena))
                                .build(arena),
                        );
                    }
                }
            }
        }

        match self.orientation {
            StepsOrientation::Horizontal => div()
                .row()
                .w_full()
                .items_center()
                .gap(theme.space.xs)
                .children(children)
                .build(arena),
            StepsOrientation::Vertical => div()
                .col()
                .w_full()
                .gap(2.0)
                .children(children)
                .build(arena),
        }
    }
}

// ---------------------------------------------------------------------------
// Timeline
// ---------------------------------------------------------------------------

/// Semantic status of a [`TimelineItem`] event dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineStatus {
    /// Neutral monochrome event.
    #[default]
    Neutral,
    /// Completed / healthy event (`success`).
    Completed,
    /// Highlighted active event (`accent`).
    Active,
    /// Warning event (`warning`).
    Warning,
    /// Failure / incident event (`danger`).
    Danger,
}

/// A single chronological event inside a [`Timeline`].
#[derive(Debug, Clone)]
pub struct TimelineItem<'a> {
    /// Event title.
    pub title: Cow<'a, str>,
    /// Timestamp or relative time caption (e.g. `"2m ago"`).
    pub timestamp: Cow<'a, str>,
    /// Optional event details.
    pub description: Option<Cow<'a, str>>,
    /// Semantic dot tone.
    pub status: TimelineStatus,
    /// Optional status badge label.
    pub badge: Option<Cow<'a, str>>,
}

impl<'a> TimelineItem<'a> {
    /// Creates a new [`TimelineItem`] with `title` and `timestamp`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, timestamp: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            timestamp: timestamp.into(),
            description: None,
            status: TimelineStatus::Neutral,
            badge: None,
        }
    }

    /// Sets an optional description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic dot status.
    #[must_use]
    pub fn status(mut self, status: TimelineStatus) -> Self {
        self.status = status;
        self
    }

    /// Attaches an optional trailing badge.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Per-instance style overrides for [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TimelineStyle {
    /// Override vertical connector line colour.
    pub line_color: Option<Rgba>,
    /// Override vertical spacing between events.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Timeline`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTimelineStyle {
    /// Connector spine colour.
    pub line_color: Rgba,
    /// Gap between consecutive timeline rows.
    pub gap: f32,
}

/// Pure style-resolution function for [`Timeline`].
#[must_use]
pub fn resolve_timeline_style(
    theme: &EayTheme,
    overrides: TimelineStyle,
) -> ResolvedTimelineStyle {
    ResolvedTimelineStyle {
        line_color: overrides.line_color.unwrap_or(theme.colors.border_strong),
        gap: overrides.gap.unwrap_or(theme.space.sm),
    }
}

/// Vertical activity & audit [`Timeline`] connecting chronological events along a spine.
#[derive(Debug, Clone)]
pub struct Timeline<'a> {
    items: Vec<TimelineItem<'a>>,
    style: TimelineStyle,
}

impl<'a> Timeline<'a> {
    /// Creates a new [`Timeline`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = TimelineItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: TimelineStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TimelineStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the timeline into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_timeline_style(theme, self.style);
        let c = &theme.colors;
        let count = self.items.len();

        let rows: Vec<NodeId> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| {
                let (dot_col, badge_tone) = match item.status {
                    TimelineStatus::Neutral => (c.text_muted, BadgeTone::Neutral),
                    TimelineStatus::Completed => (c.success, BadgeTone::Success),
                    TimelineStatus::Active => (c.accent, BadgeTone::Accent),
                    TimelineStatus::Warning => (c.warning, BadgeTone::Warning),
                    TimelineStatus::Danger => (c.danger, BadgeTone::Danger),
                };

                let dot = div()
                    .w(10.0)
                    .h(10.0)
                    .bg(dot_col)
                    .rounded(theme.radius.full)
                    .build(arena);
                let mut rail_parts = vec![dot];
                if idx + 1 < count {
                    rail_parts.push(
                        div()
                            .w(2.0)
                            .h(26.0)
                            .bg(s.line_color)
                            .rounded(1.0)
                            .build(arena),
                    );
                }
                let rail = div()
                    .col()
                    .w(16.0)
                    .items_center()
                    .gap(4.0)
                    .py(3.0)
                    .children(rail_parts)
                    .build(arena);

                let mut head_left = vec![text_semibold(
                    arena,
                    item.title,
                    c.text,
                    theme.type_scale.small,
                )];
                if let Some(b) = item.badge {
                    head_left.push(Badge::new(b).tone(badge_tone).build(arena, theme));
                }
                let head = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(theme.space.sm)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(theme.space.xs)
                            .children(head_left)
                            .build(arena),
                        text_mono(arena, item.timestamp, c.text_muted, theme.type_scale.caption),
                    ])
                    .build(arena);

                let mut body_parts = vec![head];
                if let Some(desc) = item.description {
                    body_parts.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                let body = div()
                    .col()
                    .grow(1.0)
                    .gap(3.0)
                    .children(body_parts)
                    .build(arena);

                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .children([rail, body])
                    .build(arena)
            })
            .collect();

        div().col().w_full().gap(s.gap).children(rows).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Rating
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Rating`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RatingStyle {
    /// Override active (filled) star colour.
    pub active_color: Option<Rgba>,
    /// Override inactive (empty) star colour.
    pub inactive_color: Option<Rgba>,
    /// Override spacing between stars.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Rating`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedRatingStyle {
    /// Filled star colour.
    pub active_color: Rgba,
    /// Unfilled star colour.
    pub inactive_color: Rgba,
    /// Spacing between stars in logical pixels.
    pub gap: f32,
}

/// Pure style-resolution function for [`Rating`].
#[must_use]
pub fn resolve_rating_style(theme: &EayTheme, overrides: RatingStyle) -> ResolvedRatingStyle {
    let c = &theme.colors;
    ResolvedRatingStyle {
        active_color: overrides.active_color.unwrap_or(c.warning),
        inactive_color: overrides.inactive_color.unwrap_or(c.border_strong),
        gap: overrides.gap.unwrap_or(4.0),
    }
}

/// Interactive GPU star [`Rating`] control (`1..=max`) rendered with SDF stars.
#[derive(Debug, Clone)]
pub struct Rating<'a> {
    value: usize,
    max: usize,
    size: ControlSize,
    label: Option<Cow<'a, str>>,
    show_value: bool,
    read_only: bool,
    on_select_base: Option<ActionId>,
    style: RatingStyle,
}

impl<'a> Rating<'a> {
    /// Creates a new [`Rating`] showing `value` filled stars out of `max`.
    #[must_use]
    pub fn new(value: usize, max: usize) -> Self {
        let clamped_max = max.clamp(1, 10);
        Self {
            value: value.min(clamped_max),
            max: clamped_max,
            size: ControlSize::Md,
            label: None,
            show_value: true,
            read_only: false,
            on_select_base: None,
            style: RatingStyle::default(),
        }
    }

    /// Sets the star size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets an optional leading label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows or hides the numeric readout (e.g. `"4 / 5"`).
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Disables click interaction when `true`.
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Dispatches `base + index` (`0..max`) when star `index + 1` is clicked.
    #[must_use]
    pub fn on_select_base(mut self, base: ActionId) -> Self {
        self.on_select_base = Some(base);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: RatingStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the star rating row into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_rating_style(theme, self.style);
        let c = &theme.colors;
        let star_px = match self.size {
            ControlSize::Sm => 14.0,
            ControlSize::Md => 18.0,
            ControlSize::Lg => 24.0,
        };

        let stars: Vec<NodeId> = (0..self.max)
            .map(|idx| {
                let filled = idx < self.value;
                let col = if filled {
                    s.active_color
                } else {
                    s.inactive_color
                };
                let icon = Icon::new(IconKind::Star)
                    .size(star_px)
                    .color(col)
                    .build(arena, theme);
                let mut cell = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .p(3.0)
                    .rounded(theme.radius.sm)
                    .child(icon);
                if !self.read_only {
                    cell = cell.hover_bg(c.hover);
                    if let Some(base) = self.on_select_base {
                        cell = cell.on_click(base + idx as u64);
                    }
                }
                cell.build(arena)
            })
            .collect();

        let mut parts = Vec::new();
        if let Some(lbl) = self.label {
            parts.push(text_medium(arena, lbl, c.text, theme.type_scale.small));
        }
        parts.push(
            div()
                .row()
                .items_center()
                .gap(s.gap)
                .children(stars)
                .build(arena),
        );
        if self.show_value {
            parts.push(text_mono(
                arena,
                format!("{} / {}", self.value, self.max),
                c.text_muted,
                theme.type_scale.caption,
            ));
        }

        div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(parts)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// ColorPicker
// ---------------------------------------------------------------------------

/// Formats an [`Rgba`] colour as an uppercase `#RRGGBB` hex string.
#[must_use]
pub fn format_rgba_hex(color: Rgba) -> String {
    let r = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// A named colour swatch inside a [`ColorPicker`].
#[derive(Debug, Clone)]
pub struct ColorSwatch<'a> {
    /// Human-readable swatch name (e.g. `"Zinc"`, `"Cobalt"`, `"Emerald"`).
    pub name: Cow<'a, str>,
    /// Swatch colour value.
    pub color: Rgba,
}

impl<'a> ColorSwatch<'a> {
    /// Creates a new [`ColorSwatch`].
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>, color: Rgba) -> Self {
        Self {
            name: name.into(),
            color,
        }
    }
}

/// Per-instance style overrides for [`ColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorPickerStyle {
    /// Override outer card background colour.
    pub bg: Option<Rgba>,
    /// Override outer card border colour.
    pub border: Option<Rgba>,
    /// Override swatch tile diameter in logical pixels.
    pub swatch_size: Option<f32>,
}

/// Fully resolved visual properties for [`ColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedColorPickerStyle {
    /// Outer container background.
    pub bg: Rgba,
    /// Outer container border.
    pub border: Rgba,
    /// Swatch square size in logical pixels.
    pub swatch_size: f32,
}

/// Pure style-resolution function for [`ColorPicker`].
#[must_use]
pub fn resolve_color_picker_style(
    theme: &EayTheme,
    overrides: ColorPickerStyle,
) -> ResolvedColorPickerStyle {
    let c = &theme.colors;
    ResolvedColorPickerStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        swatch_size: overrides.swatch_size.unwrap_or(28.0).max(18.0),
    }
}

/// Swatch-based [`ColorPicker`] displaying curated theme tokens, active selection ring,
/// and live uppercase `#RRGGBB` monospace readout.
#[derive(Debug, Clone)]
pub struct ColorPicker<'a> {
    swatches: Vec<ColorSwatch<'a>>,
    selected: usize,
    label: Option<Cow<'a, str>>,
    on_select_base: ActionId,
    style: ColorPickerStyle,
}

impl<'a> ColorPicker<'a> {
    /// Creates a new [`ColorPicker`] with `swatches`, active `selected` index, and `on_select_base`.
    #[must_use]
    pub fn new(
        swatches: impl IntoIterator<Item = ColorSwatch<'a>>,
        selected: usize,
        on_select_base: ActionId,
    ) -> Self {
        Self {
            swatches: swatches.into_iter().collect(),
            selected,
            label: None,
            on_select_base,
            style: ColorPickerStyle::default(),
        }
    }

    /// Sets an optional header label above the swatch grid.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ColorPickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the colour picker into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_color_picker_style(theme, self.style);
        let c = &theme.colors;
        let active = self.swatches.get(self.selected).or_else(|| self.swatches.first());

        let mut children = Vec::new();
        if let Some(lbl) = self.label {
            children.push(text_medium(arena, lbl, c.text, theme.type_scale.small));
        }

        if let Some(cur) = active {
            let preview_dot = div()
                .w(20.0)
                .h(20.0)
                .bg(cur.color)
                .border(BORDER_W, c.border_strong)
                .rounded(theme.radius.sm)
                .build(arena);
            let hex = format_rgba_hex(cur.color);
            let summary = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(theme.space.sm)
                .py(theme.space.xs)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(theme.space.xs)
                        .children([
                            preview_dot,
                            text_semibold(arena, cur.name.as_ref(), c.text, theme.type_scale.small),
                        ])
                        .build(arena),
                    text_mono(arena, hex, c.text_muted, theme.type_scale.caption),
                ])
                .build(arena);
            children.push(summary);
        }

        let tiles: Vec<NodeId> = self
            .swatches
            .iter()
            .enumerate()
            .map(|(idx, sw)| {
                let is_sel = idx == self.selected;
                let mut tile = div()
                    .row()
                    .w(s.swatch_size)
                    .h(s.swatch_size)
                    .items_center()
                    .justify_center()
                    .bg(sw.color)
                    .border(
                        if is_sel { FOCUS_RING_W } else { BORDER_W },
                        if is_sel { c.focus_ring } else { c.border_strong },
                    )
                    .rounded(theme.radius.sm)
                    .on_click(self.on_select_base + idx as u64);
                if is_sel {
                    let check_col = if (sw.color.r + sw.color.g + sw.color.b) > 1.65 {
                        Rgba::hex(0x09090B)
                    } else {
                        Rgba::hex(0xFAFAFA)
                    };
                    tile = tile.child(
                        Icon::new(IconKind::Check)
                            .size(12.0)
                            .color(check_col)
                            .build(arena, theme),
                    );
                }
                tile.build(arena)
            })
            .collect();

        children.push(
            div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(tiles)
                .build(arena),
        );

        div()
            .col()
            .gap(theme.space.sm)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.md)
            .children(children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Meter (Threshold-Aware Resource Gauge)
// ---------------------------------------------------------------------------

/// Tone mode for a [`Meter`] fill bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MeterTone {
    /// Automatically maps ratio (`<0.7` Accent, `0.7..0.9` Warning, `>=0.9` Danger).
    #[default]
    Auto,
    /// Neutral monochrome fill.
    Neutral,
    /// Theme accent fill.
    Accent,
    /// Semantic healthy fill (`success`).
    Success,
    /// Semantic caution fill (`warning`).
    Warning,
    /// Semantic critical fill (`danger`).
    Danger,
}

/// Resolves the concrete fill colour of a [`Meter`] for normalized `ratio` (`0.0..=1.0`).
#[must_use]
pub fn resolve_meter_tone(theme: &EayTheme, tone: MeterTone, ratio: f32) -> Rgba {
    let c = &theme.colors;
    let r = ratio.clamp(0.0, 1.0);
    match tone {
        MeterTone::Auto => {
            if r >= 0.90 {
                c.danger
            } else if r >= 0.70 {
                c.warning
            } else {
                c.success
            }
        }
        MeterTone::Neutral => c.text_secondary,
        MeterTone::Accent => c.accent,
        MeterTone::Success => c.success,
        MeterTone::Warning => c.warning,
        MeterTone::Danger => c.danger,
    }
}

/// Per-instance style overrides for [`Meter`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MeterStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override fill bar colour.
    pub fill_bg: Option<Rgba>,
    /// Override track height in logical pixels.
    pub height: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Meter`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedMeterStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Active fill bar colour.
    pub fill_bg: Rgba,
    /// Track thickness in logical pixels.
    pub height: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Meter`].
#[must_use]
pub fn resolve_meter_style(
    theme: &EayTheme,
    tone: MeterTone,
    ratio: f32,
    overrides: MeterStyle,
) -> ResolvedMeterStyle {
    ResolvedMeterStyle {
        track_bg: overrides.track_bg.unwrap_or(theme.colors.elevated),
        fill_bg: overrides
            .fill_bg
            .unwrap_or_else(|| resolve_meter_tone(theme, tone, ratio)),
        height: overrides.height.unwrap_or(8.0).max(4.0),
        radius: overrides.radius.unwrap_or(theme.radius.full),
    }
}

/// Threshold-aware resource usage [`Meter`] (CPU, VRAM, Storage quota) with
/// label, formatted value readout, and optional discrete segments.
#[derive(Debug, Clone)]
pub struct Meter<'a> {
    label: Cow<'a, str>,
    value: f32,
    max: f32,
    unit: Option<Cow<'a, str>>,
    width: f32,
    segments: Option<usize>,
    tone: MeterTone,
    style: MeterStyle,
}

impl<'a> Meter<'a> {
    /// Creates a new [`Meter`] showing `value` out of `max`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, value: f32, max: f32) -> Self {
        Self {
            label: label.into(),
            value,
            max: max.max(0.0001),
            unit: None,
            width: 300.0,
            segments: None,
            tone: MeterTone::Auto,
            style: MeterStyle::default(),
        }
    }

    /// Sets an optional unit suffix (e.g. `"GB"`, `"%"`, `"ms"`).
    #[must_use]
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Sets the track width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Renders the track as `segments` discrete cells (e.g. `10` or `12`).
    #[must_use]
    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = Some(segments.clamp(2, 24));
        self
    }

    /// Sets the semantic tone mode (default [`MeterTone::Auto`]).
    #[must_use]
    pub fn tone(mut self, tone: MeterTone) -> Self {
        self.tone = tone;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: MeterStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the meter into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let ratio = (self.value / self.max).clamp(0.0, 1.0);
        let s = resolve_meter_style(theme, self.tone, ratio, self.style);
        let c = &theme.colors;

        let value_str = match self.unit {
            Some(ref u) => format!("{:.1} / {:.1} {u}", self.value, self.max),
            None => format!("{}%", (ratio * 100.0).round() as u32),
        };
        let header = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .children([
                text_medium(arena, self.label, c.text, theme.type_scale.small),
                text_mono(arena, value_str, c.text_muted, theme.type_scale.caption),
            ])
            .build(arena);

        let track = if let Some(seg_count) = self.segments {
            let filled = (ratio * seg_count as f32).round() as usize;
            let gap = 3.0;
            let seg_w = ((self.width - gap * (seg_count.saturating_sub(1)) as f32)
                / seg_count as f32)
                .max(4.0);
            let segs: Vec<NodeId> = (0..seg_count)
                .map(|i| {
                    div()
                        .w(seg_w)
                        .h(s.height)
                        .bg(if i < filled { s.fill_bg } else { s.track_bg })
                        .border(BORDER_W, c.border)
                        .rounded(2.0)
                        .build(arena)
                })
                .collect();
            div().row().w(self.width).gap(gap).children(segs).build(arena)
        } else {
            let fill_w = (self.width * ratio).max(if ratio > 0.0 { 4.0 } else { 0.0 });
            let fill = div()
                .w(fill_w)
                .h(s.height)
                .bg(s.fill_bg)
                .rounded(s.radius)
                .build(arena);
            div()
                .row()
                .w(self.width)
                .h(s.height)
                .bg(s.track_bg)
                .border(BORDER_W, c.border)
                .rounded(s.radius)
                .clip()
                .child(fill)
                .build(arena)
        };

        div()
            .col()
            .gap(theme.space.xs)
            .children([header, track])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_should_support_all_four_sides_and_scrim_dismissal() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        for side in [
            SheetSide::Left,
            SheetSide::Right,
            SheetSide::Top,
            SheetSide::Bottom,
        ] {
            let child = text(&mut arena, "Body", t.colors.text, 13.0);
            let node = Sheet::new("Inspector", 42)
                .side(side)
                .description("Slide-over panel")
                .child(child)
                .build(&mut arena, &t);
            assert!(arena.nodes[node].style.position_absolute);
            assert_eq!(arena.nodes[node].style.z_index, SHEET_Z_INDEX);
            assert_eq!(arena.nodes[arena.nodes[node].children[0]].on_click, Some(42));
        }
    }

    #[test]
    fn code_block_tree_view_steps_timeline_rating_color_picker_and_meter_should_build() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let cb = CodeBlock::new("fn main() {\n    println!(\"eayui\");\n}")
            .filename("main.rs")
            .language("rust")
            .on_copy(10)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[cb].children.len(), 2);

        let tv = TreeView::new([TreeNode::branch(
            "crates",
            true,
            11,
            [TreeNode::leaf("lib.rs", 12).selected(true).badge("rs")],
        )])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[tv].children.len(), 2);

        let st = Steps::new([
            StepItem::new("Design", StepStatus::Completed).on_click(20),
            StepItem::new("Build", StepStatus::Current).on_click(21),
            StepItem::new("Deploy", StepStatus::Upcoming).on_click(22),
        ])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[st].children.len(), 5);

        let tl = Timeline::new([
            TimelineItem::new("WASM Published", "2m ago")
                .status(TimelineStatus::Completed)
                .badge("v0.10"),
            TimelineItem::new("Shader Warmup", "1m ago").status(TimelineStatus::Active),
        ])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[tl].children.len(), 2);

        let rt = Rating::new(4, 5)
            .label("Quality")
            .on_select_base(30)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[rt].children.len(), 3);

        let cp = ColorPicker::new(
            [
                ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
            ],
            0,
            40,
        )
        .label("Accent")
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[cp].children.len(), 3);
        assert_eq!(format_rgba_hex(Rgba::hex(0x3B82F6)), "#3B82F6");

        let m_ok = resolve_meter_tone(&t, MeterTone::Auto, 0.45);
        let m_warn = resolve_meter_tone(&t, MeterTone::Auto, 0.78);
        let m_crit = resolve_meter_tone(&t, MeterTone::Auto, 0.95);
        assert_eq!(m_ok, t.colors.success);
        assert_eq!(m_warn, t.colors.warning);
        assert_eq!(m_crit, t.colors.danger);

        let meter = Meter::new("VRAM", 6.4, 8.0)
            .unit("GB")
            .segments(10)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[meter].children.len(), 2);
    }
}
