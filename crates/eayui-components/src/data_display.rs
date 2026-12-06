//! Data and display components: [`Avatar`], [`Skeleton`], and [`DataTable`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, ControlSize};

/// Default diameter/side lengths for [`Avatar`] per [`ControlSize`].
const AVATAR_SIZE_SM: f32 = 28.0;
const AVATAR_SIZE_MD: f32 = 36.0;
const AVATAR_SIZE_LG: f32 = 48.0;

// ---------------------------------------------------------------------------
// Avatar
// ---------------------------------------------------------------------------

/// Shape of an [`Avatar`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarShape {
    /// Circular badge (`radius.full`).
    #[default]
    Circle,
    /// Rounded-square badge (`radius.md`).
    RoundedSquare,
}

/// Optional presence/status dot rendered on the corner of an [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarStatus {
    /// Active / online (`theme.colors.success`).
    Online,
    /// Idle / away (`theme.colors.warning`).
    Away,
    /// Busy / do not disturb (`theme.colors.danger`).
    Busy,
    /// Offline / inactive (`theme.colors.text_muted`).
    Offline,
}

/// Extracts up to two uppercase initials from a display name or handle.
#[must_use]
pub fn avatar_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().filter(|w| !w.is_empty()).collect();
    match words.as_slice() {
        [] => "?".to_string(),
        [single] => single
            .chars()
            .take(2)
            .flat_map(char::to_uppercase)
            .collect(),
        [first, .., last] => {
            let mut out = String::with_capacity(2);
            if let Some(c) = first.chars().next() {
                out.extend(c.to_uppercase());
            }
            if let Some(c) = last.chars().next() {
                out.extend(c.to_uppercase());
            }
            out
        }
    }
}

/// Per-instance style overrides for [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AvatarStyle {
    /// Override avatar background colour.
    pub bg: Option<Rgba>,
    /// Override initials text colour.
    pub fg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override side length in logical pixels.
    pub size: Option<f32>,
    /// Override initials font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Avatar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAvatarStyle {
    /// Background fill colour.
    pub bg: Rgba,
    /// Initials text colour.
    pub fg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Side length in logical pixels.
    pub size: f32,
    /// Initials font size in logical pixels.
    pub font_size: f32,
    /// Status dot colour when `status` is `Some(_)`.
    pub status_color: Option<Rgba>,
    /// Status dot diameter in logical pixels.
    pub status_size: f32,
}

/// Pure style-resolution function for [`Avatar`].
#[must_use]
pub fn resolve_avatar_style(
    theme: &EayTheme,
    size: ControlSize,
    shape: AvatarShape,
    status: Option<AvatarStatus>,
    overrides: AvatarStyle,
) -> ResolvedAvatarStyle {
    let c = &theme.colors;
    let (default_size, default_font, status_size) = match size {
        ControlSize::Sm => (AVATAR_SIZE_SM, theme.type_scale.caption, 8.0),
        ControlSize::Md => (AVATAR_SIZE_MD, theme.type_scale.small, 10.0),
        ControlSize::Lg => (AVATAR_SIZE_LG, theme.type_scale.label, 12.0),
    };

    let default_radius = match shape {
        AvatarShape::Circle => theme.radius.full,
        AvatarShape::RoundedSquare => theme.radius.md,
    };

    let status_color = status.map(|st| match st {
        AvatarStatus::Online => c.success,
        AvatarStatus::Away => c.warning,
        AvatarStatus::Busy => c.danger,
        AvatarStatus::Offline => c.text_muted,
    });

    ResolvedAvatarStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        fg: overrides.fg.unwrap_or(c.text),
        border: overrides.border.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(default_radius),
        size: overrides.size.unwrap_or(default_size),
        font_size: overrides.font_size.unwrap_or(default_font),
        status_color,
        status_size,
    }
}

/// Circular or rounded-square initials badge with optional semantic status dot.
#[derive(Debug, Clone)]
pub struct Avatar<'a> {
    name: Cow<'a, str>,
    size: ControlSize,
    shape: AvatarShape,
    status: Option<AvatarStatus>,
    style: AvatarStyle,
}

