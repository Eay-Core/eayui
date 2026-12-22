use super::{
    Accessible, Action, ActionId, Align, BoxStyle, CursorStyle, FlexDir, FocusNav, FontFamily,
    FontWeight, GpuShape, Justify, NodeId, NodeKind, Rect, ScrollId, UiArena, UiNode,
};
use crate::theme::{EayTheme, Rgba};

/// Fluent builder for constructing a Flexbox [`UiNode`] container.
pub struct DivBuilder {
    pub(super) style: BoxStyle,
    children: Vec<NodeId>,
    on_click: Option<ActionId>,
    on_context_menu: Option<ActionId>,
    on_drag: Option<ActionId>,
    accessible: Option<Accessible>,
}

/// Starts building a new Flexbox container [`DivBuilder`].
pub fn div() -> DivBuilder {
    DivBuilder {
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
        on_context_menu: None,
        on_drag: None,
        accessible: None,
    }
}

impl DivBuilder {
    /// Sets the flex direction to horizontal [`FlexDir::Row`].
    pub fn row(mut self) -> Self {
        self.style.direction = FlexDir::Row;
        self
    }

    /// Sets the flex direction to vertical [`FlexDir::Column`].
    pub fn col(mut self) -> Self {
        self.style.direction = FlexDir::Column;
        self
    }

    /// Enables multi-line flex wrapping (`flex-wrap: wrap`) when children exceed container width.
    pub fn wrap(mut self) -> Self {
        self.style.flex_wrap = true;
        self
    }

    /// Sets the gap between adjacent children in logical pixels.
    pub fn gap(mut self, gap: f32) -> Self {
        self.style.gap = gap;
        self
    }

    /// Sets uniform horizontal and vertical inner padding in logical pixels.
    pub fn p(mut self, padding: f32) -> Self {
        self.style.padding_x = padding;
        self.style.padding_y = padding;
        self.style.padding = super::EdgeInsets::all(padding);
        self
    }

    /// Sets horizontal inner padding in logical pixels.
    pub fn px(mut self, padding_x: f32) -> Self {
        self.style.padding_x = padding_x;
        self.style.padding.left = padding_x;
        self.style.padding.right = padding_x;
        self
    }

    /// Sets vertical inner padding in logical pixels.
    pub fn py(mut self, padding_y: f32) -> Self {
        self.style.padding_y = padding_y;
        self.style.padding.top = padding_y;
        self.style.padding.bottom = padding_y;
        self
    }

    /// Sets a fixed width in logical pixels.
    pub fn w(mut self, width: f32) -> Self {
        self.style.width = Some(width);
        self
    }

    /// Sets a fixed height in logical pixels.
    pub fn h(mut self, height: f32) -> Self {
        self.style.height = Some(height);
        self
    }

    /// Sets a maximum width in logical pixels.
    pub fn max_w(mut self, max_width: f32) -> Self {
        self.style.max_width = Some(max_width);
        self
    }

    /// Sets a minimum width in logical pixels.
    pub fn min_w(mut self, min_width: f32) -> Self {
        self.style.min_width = Some(min_width);
        self
    }

    /// Sets a maximum height in logical pixels.
    pub fn max_h(mut self, max_height: f32) -> Self {
        self.style.max_height = Some(max_height);
        self
    }

    /// Sets a minimum height in logical pixels.
    pub fn min_h(mut self, min_height: f32) -> Self {
        self.style.min_height = Some(min_height);
        self
    }

    /// Records this container's natural content height in `UiArena::measured_heights` under `key`.
    pub fn measure_height(mut self, key: u64) -> Self {
        self.style.measure_key = Some(key);
        self
    }

    /// Tags this container with an anchor key recorded in `UiArena::anchor_positions`.
    pub fn anchor(mut self, key: u64) -> Self {
        self.style.anchor_key = Some(key);
        self
    }

    /// Records this container's computed bounds and clip rect in `UiArena::pointer.tracked_rects`.
    pub fn track_bounds(mut self, key: u64) -> Self {
        self.style.track_bounds_key = Some(key);
        self
    }

    /// Stretches width to `100%` of the parent container.
    pub fn w_full(mut self) -> Self {
        self.style.width_full = true;
        self
    }

    /// Stretches height to `100%` of the parent container.
    pub fn h_full(mut self) -> Self {
        self.style.height_full = true;
        self
    }

    /// Centers children along the cross axis (`align-items: center`).
    pub fn items_center(mut self) -> Self {
        self.style.align_items = Some(Align::Center);
        self
    }

