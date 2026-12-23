use crate::text::TextLayout;
use crate::theme::Rgba;
pub(crate) mod transform;
pub use arena_motion::step_spring;
pub use state_scope::WIDGET_STATE_IDLE_SECS;

/// Index of a node inside [`UiArena::nodes`].
pub type NodeId = usize;
/// Application-defined action identifier dispatched on pointer click.
pub type ActionId = u64;
/// Stable identifier for persisting scroll offsets across frames.
pub type ScrollId = u64;

/// Flexbox main-axis layout direction for a container node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDir {
    /// Lay out children horizontally from left to right.
    Row,
    /// Lay out children vertically from top to bottom.
    Column,
}

/// Cross-axis alignment (`align-items`) for children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Align children to the start of the cross axis.
    Start,
    /// Center children along the cross axis.
    Center,
    /// Align children to the end of the cross axis.
    End,
    /// Stretch children to fill the cross axis.
    Stretch,
}

/// Main-axis distribution (`justify-content`) for children inside a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    /// Pack children toward the start of the main axis.
    Start,
    /// Center children along the main axis.
    Center,
    /// Pack children toward the end of the main axis.
    End,
    /// Distribute remaining space evenly between children.
    SpaceBetween,
}

/// Mouse cursor glyph hint rendered when the pointer hovers over a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CursorStyle {
    /// Standard OS arrow pointer.
    #[default]
    Default,
    /// Interactive hand pointer (links, buttons, tabs).
    Pointer,
    /// Text I-beam cursor (inputs, editors, selectable text).
    Text,
    /// Open-hand grab cursor (draggable nodes, canvases).
    Grab,
    /// Closed-hand grabbing cursor while dragging.
    Grabbing,
    /// Horizontal column resize double-arrow cursor.
    ColResize,
    /// Vertical row resize double-arrow cursor.
    RowResize,
    /// Precision crosshair cursor (drawing pads, crop tools).
    Crosshair,
    /// Disabled / forbidden cursor.
    NotAllowed,
}

/// Specialized GPU SDF vector shape rendered through the instanced rect pipeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GpuShape {
    /// Anti-aliased pie wedge, donut slice, or rounded-cap radial gauge arc.
    Arc {
        /// Inner radius as a fraction of outer radius (`0.0` = pie, `0.55` = donut).
        inner_ratio: f32,
        /// Start angle in radians (`-FRAC_PI_2` = 12 o'clock).
        start_rad: f32,
        /// Angular sweep in radians (`0.0..=TAU`).
        sweep_rad: f32,
        /// Separator inset along radial cut edges in logical pixels.
        gap_px: f32,
        /// When `true`, renders rounded pill caps at the arc ends (radial gauges).
        rounded_caps: bool,
    },
    /// Anti-aliased solid or dashed line segment inside the node's bounding box.
    Line {
        /// Normalized start `(x, y)` inside node bounds (`0.0..=1.0`).
        p0: [f32; 2],
        /// Normalized end `(x, y)` inside node bounds (`0.0..=1.0`).
        p1: [f32; 2],
        /// Stroke thickness in logical pixels.
        thickness: f32,
        /// Dash segment length in logical pixels (`0.0` = solid).
        dash: f32,
    },
    /// Anti-aliased vertical-gradient trapezoid for smooth/linear/step area charts.
    AreaTrap {
        /// Normalized left top-edge Y (`0.0` = top of box, `1.0` = bottom).
        y0: f32,
        /// Normalized right top-edge Y (`0.0` = top of box, `1.0` = bottom).
        y1: f32,
        /// Bottom colour stop of the vertical gradient (top stop uses `bg`).
        bottom_color: Rgba,
    },
    /// Anti-aliased filled triangle (used for radar polygons and filled webs).
    Triangle {
        /// Normalized vertex 0 `(x, y)` inside node bounds (`0.0..=1.0`).
        p0: [f32; 2],
        /// Normalized vertex 1 `(x, y)` inside node bounds (`0.0..=1.0`).
        p1: [f32; 2],
        /// Normalized vertex 2 `(x, y)` inside node bounds (`0.0..=1.0`).
        p2: [f32; 2],
    },
    /// Anti-aliased hollow rounded-rectangle stroke supporting solid or gradient fills.
    RoundedStroke {
        /// Stroke width in logical pixels (uses the node's per-corner `radii`).
        stroke: f32,
    },
}