impl<'a> Avatar<'a> {
    /// Creates a new [`Avatar`] deriving initials from `name`.
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            size: ControlSize::Md,
            shape: AvatarShape::Circle,
            status: None,
            style: AvatarStyle::default(),
        }
    }

    /// Sets the avatar size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the avatar shape (`Circle` or `RoundedSquare`).
    #[must_use]
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    /// Attaches a semantic status indicator dot.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AvatarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the avatar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_avatar_style(theme, self.size, self.shape, self.status, self.style);
        let initials = avatar_initials(self.name.as_ref());
        let txt = text(arena, initials, s.fg, s.font_size);

        let mut badge = div()
            .row()
            .items_center()
            .justify_center()
            .w(s.size)
            .h(s.size)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .child(txt);

        if let Some(st_color) = s.status_color {
            let dot = div()
                .absolute()
                .inset(None, Some(0.0), Some(0.0), None)
                .w(s.status_size)
                .h(s.status_size)
                .bg(st_color)
                .border(BORDER_W, theme.colors.canvas)
                .rounded(theme.radius.full)
                .build(arena);
            badge = badge.child(dot);
        }

        badge.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Skeleton
// ---------------------------------------------------------------------------

/// Preset shape for a [`Skeleton`] loading placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkeletonShape {
    /// Rectangular content block (`radius.md`).
    #[default]
    Block,
    /// Thin text-line placeholder (`radius.sm`).
    Line,
    /// Circular avatar/icon placeholder (`radius.full`).
    Circle,
}

