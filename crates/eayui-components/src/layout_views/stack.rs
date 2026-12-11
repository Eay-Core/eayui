use eayui_core::{EayTheme, NodeId, UiArena, div};

// ---------------------------------------------------------------------------
// Stack & Positioned
// ---------------------------------------------------------------------------

/// Anchor presets for [`Positioned::align`] inside a [`Stack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StackAlignment {
    /// Pin to the top-left corner.
    #[default]
    TopLeft,
    /// Pin to the top-right corner.
    TopRight,
    /// Pin to the bottom-left corner.
    BottomLeft,
    /// Pin to the bottom-right corner.
    BottomRight,
    /// Center both horizontally and vertically over the stack.
    Center,
    /// Stretch edge-to-edge filling the entire stack bounds.
    Fill,
}

/// Overlay layer specification positioned inside a [`Stack`].
#[derive(Debug, Clone, Copy)]
pub struct Positioned {
    child: NodeId,
    top: Option<f32>,
    right: Option<f32>,
    bottom: Option<f32>,
    left: Option<f32>,
    center: bool,
    z_index: i32,
}

impl Positioned {
    /// Wraps `child` as an absolutely positioned overlay layer inside [`Stack`].
    #[must_use]
    pub fn new(child: NodeId) -> Self {
        Self {
            child,
            top: None,
            right: None,
            bottom: None,
            left: None,
            center: false,
            z_index: 1,
        }
    }

    /// Positions `child` using a [`StackAlignment`] preset with `inset` margin.
    #[must_use]
    pub fn align(child: NodeId, alignment: StackAlignment, inset: f32) -> Self {
        let d = inset.max(0.0);
        match alignment {
            StackAlignment::TopLeft => Self::new(child).top(d).left(d),
            StackAlignment::TopRight => Self::new(child).top(d).right(d),
            StackAlignment::BottomLeft => Self::new(child).bottom(d).left(d),
            StackAlignment::BottomRight => Self::new(child).bottom(d).right(d),
            StackAlignment::Center => Self {
                child,
                top: Some(0.0),
                right: Some(0.0),
                bottom: Some(0.0),
                left: Some(0.0),
                center: true,
                z_index: 1,
            },
            StackAlignment::Fill => Self::new(child).fill(),
        }
    }

    /// Pins this layer's top edge `px` logical pixels from the stack's top edge.
    #[must_use]
    pub fn top(mut self, px: f32) -> Self {
        self.top = Some(px);
        self
    }

    /// Pins this layer's right edge `px` logical pixels from the stack's right edge.
    #[must_use]
    pub fn right(mut self, px: f32) -> Self {
        self.right = Some(px);
        self
    }

    /// Pins this layer's bottom edge `px` logical pixels from the stack's bottom edge.
    #[must_use]
    pub fn bottom(mut self, px: f32) -> Self {
        self.bottom = Some(px);
        self
    }

    /// Pins this layer's left edge `px` logical pixels from the stack's left edge.
    #[must_use]
    pub fn left(mut self, px: f32) -> Self {
        self.left = Some(px);
        self
    }

    /// Stretches this layer to fill all four edges of the parent [`Stack`].
    #[must_use]
    pub fn fill(mut self) -> Self {
        self.top = Some(0.0);
        self.right = Some(0.0);
        self.bottom = Some(0.0);
        self.left = Some(0.0);
        self
    }

    /// Sets the stacking `z_index` order of this layer relative to sibling layers.
    #[must_use]
    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = z;
        self
    }
}

/// Flutter-inspired z-layered container that overlays [`Positioned`] layers
/// over a base child (ideal for hero cards, badges, play buttons, and captions).
pub struct Stack {
    base: Option<NodeId>,
    layers: Vec<Positioned>,
    width: Option<f32>,
    height: Option<f32>,
    clip: bool,
    radius: Option<f32>,
}

impl Stack {
    /// Creates a [`Stack`] anchored by a base content node (determines natural sizing).
    #[must_use]
    pub fn new(base: NodeId) -> Self {
        Self {
            base: Some(base),
            layers: Vec::new(),
            width: None,
            height: None,
            clip: true,
            radius: None,
        }
    }

    /// Creates an empty [`Stack`] sized explicitly via `.width(...)` and `.height(...)`.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            base: None,
            layers: Vec::new(),
            width: None,
            height: None,
            clip: true,
            radius: None,
        }
    }

    /// Appends a single [`Positioned`] overlay layer.
    #[must_use]
    pub fn layer(mut self, layer: Positioned) -> Self {
        self.layers.push(layer);
        self
    }

    /// Appends multiple [`Positioned`] overlay layers.
    #[must_use]
    pub fn layers(mut self, layers: impl IntoIterator<Item = Positioned>) -> Self {
        self.layers.extend(layers);
        self
    }

    /// Sets an explicit stack width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(16.0));
        self
    }

    /// Sets an explicit stack height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(16.0));
        self
    }

    /// Controls whether overlay layers are clipped to the stack bounds (default `true`).
    #[must_use]
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Sets corner radius clipping on the outer stack container.
    #[must_use]
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Builds the z-layered [`Stack`] container into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut children = Vec::with_capacity(self.layers.len() + 1);
        if let Some(base) = self.base {
            children.push(base);
        }
        for layer in self.layers {
            let mut slot = div()
                .absolute()
                .inset(layer.top, layer.right, layer.bottom, layer.left)
                .z_index(layer.z_index);
            if layer.center {
                slot = slot.row().items_center().justify_center();
            }
            children.push(slot.child(layer.child).build(arena));
        }

        let mut root = div().col().rounded(self.radius.unwrap_or(theme.radius.md));
        if let Some(w) = self.width {
            root = root.w(w);
        }
        if let Some(h) = self.height {
            root = root.h(h);
        }
        if self.clip {
            root = root.clip();
        }
        root.children(children).build(arena)
    }
}