/// Caret and selection painted on an editable text node (char indices).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextEdit {
    /// Caret position.
    pub caret: usize,
    /// Selection anchor; equal to `caret` when nothing is selected.
    pub anchor: usize,
    /// Caret bar colour.
    pub caret_color: Rgba,
    /// Selection highlight colour.
    pub selection_color: Rgba,
    /// Char range of an IME composition, drawn underlined (see `UiArena::auto_field_set_preedit`).
    pub compose: Option<(usize, usize)>,
    /// Underline colour of the composition.
    pub compose_color: Rgba,
}

/// Visual and Flexbox layout properties for a [`UiNode`].
#[derive(Debug, Clone)]
pub struct BoxStyle {
    /// Main-axis flex direction.
    pub direction: FlexDir,
    /// When `true`, allows children in a flex container to wrap onto multiple lines (`flex-wrap: wrap`).
    pub flex_wrap: bool,
    /// When `true` on a text node, prevents line wrapping (`white-space: nowrap`).
    pub no_wrap: bool,
    /// Horizontal alignment and line limit of a text node (see [`TextLayout`]).
    pub text_layout: TextLayout,
    /// Optional rich-text spans for mixed styles and clickable links (#254).
    pub rich_spans: Option<Vec<crate::text::TextSpan>>,
    /// Spacing between adjacent children in logical pixels.
    pub gap: f32,
    /// Left and right inner padding in logical pixels (kept in sync with `padding`).
    pub padding_x: f32,
    /// Top and bottom inner padding in logical pixels (kept in sync with `padding`).
    pub padding_y: f32,
    /// Per-side inner padding (`top`, `right`, `bottom`, `left`) in logical pixels.
    pub padding: EdgeInsets,
    /// Per-side outer margin (`top`, `right`, `bottom`, `left`) in logical pixels.
    pub margin: EdgeInsets,
    /// Optional fixed width in logical pixels.
    pub width: Option<f32>,
    /// Optional fixed height in logical pixels.
    pub height: Option<f32>,
    /// Optional maximum width in logical pixels.
    pub max_width: Option<f32>,
    /// Optional minimum width in logical pixels.
    pub min_width: Option<f32>,
    /// Optional maximum height in logical pixels.
    pub max_height: Option<f32>,
    /// Optional maximum height as a percentage of parent (`0.0..=100.0`).
    pub max_height_percent: Option<f32>,
    /// Optional minimum height in logical pixels.
    pub min_height: Option<f32>,
    /// Optional persistent key for recording this container's natural content height.
    pub measure_key: Option<u64>,
    /// Optional anchor key recorded relative to its nearest scroll container for TOC scroll-spy.
    pub anchor_key: Option<u64>,
    /// Optional key for recording this node's computed bounds and clip rect for pointer hover queries.
    pub track_bounds_key: Option<u64>,
    /// When `true`, stretches width to `100%` of parent (`percent(1.0)`).
    pub width_full: bool,
    /// When `true`, stretches height to `100%` of parent (`percent(1.0)`).
    pub height_full: bool,
    /// Optional cross-axis alignment (`align-items`) and per-item override (`align-self`).
    pub align_items: Option<Align>,
    /// Optional per-item cross-axis self-alignment (`align-self`).
    pub align_self: Option<Align>,
    /// Opts out of implicit `Column` stretch when parent `align_items` is `None` (#208).
    pub no_implicit_stretch: bool,
    /// Optional main-axis distribution (`justify-content`).
    pub justify_content: Option<Justify>,
    /// Flex-grow factor when inside a parent container.
    pub flex_grow: f32,
    /// Optional explicit flex-shrink factor (`Some(0.0)` prevents shrinking fixed rails/sidebars).
    pub flex_shrink: Option<f32>,
    /// Optional explicit `flex-basis` in logical pixels (`Some(0.0)` for equal-basis flex columns).
    pub flex_basis: Option<f32>,
    /// Optional background fill colour.
    pub bg: Option<Rgba>,
    /// Optional background fill colour applied while hovered.
    pub hover_bg: Option<Rgba>,
    /// Optional GPU linear, radial, or conic gradient background fill.
    pub gradient: Option<Gradient>,
    /// Optional GPU background image decoration.
    pub bg_image: Option<DecorationImage>,
    /// Optional border stroke colour.
    pub border_color: Option<Rgba>,
    /// Uniform border stroke thickness in logical pixels (kept in sync with `border_sides`).
    pub border_width: f32,
    /// Per-side border thicknesses `[top, right, bottom, left]` in logical pixels.
    pub border_sides: [f32; 4],
    /// Border stroke pattern (`Solid`, `Dashed`, `Dotted`).
    pub border_style: BorderStyle,
    /// Optional outer focus ring / CSS `outline`.
    pub outline: Option<Outline>,
    /// Uniform corner radius in logical pixels (kept in sync with `radii`).
    pub radius: f32,
    /// Independent per-corner border radii (`top_left`, `top_right`, `bottom_right`, `bottom_left`).
    pub radii: BorderRadius,
    /// Optional soft drop-shadow blur radius in logical pixels.
    pub shadow_blur: f32,
    /// Vertical offset of the soft drop-shadow in logical pixels.
    pub shadow_offset_y: f32,
    /// Optional soft drop-shadow colour.
    pub shadow_color: Option<Rgba>,
    /// Additional layered drop and/or inset [`BoxShadow`]s.
    pub shadows: Vec<BoxShadow>,
    /// Optional frosted-glass backdrop blur radius in logical pixels (`0.0` = disabled).
    pub backdrop_blur: f32,
    /// Optional refracting [`LiquidGlass`] material.
    pub liquid_glass: Option<LiquidGlass>,
    /// Whether descendants are scissored (and rounded-clipped when `radii` is non-zero) to this container's bounds.
    pub clip: bool,
    /// Optional vertical scroll identifier for retaining scroll position.
    pub scroll_id: Option<ScrollId>,
    /// Optional horizontal scroll identifier for retaining horizontal scroll position.
    pub scroll_x_id: Option<ScrollId>,
    /// Optional explicit mouse cursor style when the pointer hovers over this node.
    pub cursor: Option<CursorStyle>,
    /// When `true`, stops pointer hit-testing, hover, drag, context-menu, and wheel scroll from passing through to lower layers.
    pub blocks_pointer: bool,
    /// Drop-target [`ActionId`] reported in [`DragSession::target`] while a drag hovers this node.
    pub drop_target: Option<ActionId>,
    /// Scale while pressed (`1.0` = none); see [`crate::DivBuilder::press_scale`].
    pub press_scale: f32,
    /// Upward offset in logical pixels while hovered; see [`crate::DivBuilder::hover_lift`].
    pub hover_lift: f32,
    /// Caret / selection drawn over a text node (editable fields).
    pub text_edit: Option<TextEdit>,
    /// Per-range colours of a text node as `(end byte, colour)`, sorted by end: a glyph
    /// takes the first run ending after its byte offset, else the node colour. Used
    /// for syntax highlighting in one shaped (and caret-mappable) node.
    pub text_runs: Option<std::sync::Arc<[(u32, Rgba)]>>,
    /// Key for automatic layout (FLIP) animation; see [`crate::DivBuilder::layout_key`].
    pub layout_key: Option<u64>,
    /// When `true`, this subtree ignores ancestor clips (drag feedback, floating overlays).
    pub escape_clip: bool,
    /// Stacking order relative to siblings/overlays.
    pub z_index: i32,
    /// Whether this node is positioned absolutely within its parent.
    pub position_absolute: bool,
    /// Edge offsets `[top, right, bottom, left]` for absolute positioning.
    pub inset: [Option<f32>; 4], // [top, right, bottom, left]
    /// Multiplicative opacity (`0.0..=1.0`, inherited by descendants).
    pub opacity: f32,
    /// Horizontal visual translation offset in logical pixels (inherited by descendants).
    pub translate_x: f32,
    /// Vertical visual translation offset in logical pixels (inherited by descendants).
    pub translate_y: f32,
    /// Visual 2D uniform scale factor around container center (`1.0` = identity).
    pub scale: f32,
    /// Visual 2D clockwise rotation in degrees around container center (`0.0` = unrotated).
    pub rotate_deg: f32,
    /// Optional GPU SDF vector primitive overriding standard rounded-box rendering.
    pub gpu_shape: Option<GpuShape>,
    /// Optional arrow-key roving focus navigation mode for clickable descendants.
    pub focus_nav: Option<FocusNav>,
    /// When `true`, arrow-key navigation inside a [`FocusNav`] group immediately dispatches the newly focused item's `on_click`.
    pub focus_nav_activate: bool,
    /// Whether this clickable node participates in `Tab` / `Shift+Tab` traversal (default `true`; set `false` for `tabindex="-1"`).
    pub tab_stop: bool,
    /// CSS Grid column track definitions (non-empty enables `Display::Grid`).
    pub grid_template_columns: Vec<GridTrack>,
    /// CSS Grid row track definitions (non-empty enables `Display::Grid`).
    pub grid_template_rows: Vec<GridTrack>,
    /// Optional column gap override (defaults to `gap`).
    pub grid_column_gap: Option<f32>,
    /// Optional row gap override (defaults to `gap`).
    pub grid_row_gap: Option<f32>,
    /// CSS Grid column placement (`start` line and/or `span`).
    pub grid_column: GridPlacement,
    /// CSS Grid row placement (`start` line and/or `span`).
    pub grid_row: GridPlacement,
}

