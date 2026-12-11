use crate::BORDER_W;
use eayui_core::{EayTheme, NodeId, ScrollId, UiArena, div, text, text_bold, text_semibold};

/// Scroll collapse behaviour for [`SliverAppBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SliverAppBarMode {
    /// Header shrinks smoothly from `expanded_height` to `collapsed_height` and stays pinned.
    #[default]
    Pinned,
    /// Header collapses cleanly to a compact floating bar with elevated border.
    Floating,
    /// Expanded hero banner with high-contrast accent surface wash and crisp collapse transition.
    Stretch,
}

/// Computes normalized collapse progress (`0.0` expanded .. `1.0` fully collapsed)
/// from `scroll_y` and the expanded/collapsed header heights.
#[must_use]
pub fn compute_sliver_progress(scroll_y: f32, expanded_height: f32, collapsed_height: f32) -> f32 {
    let delta = (expanded_height - collapsed_height).max(1.0);
    (scroll_y.max(0.0) / delta).clamp(0.0, 1.0)
}

/// Flutter-inspired scrollable viewport with a smoothly collapsing sticky app bar
/// (`CustomScrollView` + `SliverAppBar`) driven by live GPU scroll offset and spring physics.
pub struct SliverAppBar {
    title: String,
    subtitle: Option<String>,
    scroll_id: ScrollId,
    body_children: Vec<NodeId>,
    mode: SliverAppBarMode,
    expanded_height: f32,
    collapsed_height: f32,
    viewport_height: f32,
    width: Option<f32>,
    leading: Option<NodeId>,
    actions: Vec<NodeId>,
    accent_banner: bool,
    scroll_override: Option<f32>,
    anim_id: u64,
}