    /// Aligns children to the start of the cross axis (`align-items: flex-start`).
    pub fn items_start(mut self) -> Self {
        self.style.align_items = Some(Align::Start);
        self
    }

    /// Aligns children to the end of the cross axis (`align-items: flex-end`).
    pub fn items_end(mut self) -> Self {
        self.style.align_items = Some(Align::End);
        self
    }

    /// Stretches children along the cross axis (`align-items: stretch`).
    pub fn items_stretch(mut self) -> Self {
        self.style.align_items = Some(Align::Stretch);
        self
    }

    /// Centers children along the main axis (`justify-content: center`).
    pub fn justify_center(mut self) -> Self {
        self.style.justify_content = Some(Justify::Center);
        self
    }

    /// Packs children at the start of the main axis (`justify-content: flex-start`).
    pub fn justify_start(mut self) -> Self {
        self.style.justify_content = Some(Justify::Start);
        self
    }

    /// Packs children at the end of the main axis (`justify-content: flex-end`).
    pub fn justify_end(mut self) -> Self {
        self.style.justify_content = Some(Justify::End);
        self
    }

    /// Distributes space evenly between children (`justify-content: space-between`).
    pub fn justify_between(mut self) -> Self {
        self.style.justify_content = Some(Justify::SpaceBetween);
        self
    }

    /// Sets the Flexbox `flex-grow` factor.
    pub fn grow(mut self, factor: f32) -> Self {
        self.style.flex_grow = factor;
        self
    }

    /// Sets an explicit Flexbox `flex-shrink` factor.
    pub fn shrink(mut self, factor: f32) -> Self {
        self.style.flex_shrink = Some(factor.max(0.0));
        self
    }

    /// Prevents this flex item from shrinking below its width/height (`flex-shrink: 0`).
    pub fn shrink_0(mut self) -> Self {
        self.style.flex_shrink = Some(0.0);
        self
    }

    /// Sets an explicit Flexbox `flex-basis` in logical pixels.
    pub fn basis(mut self, basis: f32) -> Self {
        self.style.flex_basis = Some(basis.max(0.0));
        self
    }

    /// Sets `flex-basis: 0px` so sibling flex-grow items divide space strictly by grow weight.
    pub fn basis_0(mut self) -> Self {
        self.style.flex_basis = Some(0.0);
        self
    }

    /// Sets the background fill colour.
    pub fn bg(mut self, color: Rgba) -> Self {
        self.style.bg = Some(color);
        self
    }

    /// Sets the background fill colour used when hovered.
    pub fn hover_bg(mut self, color: Rgba) -> Self {
        self.style.hover_bg = Some(color);
        self
    }

    /// Sets the border stroke width and colour.
    pub fn border(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_width = width;
        self.style.border_sides = [width; 4];
        self.style.border_color = Some(color);
        self.style.border_style = super::BorderStyle::Solid;
        self
    }

    /// Sets the corner radius in logical pixels.
    pub fn rounded(mut self, radius: f32) -> Self {
        self.style.radius = radius;
        self.style.radii = super::BorderRadius::all(radius);
        self
    }

    /// Adds a soft SDF drop-shadow behind this container.
    pub fn shadow(mut self, blur: f32, offset_y: f32, color: Rgba) -> Self {
        self.style.shadow_blur = blur.max(0.0);
        self.style.shadow_offset_y = offset_y;
        self.style.shadow_color = Some(color);
        self
    }

    /// Adds a medium elevation shadow suited for popovers, menus, and tooltips.
    pub fn shadow_md(self) -> Self {
        self.shadow(16.0, 6.0, Rgba::rgba8(0, 0, 0, 115))
    }

    /// Adds a deep elevation shadow suited for modals, dialogs, and command palettes.
    pub fn shadow_lg(self) -> Self {
        self.shadow(28.0, 12.0, Rgba::rgba8(0, 0, 0, 155))
    }

    /// Clips descendant rendering and hit-testing to this container's bounds.
    pub fn clip(mut self) -> Self {
        self.style.clip = true;
        self
    }

    /// Enables vertical scrolling with persistent state keyed by `scroll_id`.
    pub fn scroll_y(mut self, scroll_id: ScrollId) -> Self {
        self.style.clip = true;
        self.style.scroll_id = Some(scroll_id);
        self
    }

    /// Enables horizontal scrolling with persistent state keyed by `scroll_id`.
    pub fn scroll_x(mut self, scroll_id: ScrollId) -> Self {
        self.style.clip = true;
        self.style.scroll_x_id = Some(scroll_id);
        self
    }