impl Default for BoxStyle {
    fn default() -> Self {
        Self {
            direction: FlexDir::Column,
            flex_wrap: false,
            no_wrap: false,
            text_layout: TextLayout::default(),
            rich_spans: None,
            gap: 0.0,
            padding_x: 0.0,
            padding_y: 0.0,
            padding: EdgeInsets::ZERO,
            margin: EdgeInsets::ZERO,
            width: None,
            height: None,
            max_width: None,
            min_width: None,
            max_height: None,
            max_height_percent: None,
            min_height: None,
            measure_key: None,
            anchor_key: None,
            track_bounds_key: None,
            width_full: false,
            height_full: false,
            align_items: None,
            align_self: None,
            no_implicit_stretch: false,
            justify_content: None,
            flex_grow: 0.0,
            flex_shrink: None,
            flex_basis: None,
            bg: None,
            hover_bg: None,
            gradient: None,
            bg_image: None,
            border_color: None,
            border_width: 0.0,
            border_sides: [0.0; 4],
            border_style: BorderStyle::Solid,
            outline: None,
            radius: 0.0,
            radii: BorderRadius::ZERO,
            shadow_blur: 0.0,
            shadow_offset_y: 0.0,
            shadow_color: None,
            shadows: Vec::new(),
            backdrop_blur: 0.0,
            liquid_glass: None,
            clip: false,
            scroll_id: None,
            scroll_x_id: None,
            cursor: None,
            blocks_pointer: false,
            drop_target: None,
            escape_clip: false,
            layout_key: None,
            press_scale: 1.0,
            hover_lift: 0.0,
            text_edit: None,
            text_runs: None,
            z_index: 0,
            position_absolute: false,
            inset: [None; 4],
            opacity: 1.0,
            translate_x: 0.0,
            translate_y: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            gpu_shape: None,
            focus_nav: None,
            focus_nav_activate: false,
            tab_stop: true,
            grid_template_columns: Vec::new(),
            grid_template_rows: Vec::new(),
            grid_column_gap: None,
            grid_row_gap: None,
            grid_column: GridPlacement::auto(),
            grid_row: GridPlacement::auto(),
        }
    }
}

