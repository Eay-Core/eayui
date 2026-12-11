use crate::BORDER_W;
use eayui_core::{EayTheme, NodeId, ScrollId, UiArena, div};

// ---------------------------------------------------------------------------
// GridView (GridView.count / GridView.extent)
// ---------------------------------------------------------------------------

/// Column sizing delegate for [`GridView`] (mirrors Flutter's `SliverGridDelegate`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridDelegate {
    /// Fixed number of equal-width columns (`GridView::count`).
    FixedCount(usize),
    /// Responsive columns constrained by a maximum tile width (`GridView::extent`).
    MaxCrossAxisExtent(f32),
}

/// Computes the resolved column count for `available_width` under `delegate`.
#[must_use]
pub fn compute_grid_column_count(
    available_width: f32,
    delegate: GridDelegate,
    cross_axis_spacing: f32,
) -> usize {
    match delegate {
        GridDelegate::FixedCount(cols) => cols.max(1),
        GridDelegate::MaxCrossAxisExtent(max_extent) => {
            let w = available_width.max(1.0);
            let ext = max_extent.max(24.0);
            let gap = cross_axis_spacing.max(0.0);
            ((w + gap) / (ext + gap)).ceil().max(1.0) as usize
        }
    }
}

/// Flutter-inspired 2D scrollable grid supporting fixed-count (`GridView::count`)
/// and max-tile-extent (`GridView::extent`) layouts.
pub struct GridView {
    delegate: GridDelegate,
    children: Vec<NodeId>,
    main_axis_spacing: f32,
    cross_axis_spacing: f32,
    padding: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    scroll_id: Option<ScrollId>,
    bordered: bool,
}

impl GridView {
    /// Creates a [`GridView`] with a fixed number of equal-width columns.
    #[must_use]
    pub fn count(columns: usize, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self::with_delegate(GridDelegate::FixedCount(columns.max(1)), children)
    }

    /// Creates a responsive [`GridView`] where each tile is at most `max_cross_axis_extent` wide.
    #[must_use]
    pub fn extent(max_cross_axis_extent: f32, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self::with_delegate(
            GridDelegate::MaxCrossAxisExtent(max_cross_axis_extent.max(32.0)),
            children,
        )
    }