impl SliverAppBar {
    /// Creates a [`SliverAppBar`] viewport pairing a collapsing top header with scrollable `body_children`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        scroll_id: ScrollId,
        body_children: impl IntoIterator<Item = NodeId>,
    ) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            scroll_id,
            body_children: body_children.into_iter().collect(),
            mode: SliverAppBarMode::Pinned,
            expanded_height: 136.0,
            collapsed_height: 48.0,
            viewport_height: 300.0,
            width: None,
            leading: None,
            actions: Vec::new(),
            accent_banner: true,
            scroll_override: None,
            anim_id: 0x534C_5652_0001 ^ scroll_id,
        }
    }

    /// Sets an optional subtitle that fades out smoothly as the app bar collapses.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the sliver collapse mode (`Pinned`, `Floating`, or `Stretch`).
    #[must_use]
    pub fn mode(mut self, mode: SliverAppBarMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the fully expanded header height in logical pixels.
    #[must_use]
    pub fn expanded_height(mut self, height: f32) -> Self {
        self.expanded_height = height.max(64.0);
        self
    }

    /// Sets the minimum collapsed app bar height in logical pixels.
    #[must_use]
    pub fn collapsed_height(mut self, height: f32) -> Self {
        self.collapsed_height = height.max(40.0);
        self
    }

    /// Sets the total scrollable viewport height in logical pixels.
    #[must_use]
    pub fn viewport_height(mut self, height: f32) -> Self {
        self.viewport_height = height.max(120.0);
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(160.0));
        self
    }

    /// Places a leading widget (such as a back button or icon) in the top bar row.
    #[must_use]
    pub fn leading(mut self, node: NodeId) -> Self {
        self.leading = Some(node);
        self
    }

    /// Appends a trailing action button or badge to the app bar row.
    #[must_use]
    pub fn action(mut self, node: NodeId) -> Self {
        self.actions.push(node);
        self
    }

    /// Appends multiple trailing action widgets to the app bar row.
    #[must_use]
    pub fn actions(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.actions.extend(nodes);
        self
    }

    /// Toggles the subtle accent surface wash on the expanded flexible banner.
    #[must_use]
    pub fn accent_banner(mut self, enabled: bool) -> Self {
        self.accent_banner = enabled;
        self
    }

    /// Overrides the scroll offset used to compute collapse progress (useful for programmatic previews).
    #[must_use]
    pub fn scroll_override(mut self, offset_px: Option<f32>) -> Self {
        self.scroll_override = offset_px;
        self
    }

    /// Sets a custom animation key for independent spring smoothing.
    #[must_use]
    pub fn id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
    }

    /// Builds the collapsing [`SliverAppBar`] and scrollable body into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let expanded_h = self.expanded_height.max(self.collapsed_height + 16.0);
        let collapsed_h = self.collapsed_height;
        let scroll_y = self
            .scroll_override
            .unwrap_or_else(|| arena.scroll_offset(self.scroll_id));

        let raw_t = compute_sliver_progress(scroll_y, expanded_h, collapsed_h);
        let t = arena.animate_spring(self.anim_id, raw_t).clamp(0.0, 1.0);

        let cur_h = match self.mode {
            SliverAppBarMode::Floating if t > 0.85 => collapsed_h * 0.92,
            _ => expanded_h - (expanded_h - collapsed_h) * t,
        };

        // Top toolbar row (always visible: leading + compact title when collapsed + actions)
        let mut left_items = Vec::new();
        if let Some(lead) = self.leading {
            left_items.push(lead);
        }
        if t > 0.55 {
            let compact_title = text_semibold(
                arena,
                &self.title,
                c.text.with_alpha(((t - 0.55) / 0.45).clamp(0.0, 1.0)),
                theme.type_scale.label,
            );
            left_items.push(compact_title);
        }
        let left_group = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(left_items)
            .build(arena);
        let right_group = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(self.actions)
            .build(arena);
        let toolbar = div()
            .row()
            .w_full()
            .h(collapsed_h)
            .items_center()
            .justify_between()
            .px(theme.space.md)
            .children([left_group, right_group])
            .build(arena);

        // Expanded flexible title block (fades smoothly as user scrolls down)
        let expand_alpha = (1.0 - t * 1.45).clamp(0.0, 1.0);
        let mut header_children = vec![toolbar];
        if expand_alpha > 0.04 && cur_h > collapsed_h + 12.0 {
            let title_size = 22.0 - 5.0 * t;
            let mut hero_items = vec![text_bold(
                arena,
                &self.title,
                c.text.with_alpha(expand_alpha),
                title_size,
            )];
            if let Some(sub) = &self.subtitle {
                hero_items.push(text(
                    arena,
                    sub,
                    c.text_muted.with_alpha(expand_alpha),
                    theme.type_scale.small,
                ));
            }
            let hero_block = div()
                .col()
                .w_full()
                .px(theme.space.md)
                .py(theme.space.xs)
                .gap(3.0)
                .translate(0.0, -8.0 * t)
                .children(hero_items)
                .build(arena);
            header_children.push(hero_block);
        }

        let header_bg = if self.accent_banner {
            let tint = match self.mode {
                SliverAppBarMode::Stretch => 0.16 * (1.0 - t),
                _ => 0.09 * (1.0 - t),
            };
            if tint > 0.01 {
                c.surface.lerp(c.accent, tint)
            } else {
                c.elevated
            }
        } else if t > 0.4 {
            c.elevated
        } else {
            c.surface
        };

        let header = div()
            .col()
            .w_full()
            .h(cur_h)
            .shrink_0()
            .justify_between()
            .clip()
            .bg(header_bg)
            .border(BORDER_W, if t > 0.3 { c.border_strong } else { c.border })
            .children(header_children)
            .build(arena);

        let body_h = (self.viewport_height - cur_h).max(60.0);
        let scroll_body = div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .p(theme.space.sm)
            .gap(theme.space.sm)
            .scroll_y(self.scroll_id)
            .children(self.body_children)
            .build(arena);

        let mut root = div()
            .col()
            .h(self.viewport_height)
            .clip()
            .bg(c.canvas)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg);
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        root.children([header, scroll_body]).build(arena)
    }
}