/// Font family tier for shaped text nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontFamily {
    /// Proportional UI sans-serif (`Inter`).
    #[default]
    Sans,
    /// Fixed-width code monospace (`JetBrains Mono`).
    Mono,
    /// An app font family registered with
    /// [`FontRegistry::register`](crate::FontRegistry::register), matched by its family name.
    /// Weights the family does not provide fall back to the nearest available weight.
    Named(&'static str),
}

/// Font weight tier for shaped text nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontWeight {
    /// Regular weight (400).
    #[default]
    Regular,
    /// Medium weight (500).
    Medium,
    /// Semi-bold weight (600).
    SemiBold,
    /// Bold weight (700).
    Bold,
}

/// Discriminates container nodes from text leaf nodes.
#[derive(Debug, Clone)]
pub enum NodeKind {
    /// Flexbox container box.
    Container,
    /// Shaped text leaf node.
    Text {
        /// UTF-8 text string.
        content: String,
        /// Text foreground colour.
        color: Rgba,
        /// Font size in logical pixels.
        font_size: f32,
        /// Font weight tier (`Regular`, `Medium`, `SemiBold`, `Bold`).
        weight: FontWeight,
        /// Font family (`Sans` or `Mono`).
        family: FontFamily,
    },
}

/// Arena-allocated UI node storing style, children, and computed layout bounds.
#[derive(Debug, Clone)]
pub struct UiNode {
    /// Container or text payload.
    pub kind: NodeKind,
    /// Layout and paint properties.
    pub style: BoxStyle,
    /// Child node indices.
    pub children: Vec<NodeId>,
    /// Optional click action dispatched on pointer release.
    pub on_click: Option<ActionId>,
    /// Optional right-click (context menu) action dispatched on secondary pointer release.
    pub on_context_menu: Option<ActionId>,
    /// Optional drag action dispatched on pointer press and move with normalized `(x, y)` ratios.
    pub on_drag: Option<ActionId>,
    /// Accessibility metadata published to assistive technology (see [`Accessible`]).
    pub accessible: Option<Accessible>,
    /// Widget name and source position for developer tools.
    #[cfg(feature = "devtools")]
    pub debug: Option<crate::devtools::DebugTag>,
    /// Computed logical bounds populated by [`crate::layout::compute_layout`].
    pub computed_bounds: Rect,
    /// Intersected logical scissor bounds inherited from clipping ancestors.
    pub clip_rect: Option<Rect>,
    /// Nearest rounded-corner clipping ancestor `(bounds, radii)` for GPU `ClipRRect` masking.
    pub rounded_clip: Option<(Rect, BorderRadius)>,
    /// Effective 2D visual transform `[pivot_x, pivot_y, scale, rotate_rad]` inherited/applied during layout.
    pub effective_transform: [f32; 4],
    /// Effective stacking layer inherited/accumulated during layout.
    pub effective_z: i32,
    /// Effective opacity (`0.0..=1.0`) inherited/accumulated during layout.
    pub effective_opacity: f32,
    /// Current vertical scroll offset in logical pixels.
    pub scroll_offset_y: f32,
    /// Maximum vertical scroll extent in logical pixels.
    pub max_scroll_y: f32,
    /// Current horizontal scroll offset in logical pixels.
    pub scroll_offset_x: f32,
    /// Maximum horizontal scroll extent in logical pixels.
    pub max_scroll_x: f32,
}