    fn with_delegate(delegate: GridDelegate, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            delegate,
            children: children.into_iter().collect(),
            main_axis_spacing: 10.0,
            cross_axis_spacing: 10.0,
            padding: None,
            width: None,
            height: None,
            scroll_id: None,
            bordered: true,
        }
    }

    /// Sets uniform horizontal and vertical grid spacing in logical pixels.
    #[must_use]
    pub fn spacing(mut self, gap: f32) -> Self {
        let g = gap.max(0.0);
        self.main_axis_spacing = g;
        self.cross_axis_spacing = g;
        self
    }

    /// Sets vertical spacing between grid rows in logical pixels.
    #[must_use]
    pub fn main_axis_spacing(mut self, gap: f32) -> Self {
        self.main_axis_spacing = gap.max(0.0);
        self
    }

    /// Sets horizontal spacing between grid columns in logical pixels.
    #[must_use]
    pub fn cross_axis_spacing(mut self, gap: f32) -> Self {
        self.cross_axis_spacing = gap.max(0.0);
        self
    }

    /// Sets inner grid padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(60.0));
        self
    }

    /// Sets an explicit viewport height in logical pixels (combine with `.scroll_id(...)`).
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(60.0));
        self
    }

    /// Enables vertical wheel scrolling with persistent state keyed by `scroll_id`.
    #[must_use]
    pub fn scroll_id(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Enables or disables container background and border styling.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds the [`GridView`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let pad = self.padding.unwrap_or(theme.space.sm);
        let avail_w = self.width.unwrap_or(arena.viewport_width).max(60.0) - pad * 2.0;
        let cols = compute_grid_column_count(avail_w, self.delegate, self.cross_axis_spacing);

        let mut rows = Vec::new();
        let mut iter = self.children.into_iter();
        loop {
            let chunk: Vec<NodeId> = iter.by_ref().take(cols).collect();
            if chunk.is_empty() {
                break;
            }
            let mut cells = Vec::with_capacity(cols);
            for child in chunk {
                cells.push(
                    div()
                        .col()
                        .grow(1.0)
                        .basis_0()
                        .min_w(0.0)
                        .child(child)
                        .build(arena),
                );
            }
            while cells.len() < cols {
                cells.push(div().grow(1.0).basis_0().min_w(0.0).build(arena));
            }
            rows.push(
                div()
                    .row()
                    .w_full()
                    .gap(self.cross_axis_spacing)
                    .children(cells)
                    .build(arena),
            );
        }

        let mut container = div().col().gap(self.main_axis_spacing).p(pad);
        if let Some(w) = self.width {
            container = container.w(w);
        } else {
            container = container.w_full();
        }
        if let Some(h) = self.height {
            container = container.h(h);
        }
        if self.bordered {
            container = container
                .bg(theme.colors.canvas)
                .border(BORDER_W, theme.colors.border)
                .rounded(theme.radius.md);
        }
        if let Some(sid) = self.scroll_id {
            container = container.scroll_y(sid);
        }
        container.children(rows).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Wrap (Auto-Wrapping Flow Layout)
// ---------------------------------------------------------------------------

/// Main-axis line alignment for [`Wrap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WrapAlignment {
    /// Pack items at the start of each line (default).
    #[default]
    Start,
    /// Center items horizontally within each line.
    Center,
    /// Pack items at the end of each line.
    End,
    /// Distribute space evenly between items on each line.
    SpaceBetween,
}

/// Cross-axis item alignment inside each wrapped line of [`Wrap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WrapCrossAlignment {
    /// Align items to the top of each line.
    Start,
    /// Vertically center items within each line (default).
    #[default]
    Center,
    /// Align items to the bottom of each line.
    End,
}

/// Flutter-inspired multi-line flow layout that automatically wraps children
/// onto new runs when they exceed the container width.
pub struct Wrap {
    children: Vec<NodeId>,
    spacing: f32,
    alignment: WrapAlignment,
    cross_alignment: WrapCrossAlignment,
    width: Option<f32>,
    padding: f32,
}

impl Wrap {
    /// Creates a new [`Wrap`] flow container over `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            spacing: 8.0,
            alignment: WrapAlignment::Start,
            cross_alignment: WrapCrossAlignment::Center,
            width: None,
            padding: 0.0,
        }
    }

    /// Sets gap spacing between wrapped children in logical pixels.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Sets main-axis line alignment (`Start`, `Center`, `End`, `SpaceBetween`).
    #[must_use]
    pub fn alignment(mut self, alignment: WrapAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Sets cross-axis alignment inside each line.
    #[must_use]
    pub fn cross_alignment(mut self, cross_alignment: WrapCrossAlignment) -> Self {
        self.cross_alignment = cross_alignment;
        self
    }

    /// Constrains the wrapping container to an explicit logical width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Sets uniform inner padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    /// Builds the multi-line wrapping container into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        let mut node = div().row().wrap().gap(self.spacing).p(self.padding);
        node = match self.alignment {
            WrapAlignment::Start => node.justify_start(),
            WrapAlignment::Center => node.justify_center(),
            WrapAlignment::End => node.justify_end(),
            WrapAlignment::SpaceBetween => node.justify_between(),
        };
        node = match self.cross_alignment {
            WrapCrossAlignment::Start => node.items_start(),
            WrapCrossAlignment::Center => node.items_center(),
            WrapCrossAlignment::End => node.items_end(),
        };
        if let Some(w) = self.width {
            node = node.w(w);
        } else {
            node = node.w_full();
        }
        node.children(self.children).build(arena)
    }
}