    /// Sets an explicit mouse [`CursorStyle`] when hovered.
    pub fn cursor(mut self, cursor: CursorStyle) -> Self {
        self.style.cursor = Some(cursor);
        self
    }

    /// Blocks pointer hit-testing, hover, drag, context-menu, and wheel scroll from passing through to lower layers.
    pub fn blocks_pointer(mut self) -> Self {
        self.style.blocks_pointer = true;
        self
    }

    /// Marks this container as a drop target reported while hovered by a drag:
    /// as [`super::DropEvent::target`] for a message, or as
    /// [`super::DragSession::target`] for a plain [`super::ActionId`].
    pub fn drop_target(mut self, action: impl Into<Action>) -> Self {
        self.style.drop_target = Some(action.into().id());
        self
    }

    /// Shrinks (or grows) to `scale` while pressed, easing back on release
    /// (e.g. `0.97`). Needs an interactive node (`on_click`, `on_drag`, …).
    pub fn press_scale(mut self, scale: f32) -> Self {
        self.style.press_scale = scale.clamp(0.5, 1.5);
        self
    }

    /// Rises `px` logical pixels while hovered (pair with a stronger shadow for a "lift").
    /// Needs an interactive node (`on_click`, `hover_bg`, …).
    pub fn hover_lift(mut self, px: f32) -> Self {
        self.style.hover_lift = px;
        self
    }

    /// Animates this container to its new position whenever layout moves it
    /// (reorders, insertions, filtering). `key` must be stable and unique per frame.
    pub fn layout_key(mut self, key: u64) -> Self {
        self.style.layout_key = Some(key);
        self
    }

    /// Lets this subtree paint outside ancestor clips (drag feedback, floating overlays).
    pub fn escape_clip(mut self) -> Self {
        self.style.escape_clip = true;
        self
    }

    /// Sets the relative stacking `z_index` for this container and its descendants.
    ///
    /// Values add to the inherited `effective_z` of any stacking ancestor (and
    /// never drop a descendant below a positive stacking ancestor), so small
    /// internal offsets inside a modal or drawer stay above the overlay. To lift
    /// floating surfaces (menus, popovers, tooltips) above every other layer,
    /// pass a high offset (e.g. `SELECT_Z_INDEX` / `TOOLTIP_Z_INDEX`) on the
    /// overlay container itself.
    pub fn z_index(mut self, z: i32) -> Self {
        self.style.z_index = z;
        self
    }

    /// Positions this container absolutely within its parent.
    pub fn absolute(mut self) -> Self {
        self.style.position_absolute = true;
        self
    }

    /// Sets optional `[top, right, bottom, left]` inset offsets for absolute positioning.
    pub fn inset(
        mut self,
        top: Option<f32>,
        right: Option<f32>,
        bottom: Option<f32>,
        left: Option<f32>,
    ) -> Self {
        self.style.inset = [top, right, bottom, left];
        self
    }

    /// Sets all four inset offsets to `value`.
    pub fn inset_all(self, value: f32) -> Self {
        self.inset(Some(value), Some(value), Some(value), Some(value))
    }

    /// Attaches what is dispatched when this container is clicked: a typed
    /// [`super::Message`] (to [`crate::EayApp::update`]) or a plain
    /// [`super::ActionId`] (to [`crate::EayApp::update`]).
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Attaches what is dispatched when this container is right-clicked
    /// (see [`Self::on_click`]).
    pub fn on_context_menu(mut self, action: impl Into<Action>) -> Self {
        self.on_context_menu = Some(action.into().id());
        self
    }

    /// Attaches what is dispatched on pointer press and drag, together with
    /// the normalized `(x, y)` ratios (see [`Self::on_click`]).
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Appends a single child [`NodeId`].
    pub fn child(mut self, child_id: NodeId) -> Self {
        self.children.push(child_id);
        self
    }

    /// Appends multiple child [`NodeId`]s.
    pub fn children(mut self, child_ids: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(child_ids);
        self
    }

    /// Sets multiplicative opacity (`0.0..=1.0`), inherited by descendants.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.style.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Sets visual `(x, y)` translation offset in logical pixels, inherited by descendants.
    pub fn translate(mut self, x: f32, y: f32) -> Self {
        self.style.translate_x = x;
        self.style.translate_y = y;
        self
    }

    /// Renders this container as a specialized GPU SDF vector primitive (`Arc`, `Line`, `AreaTrap`, `Triangle`).
    pub fn gpu_shape(mut self, shape: GpuShape) -> Self {
        self.style.gpu_shape = Some(shape);
        self
    }