/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// Left edge X coordinate.
    pub x: f32,
    /// Top edge Y coordinate.
    pub y: f32,
    /// Rectangle width.
    pub width: f32,
    /// Rectangle height.
    pub height: f32,
}

impl Rect {
    /// Returns `true` if `(px, py)` lies inside or on the boundary of `self`.
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }

    /// Returns the overlapping region between `self` and `other`.
    pub fn intersect(&self, other: &Rect) -> Rect {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = (self.x + self.width).min(other.x + other.width);
        let y2 = (self.y + self.height).min(other.y + other.height);
        Rect {
            x: x1,
            y: y1,
            width: (x2 - x1).max(0.0),
            height: (y2 - y1).max(0.0),
        }
    }

    /// Converts this logical rect into a clamped physical `[x, y, width, height]` scissor rect.
    pub fn to_physical_scissor(
        &self,
        scale_factor: f32,
        fb_width: u32,
        fb_height: u32,
    ) -> [u32; 4] {
        let scale = scale_factor.max(0.1);
        let x0 = (self.x * scale).floor().max(0.0) as u32;
        let y0 = (self.y * scale).floor().max(0.0) as u32;
        let x1 = ((self.x + self.width) * scale).ceil().max(0.0) as u32;
        let y1 = ((self.y + self.height) * scale).ceil().max(0.0) as u32;

        let clamped_x0 = x0.min(fb_width);
        let clamped_y0 = y0.min(fb_height);
        let clamped_x1 = x1.min(fb_width).max(clamped_x0);
        let clamped_y1 = y1.min(fb_height).max(clamped_y0);

        [
            clamped_x0,
            clamped_y0,
            clamped_x1 - clamped_x0,
            clamped_y1 - clamped_y0,
        ]
    }
}

