use crate::BORDER_W;
use eayui_core::{
    BorderSides, EayTheme, NodeId, ScrollId, UiArena, div, text, text_bold, text_semibold,
};

/// Scroll collapse behaviour for [`SliverAppBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SliverAppBarMode {
    /// Header shrinks smoothly from `expanded_height` to `collapsed_height` and stays pinned.
    #[default]
    Pinned,
    /// Header scrolls away with the content; the compact toolbar slides back in on
    /// any upward scroll and hides again on scroll down.
    Floating,
    /// Pinned, with a stronger accent wash; overscrolling at the top stretches the hero.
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

    /// Sets the state key (floating-toolbar bookkeeping); defaults to one derived
    /// from the scroll id, so only needed for two bars sharing a scroll id.
    #[must_use]
    pub fn id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
    }

    /// Builds the collapsing [`SliverAppBar`] and scrollable body into `arena`.
    ///
    /// The body scrolls in one container under the header, which sits on top: the
    /// header shrinks by exactly the scrolled distance, so its bottom edge stays glued
    /// to the content (collapse first, then scroll) instead of both moving at once.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let expanded_h = self.expanded_height.max(self.collapsed_height + 16.0);
        let collapsed_h = self.collapsed_height;
        // The visual (spring-damped) offset: the header follows the content exactly.
        let y = self
            .scroll_override
            .unwrap_or_else(|| arena.visual_scroll_offset(self.scroll_id));
        let span = expanded_h - collapsed_h;

        let (cur_h, slide) = match self.mode {
            SliverAppBarMode::Pinned => ((expanded_h - y).clamp(collapsed_h, expanded_h), 0.0),
            // Overscroll at the top (negative offset) stretches the hero.
            SliverAppBarMode::Stretch => ((expanded_h - y).max(collapsed_h), 0.0),
            SliverAppBarMode::Floating => {
                // Toolbar reveal `0..=collapsed_h`: scrolling down hides it, any
                // scroll up brings it back, wherever the content is.
                let (last_key, reveal_key) =
                    (self.anim_id ^ 0x4C41_5354, self.anim_id ^ 0x5245_5645);
                let last = arena.auto_f32(last_key, y);
                let reveal =
                    (arena.auto_f32(reveal_key, collapsed_h) - (y - last)).clamp(0.0, collapsed_h);
                arena.set_auto_f32(last_key, y);
                arena.set_auto_f32(reveal_key, reveal);
                let h = (expanded_h - y).max(reveal).clamp(0.0, expanded_h);
                (h.max(collapsed_h), (collapsed_h - h).max(0.0))
            }
        };
        let t = ((expanded_h - cur_h) / span).clamp(0.0, 1.0);
        let stretch = ((cur_h - expanded_h) / expanded_h).max(0.0);

        // Toolbar: leading + compact title (fades in near collapse) + actions.
        let mut left_items = Vec::new();
        if let Some(lead) = self.leading {
            left_items.push(lead);
        }
        let compact_a = ((t - 0.6) / 0.4).clamp(0.0, 1.0);
        if compact_a > 0.01 {
            left_items.push(text_semibold(
                arena,
                &self.title,
                c.text.with_alpha(compact_a),
                theme.type_scale.label,
            ));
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
            .shrink_0()
            .items_center()
            .justify_between()
            .px(theme.space.md)
            .children([left_group, right_group])
            .build(arena);

        // Hero title: shrinks and fades out as the header collapses.
        let mut header_children = vec![toolbar];
        let hero_a = (1.0 - t * 1.6).clamp(0.0, 1.0);
        if hero_a > 0.02 {
            let size = (24.0 - 6.0 * t) * (1.0 + stretch * 0.25);
            let mut hero = vec![text_bold(
                arena,
                &self.title,
                c.text.with_alpha(hero_a),
                size,
            )];
            if let Some(sub) = &self.subtitle {
                hero.push(text(
                    arena,
                    sub,
                    c.text_muted.with_alpha(hero_a),
                    theme.type_scale.small,
                ));
            }
            header_children.push(
                div()
                    .col()
                    .w_full()
                    .px(theme.space.md)
                    .pb(theme.space.md)
                    .gap(3.0)
                    .translate(0.0, 10.0 * t)
                    .children(hero)
                    .build(arena),
            );
        }

        let wash = match self.mode {
            SliverAppBarMode::Stretch => 0.18,
            _ => 0.10,
        } * (1.0 - t);
        let header_bg = if self.accent_banner && wash > 0.005 {
            c.surface.lerp(c.accent, wash)
        } else {
            c.surface
        };
        let mut header = div()
            .col()
            .w_full()
            .h(cur_h)
            .justify_between()
            .clip()
            .bg(header_bg)
            .translate(0.0, -slide)
            .border_sides(BorderSides::only(
                0.0,
                0.0,
                BORDER_W,
                0.0,
                c.border.with_alpha(0.4 + 0.6 * t),
            ))
            .children(header_children);
        if t > 0.98 {
            header = header.shadow(10.0, 2.0, eayui_core::Rgba::rgba8(0, 0, 0, 46));
        }
        let header = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .child(header.build(arena))
            .build(arena);

        // Spacer = expanded header, so content starts right under it.
        let spacer = div().h(expanded_h).shrink_0().build(arena);
        let body = div()
            .col()
            .w_full()
            .p(theme.space.sm)
            .gap(theme.space.sm)
            .children(self.body_children)
            .build(arena);
        let scroll = div()
            .col()
            .w_full()
            .h(self.viewport_height)
            .scroll_y(self.scroll_id)
            .children([spacer, body])
            .build(arena);

        let mut root = div()
            .col()
            .h(self.viewport_height)
            .clip()
            .bg(c.canvas)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg);
        root = match self.width {
            Some(w) => root.w(w),
            None => root.w_full(),
        };
        root.children([scroll, header]).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header_height(arena: &UiArena, root: NodeId) -> f32 {
        let overlay = arena.nodes[root].children[1];
        let header = arena.nodes[overlay].children[0];
        arena.nodes[header]
            .style
            .height
            .expect("fixed header height")
    }

    #[test]
    fn pinned_header_shrinks_by_the_scrolled_distance() {
        let theme = EayTheme::dark();
        for (y, want) in [(0.0, 136.0), (40.0, 96.0), (500.0, 48.0)] {
            let mut arena = UiArena::default();
            let root = SliverAppBar::new("Inbox", 9, [])
                .scroll_override(Some(y))
                .build(&mut arena, &theme);
            assert_eq!(header_height(&arena, root), want, "scroll {y}");
        }
    }

    #[test]
    fn floating_toolbar_hides_on_scroll_down_and_returns_on_scroll_up() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let frame = |arena: &mut UiArena, y: f32| {
            arena.clear();
            let root = SliverAppBar::new("Feed", 4, [])
                .mode(SliverAppBarMode::Floating)
                .scroll_override(Some(y))
                .build(arena, &theme);
            let overlay = arena.nodes[root].children[1];
            arena.nodes[arena.nodes[overlay].children[0]]
                .style
                .translate_y
        };
        assert_eq!(frame(&mut arena, 0.0), 0.0);
        assert_eq!(frame(&mut arena, 400.0), -48.0, "scrolled down: hidden");
        assert_eq!(frame(&mut arena, 380.0), -28.0, "scrolling up reveals it");
        assert_eq!(frame(&mut arena, 300.0), 0.0, "fully back");
    }
}