    /// Marks this container as an arrow-key roving focus navigation group (`Tabs`, `DropdownMenu`, `RadioGroup`, `TreeView`).
    pub fn focus_nav(mut self, nav: FocusNav) -> Self {
        self.style.focus_nav = Some(nav);
        self
    }

    /// When `true`, arrow-key navigation inside this [`FocusNav`] group immediately dispatches the newly focused item's `on_click`.
    pub fn focus_nav_activate(mut self, activate: bool) -> Self {
        self.style.focus_nav_activate = activate;
        self
    }

    /// Controls whether this clickable node is included in `Tab` / `Shift+Tab` traversal (`false` = `tabindex="-1"`).
    pub fn tab_stop(mut self, enabled: bool) -> Self {
        self.style.tab_stop = enabled;
        self
    }

    /// Attaches accessibility metadata to this container node.
    pub fn accessible(mut self, info: Accessible) -> Self {
        self.accessible = Some(info);
        self
    }

    /// Allocates the configured container node inside `arena` and returns its [`NodeId`].
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        arena.alloc(UiNode {
            kind: NodeKind::Container,
            style: self.style,
            children: self.children,
            on_click: self.on_click,
            on_context_menu: self.on_context_menu,
            on_drag: self.on_drag,
            accessible: self.accessible,
            computed_bounds: Rect::default(),
            clip_rect: None,
            rounded_clip: None,
            effective_transform: super::transform::TRANSFORM_IDENTITY,
            effective_z: 0,
            effective_opacity: 1.0,
            scroll_offset_y: 0.0,
            max_scroll_y: 0.0,
            scroll_offset_x: 0.0,
            max_scroll_x: 0.0,
        })
    }
}

/// Anything that can be mounted into a [`UiArena`] as a single node.
///
/// This is the hook the `ui!` macro uses to turn widgets into [`NodeId`]s. Implement it
/// on a custom builder to make that builder usable inside `ui!(...)`.
pub trait UiMount {
    /// Allocates `self` inside `arena` and returns its [`NodeId`].
    fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId;
}

impl UiMount for NodeId {
    fn mount(self, _arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self
    }
}

impl UiMount for DivBuilder {
    fn mount(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self.build(arena)
    }
}

/// Allocates a shaped text leaf node inside `arena` using [`FontWeight::Regular`].
pub fn text(arena: &mut UiArena, content: impl Into<String>, color: Rgba, size: f32) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Regular)
}

/// Allocates a shaped text leaf node with an explicit [`FontWeight`].
pub fn text_weighted(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
    weight: FontWeight,
) -> NodeId {
    text_with_family(arena, content, color, size, weight, FontFamily::Sans)
}

/// Allocates a monospace (`JetBrains Mono`) shaped text leaf node inside `arena`.
pub fn text_mono(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_with_family(
        arena,
        content,
        color,
        size,
        FontWeight::Regular,
        FontFamily::Mono,
    )
}

/// Allocates a shaped text leaf node with explicit [`FontWeight`] and [`FontFamily`].
pub fn text_with_family(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
    weight: FontWeight,
    family: FontFamily,
) -> NodeId {
    arena.alloc(UiNode {
        kind: NodeKind::Text {
            content: content.into(),
            color,
            font_size: size,
            weight,
            family,
        },
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
        on_context_menu: None,
        on_drag: None,
        accessible: None,
        computed_bounds: Rect::default(),
        clip_rect: None,
        rounded_clip: None,
        effective_transform: super::transform::TRANSFORM_IDENTITY,
        effective_z: 0,
        effective_opacity: 1.0,
        scroll_offset_y: 0.0,
        max_scroll_y: 0.0,
        scroll_offset_x: 0.0,
        max_scroll_x: 0.0,
    })
}

/// Allocates a medium-weight (500) shaped text leaf node inside `arena`.
pub fn text_medium(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Medium)
}

/// Allocates a semi-bold (600) shaped text leaf node inside `arena`.
pub fn text_semibold(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::SemiBold)
}

/// Allocates a bold (700) shaped text leaf node inside `arena`.
pub fn text_bold(
    arena: &mut UiArena,
    content: impl Into<String>,
    color: Rgba,
    size: f32,
) -> NodeId {
    text_weighted(arena, content, color, size, FontWeight::Bold)
}

/// Marks a text leaf node as non-wrapping (`white-space: nowrap`) and returns its [`NodeId`].
pub fn text_no_wrap(arena: &mut UiArena, node: NodeId) -> NodeId {
    if let Some(n) = arena.nodes.get_mut(node) {
        n.style.no_wrap = true;
    }
    node
}