/// Per-instance style overrides for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SkeletonStyle {
    /// Override placeholder fill colour (defaults to `theme.colors.elevated`).
    pub bg: Option<Rgba>,
    /// Override optional subtle border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Skeleton`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSkeletonStyle {
    /// Placeholder fill colour.
    pub bg: Rgba,
    /// Optional subtle border colour.
    pub border: Option<Rgba>,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Skeleton`].
#[must_use]
pub fn resolve_skeleton_style(
    theme: &EayTheme,
    shape: SkeletonShape,
    overrides: SkeletonStyle,
) -> ResolvedSkeletonStyle {
    let default_radius = match shape {
        SkeletonShape::Block => theme.radius.md,
        SkeletonShape::Line => theme.radius.sm,
        SkeletonShape::Circle => theme.radius.full,
    };
    ResolvedSkeletonStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border,
        radius: overrides.radius.unwrap_or(default_radius),
    }
}

/// Loading placeholder block, line, or circle using `theme.colors.elevated`.
#[derive(Debug, Clone, Copy)]
pub struct Skeleton {
    shape: SkeletonShape,
    width: f32,
    height: f32,
    style: SkeletonStyle,
}

impl Skeleton {
    /// Creates a rectangular block [`Skeleton`] with explicit `width` and `height`.
    #[must_use]
    pub fn block(width: f32, height: f32) -> Self {
        Self {
            shape: SkeletonShape::Block,
            width: width.max(4.0),
            height: height.max(4.0),
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a text-line [`Skeleton`] with `width` and default `12px` height.
    #[must_use]
    pub fn line(width: f32) -> Self {
        Self {
            shape: SkeletonShape::Line,
            width: width.max(8.0),
            height: 12.0,
            style: SkeletonStyle::default(),
        }
    }

    /// Creates a circular [`Skeleton`] with `diameter`.
    #[must_use]
    pub fn circle(diameter: f32) -> Self {
        let d = diameter.max(8.0);
        Self {
            shape: SkeletonShape::Circle,
            width: d,
            height: d,
            style: SkeletonStyle::default(),
        }
    }

    /// Overrides the placeholder height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(4.0);
        self
    }

    /// Overrides the corner radius in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.style.radius = Some(radius);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SkeletonStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the skeleton node into `arena` with subtle live shimmer modulation.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_skeleton_style(theme, self.shape, self.style);
        arena.wants_continuous_frame = true;
        // Smooth sine shimmer between `bg` and `theme.colors.hover` (inspired by eay-workspace Shimmer).
        let pulse = ((arena.elapsed_secs * 2.6).sin() * 0.5 + 0.5) * 0.55;
        let hi = theme.colors.hover;
        let shimmer_bg = Rgba {
            r: s.bg.r + (hi.r - s.bg.r) * pulse,
            g: s.bg.g + (hi.g - s.bg.g) * pulse,
            b: s.bg.b + (hi.b - s.bg.b) * pulse,
            a: s.bg.a,
        };
        let mut node = div()
            .w(self.width)
            .h(self.height)
            .bg(shimmer_bg)
            .rounded(s.radius);
        if let Some(border) = s.border {
            node = node.border(BORDER_W, border);
        }
        node.build(arena)
    }
}

// ---------------------------------------------------------------------------
// DataTable
// ---------------------------------------------------------------------------

/// Horizontal alignment of a [`DataTable`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColumnAlign {
    /// Align text to the left edge.
    #[default]
    Left,
    /// Center-align text within the cell.
    Center,
    /// Align text to the right edge (e.g. numeric columns).
    Right,
}

/// Column specification for [`DataTable`].
#[derive(Debug, Clone)]
pub struct TableColumn<'a> {
    /// Column header text.
    pub header: Cow<'a, str>,
    /// Horizontal cell alignment.
    pub align: ColumnAlign,
    /// Optional fixed width in logical pixels (defaults to `flex_grow = 1.0`).
    pub width: Option<f32>,
}

impl<'a> TableColumn<'a> {
    /// Creates a left-aligned flexible [`TableColumn`].
    #[must_use]
    pub fn new(header: impl Into<Cow<'a, str>>) -> Self {
        Self {
            header: header.into(),
            align: ColumnAlign::Left,
            width: None,
        }
    }

    /// Sets the horizontal alignment of this column.
    #[must_use]
    pub fn align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets a fixed width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(24.0));
        self
    }
}

/// A single data row inside a [`DataTable`].
#[derive(Debug, Clone)]
pub struct TableRow<'a> {
    /// Cell strings corresponding to each [`TableColumn`].
    pub cells: Vec<Cow<'a, str>>,
    /// Optional action dispatched when this row is clicked.
    pub on_click: Option<ActionId>,
}

impl<'a> TableRow<'a> {
    /// Creates a [`TableRow`] from an iterator of cell strings.
    #[must_use]
    pub fn new<I, S>(cells: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'a, str>>,
    {
        Self {
            cells: cells.into_iter().map(Into::into).collect(),
            on_click: None,
        }
    }

    /// Attaches a click action ID to this row.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }
}

/// Computes resolved pixel widths for `columns` inside `total_width`.
///
/// Columns with explicit `width` keep their width; remaining space is split
/// evenly across flexible (`width == None`) columns with a minimum of `48.0`.
#[must_use]
pub fn resolve_column_widths(columns: &[TableColumn<'_>], total_width: f32) -> Vec<f32> {
    let mut fixed_sum = 0.0_f32;
    let mut flex_count = 0usize;
    for col in columns {
        if let Some(w) = col.width {
            fixed_sum += w;
        } else {
            flex_count += 1;
        }
    }
    let flex_w = if flex_count > 0 {
        ((total_width - fixed_sum) / flex_count as f32).max(48.0)
    } else {
        0.0
    };
    columns
        .iter()
        .map(|col| col.width.unwrap_or(flex_w))
        .collect()
}

/// Per-instance style overrides for [`DataTable`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DataTableStyle {
    /// Override table outer background colour.
    pub bg: Option<Rgba>,
    /// Override header row background colour.
    pub header_bg: Option<Rgba>,
    /// Override header label text colour.
    pub header_fg: Option<Rgba>,
    /// Override alternating striped row background colour.
    pub stripe_bg: Option<Rgba>,
    /// Override row hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override table and row divider border colour.
    pub border: Option<Rgba>,
    /// Override data cell text colour.
    pub fg: Option<Rgba>,
    /// Override outer corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override cell horizontal padding in logical pixels.
    pub cell_pad_x: Option<f32>,
    /// Override cell vertical padding in logical pixels.
    pub cell_pad_y: Option<f32>,
}

/// Fully resolved visual properties for [`DataTable`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDataTableStyle {
    /// Outer container background colour.
    pub bg: Rgba,
    /// Header row background colour.
    pub header_bg: Rgba,
    /// Header label text colour.
    pub header_fg: Rgba,
    /// Alternating striped row background colour.
    pub stripe_bg: Rgba,
    /// Row hover background colour.
    pub hover_bg: Rgba,
    /// Border and row divider colour.
    pub border: Rgba,
    /// Cell text colour.
    pub fg: Rgba,
    /// Outer corner radius in logical pixels.
    pub radius: f32,
    /// Cell horizontal padding in logical pixels.
    pub cell_pad_x: f32,
    /// Cell vertical padding in logical pixels.
    pub cell_pad_y: f32,
}

/// Pure style-resolution function for [`DataTable`].
#[must_use]
pub fn resolve_data_table_style(
    theme: &EayTheme,
    overrides: DataTableStyle,
) -> ResolvedDataTableStyle {
    let c = &theme.colors;
    ResolvedDataTableStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_bg: overrides.header_bg.unwrap_or(c.elevated),
        header_fg: overrides.header_fg.unwrap_or(c.text_secondary),
        stripe_bg: overrides.stripe_bg.unwrap_or(c.canvas),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        fg: overrides.fg.unwrap_or(c.text),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        cell_pad_x: overrides.cell_pad_x.unwrap_or(theme.space.md),
        cell_pad_y: overrides.cell_pad_y.unwrap_or(theme.space.sm),
    }
}

/// Structured table with typed columns, styled header row, striped/hoverable rows, and empty state.
#[derive(Debug, Clone)]
pub struct DataTable<'a> {
    columns: Vec<TableColumn<'a>>,
    rows: Vec<TableRow<'a>>,
    striped: bool,
    empty_message: Cow<'a, str>,
    style: DataTableStyle,
}

impl<'a> DataTable<'a> {
    /// Creates a new [`DataTable`] with `columns` and `rows`.
    #[must_use]
    pub fn new(
        columns: impl IntoIterator<Item = TableColumn<'a>>,
        rows: impl IntoIterator<Item = TableRow<'a>>,
    ) -> Self {
        Self {
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            striped: true,
            empty_message: Cow::Borrowed("No records found."),
            style: DataTableStyle::default(),
        }
    }

    /// Toggles alternating row background striping (default `true`).
    #[must_use]
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Sets the message displayed when `rows` is empty.
    #[must_use]
    pub fn empty_message(mut self, message: impl Into<Cow<'a, str>>) -> Self {
        self.empty_message = message.into();
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: DataTableStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the data table node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_data_table_style(theme, self.style);

        let build_cell = |arena: &mut UiArena,
                          content: &str,
                          color: Rgba,
                          font_size: f32,
                          col: &TableColumn<'_>|
         -> NodeId {
            let txt = text(arena, content, color, font_size);
            let mut cell = div().row().px(s.cell_pad_x).py(s.cell_pad_y);
            if let Some(w) = col.width {
                cell = cell.w(w);
            } else {
                cell = cell.grow(1.0);
            }
            match col.align {
                ColumnAlign::Left => cell.child(txt).build(arena),
                ColumnAlign::Center => cell
                    .child(div().grow(1.0).build(arena))
                    .child(txt)
                    .child(div().grow(1.0).build(arena))
                    .build(arena),
                ColumnAlign::Right => cell
                    .child(div().grow(1.0).build(arena))
                    .child(txt)
                    .build(arena),
            }
        };

        let header_cells: Vec<NodeId> = self
            .columns
            .iter()
            .map(|col| {
                build_cell(
                    arena,
                    col.header.as_ref(),
                    s.header_fg,
                    theme.type_scale.caption,
                    col,
                )
            })
            .collect();

        let header_row = div()
            .row()
            .bg(s.header_bg)
            .border(BORDER_W, s.border)
            .children(header_cells)
            .build(arena);

        let mut table_children = vec![header_row];

        if self.rows.is_empty() {
            let empty_txt = text(
                arena,
                self.empty_message,
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let empty_box = div()
                .row()
                .p(theme.space.lg)
                .child(div().grow(1.0).build(arena))
                .child(empty_txt)
                .child(div().grow(1.0).build(arena))
                .build(arena);
            table_children.push(empty_box);
        } else {
            for (row_idx, row) in self.rows.into_iter().enumerate() {
                let row_bg = if self.striped && row_idx % 2 == 1 {
                    s.stripe_bg
                } else {
                    s.bg
                };

                let row_cells: Vec<NodeId> = self
                    .columns
                    .iter()
                    .enumerate()
                    .map(|(col_idx, col)| {
                        let cell_str = row.cells.get(col_idx).map(Cow::as_ref).unwrap_or("");
                        build_cell(arena, cell_str, s.fg, theme.type_scale.small, col)
                    })
                    .collect();

                let mut row_builder = div()
                    .row()
                    .bg(row_bg)
                    .hover_bg(s.hover_bg)
                    .border(BORDER_W, s.border)
                    .children(row_cells);

                if let Some(action) = row.on_click {
                    row_builder = row_builder.on_click(action);
                }

                table_children.push(row_builder.build(arena));
            }
        }

        div()
            .col()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip()
            .children(table_children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_initials_should_handle_single_multi_and_empty_names() {
        assert_eq!(avatar_initials("Ada Lovelace"), "AL");
        assert_eq!(avatar_initials("Grace Brewster Hopper"), "GH");
        assert_eq!(avatar_initials("rust"), "RU");
        assert_eq!(avatar_initials("   "), "?");
    }

    #[test]
    fn avatar_style_should_resolve_shape_and_status_dot() {
        let t = EayTheme::dark();
        let circle = resolve_avatar_style(
            &t,
            ControlSize::Md,
            AvatarShape::Circle,
            Some(AvatarStatus::Online),
            AvatarStyle::default(),
        );
        assert_eq!(circle.radius, t.radius.full);
        assert_eq!(circle.status_color, Some(t.colors.success));

        let square = resolve_avatar_style(
            &t,
            ControlSize::Lg,
            AvatarShape::RoundedSquare,
            Some(AvatarStatus::Busy),
            AvatarStyle::default(),
        );
        assert_eq!(square.radius, t.radius.md);
        assert_eq!(square.status_color, Some(t.colors.danger));
    }

    #[test]
    fn skeleton_should_use_elevated_fill_and_shape_radii() {
        let t = EayTheme::dark();
        let circle = resolve_skeleton_style(&t, SkeletonShape::Circle, SkeletonStyle::default());
        assert_eq!(circle.bg, t.colors.elevated);
        assert_eq!(circle.radius, t.radius.full);

        let line = resolve_skeleton_style(&t, SkeletonShape::Line, SkeletonStyle::default());
        assert_eq!(line.radius, t.radius.sm);
    }

    #[test]
    fn data_table_should_resolve_column_widths_and_render_empty_state() {
        let cols = [
            TableColumn::new("Name").width(120.0),
            TableColumn::new("Role"),
            TableColumn::new("Latency").align(ColumnAlign::Right),
        ];
        let widths = resolve_column_widths(&cols, 520.0);
        assert_eq!(widths, vec![120.0, 200.0, 200.0]);

        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let empty = DataTable::new(cols, Vec::<TableRow<'_>>::new())
            .empty_message("Nothing here")
            .build(&mut arena, &t);
        // Header + empty state box = 2 children
        assert_eq!(arena.nodes[empty].children.len(), 2);
    }
}