mod accessible;
mod adjust;
mod arena;
mod arena_default;
mod arena_focus;
mod arena_motion;
mod arena_scroll;
mod auto_field;
mod auto_field_ime;
mod auto_state;
mod breakpoint;
mod builder;
mod builder_decoration;
mod canvas;
mod canvas_paint;
mod debug_tag;
mod decorate_node;
mod decoration;
mod decoration_media;
mod drag;
mod edit_buffer;
mod grid;
mod layout_anim;
mod liquid_glass;
mod message;
mod micro;
mod pointer;
mod retained_anim;
mod shortcut;
mod state_scope;
#[cfg(test)]
mod tests;

pub use accessible::{AccessRole, AccessSort, Accessible};
pub use adjust::{
    AccessRequest, AdjustSpec, REPEAT_INITIAL_DELAY_SECS, REPEAT_INTERVAL_SECS, SpinBinding,
    adjusted_ratio,
};
pub use arena::UiArena;
pub use arena_focus::{FocusGridSpec, FocusGroupStep, FocusNav, KeyBinding};
pub use auto_field::{auto_field_action, auto_field_of, grapheme_count};
pub use auto_state::{
    AUTO_ACTION, auto_drag_action, auto_set_action, auto_step_action, auto_toggle_action,
};
pub use breakpoint::{Breakpoint, Responsive};
pub use builder::{
    DivBuilder, UiMount, div, rich_text, text, text_bold, text_cut, text_layout, text_medium,
    text_mono, text_no_wrap, text_selectable, text_semibold, text_style, text_weighted,
    text_with_family,
};
pub use canvas::{Canvas, FillRule, LineCap, LineJoin, PathBuilder, StrokeStyle, VectorPath};
pub use decorate_node::{DecorateNode, DecoratedBox, decorate_node};
pub use decoration::{
    BorderRadius, BorderSides, BorderStyle, BoxShadow, EdgeInsets, Gradient, GradientStop, Outline,
};
pub use decoration_media::{
    BoxDecoration, DecorationImage, ImageData, ImageDecodeError, ImageFit, ImageId, ImageRegistry,
    decode_rgba8, decode_svg_rgba8,
};
pub use drag::{DRAG_SLOP, DragSession, DropEvent};
pub use grid::{GridPlacement, GridTrack};
pub use layout_anim::drag_layout_key;
pub use liquid_glass::LiquidGlass;
pub use message::{Action, Message, indexed, is_message_id, message_id};
pub use pointer::PointerTracker;
pub use shortcut::{Shortcut, is_primary_modifier, shortcut_ascii_key};
pub use {canvas_paint::CanvasPainter, debug_tag::debug_tag};
