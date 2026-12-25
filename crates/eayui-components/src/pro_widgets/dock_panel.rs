//! `DockPanel`: multi-pane dockable IDE / workspace frame with resizable,
//! collapsible and scrollable `Left` / `Right` / `Bottom` panes around a centre.

pub use super::dock_panel_parts::DockPane;
use super::dock_panel_parts::{pane_header, splitter_action};
use crate::icons::{Icon, IconKind};
use crate::{Button, ButtonSize, ButtonVariant};
use eayui_core::{
    AccessRole, Accessible, Action, CursorStyle, EayTheme, NodeId, UiArena, div, text,
    text_semibold,
};

/// Dockable region identifier for [`DockPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DockRegion {
    /// Left collapsible explorer/navigation pane.
    Left,
    /// Right collapsible inspector/properties pane.
    Right,
    /// Bottom collapsible console/terminal pane.
    Bottom,
}

impl DockRegion {
    pub(super) const fn salt(self) -> u64 {
        match self {
            Self::Left => 0x4C,
            Self::Right => 0x52,
            Self::Bottom => 0x42,
        }
    }

    const fn icon(self) -> IconKind {
        match self {
            Self::Left => IconKind::PanelLeft,
            Self::Right => IconKind::PanelRight,
            Self::Bottom => IconKind::PanelBottom,
        }
    }

    /// Allowed size range (width, or height for `Bottom`).
    fn clamp(self, size: f32, frame_h: f32) -> f32 {
        match self {
            Self::Bottom => size.clamp(64.0, (frame_h - 150.0).max(64.0)),
            _ => size.clamp(120.0, 560.0),
        }
    }
}

/// Multi-pane dockable IDE/workspace frame (`Left` explorer, `Center` editor,
/// `Right` inspector, and `Bottom` console). Panes collapse from the top-bar
/// toggles or their close button, resize by dragging the splitter between them
/// (sizes persist in the arena) and scroll their own content. On compact
/// viewports (< 768px) the side panes slide over the centre as drawers and
/// the top-bar toggles shrink to icons.
#[derive(Debug, Clone)]
pub struct DockPanel<'a> {
    title: &'a str,
    center_title: &'a str,
    center_body: NodeId,
    left: Option<DockPane<'a>>,
    right: Option<DockPane<'a>>,
    bottom: Option<DockPane<'a>>,
    height: f32,
    resizable: bool,
    status: Option<&'a str>,
    id: Option<u64>,
}

impl<'a> DockPanel<'a> {
    /// Creates a new [`DockPanel`] with a workspace `title` and central document body.
    #[must_use]
    pub const fn new(title: &'a str, center_title: &'a str, center_body: NodeId) -> Self {
        Self {
            title,
            center_title,
            center_body,
            left: None,
            right: None,
            bottom: None,
            height: 320.0,
            resizable: true,
            status: None,
            id: None,
        }
    }

    /// Attaches a collapsible left dock pane.
    #[must_use]
    pub const fn left_pane(mut self, pane: DockPane<'a>) -> Self {
        self.left = Some(pane);
        self
    }

    /// Attaches a collapsible right dock pane.
    #[must_use]
    pub const fn right_pane(mut self, pane: DockPane<'a>) -> Self {
        self.right = Some(pane);
        self
    }

    /// Attaches a collapsible bottom dock pane.
    #[must_use]
    pub const fn bottom_pane(mut self, pane: DockPane<'a>) -> Self {
        self.bottom = Some(pane);
        self
    }

    /// Sets the total height of the dock workspace frame.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Enables (default) or disables drag-to-resize splitters between panes.
    #[must_use]
    pub const fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Text on the left of the status bar (defaults to the centre title).
    #[must_use]
    pub const fn status(mut self, status: &'a str) -> Self {
        self.status = Some(status);
        self
    }

    /// State key for pane sizes, scroll and uncontrolled open state (defaults to
    /// one derived from the title; set it when two panels share a title).
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }

    /// Builds the multi-pane dockable GPU workspace frame.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let base = self.id.unwrap_or_else(|| {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            (self.title, self.center_title).hash(&mut h);
            h.finish()
        });
        let frame_h = self.height.max(180.0);
        let compact = arena.is_compact();
        for (region, pane) in [
            (DockRegion::Left, &mut self.left),
            (DockRegion::Right, &mut self.right),
            (DockRegion::Bottom, &mut self.bottom),
        ] {
            if let Some(p) = pane {
                let mut act = Some(p.on_toggle);
                crate::auto::bool_opt(arena, &mut act, &mut p.open, (base, region));
                p.on_toggle = act.unwrap_or(p.on_toggle);
            }
        }

        // Top bar: workspace title + one icon toggle per pane.
        let mut toggles = Vec::new();
        for (region, pane) in [
            (DockRegion::Left, self.left),
            (DockRegion::Bottom, self.bottom),
            (DockRegion::Right, self.right),
        ] {
            if let Some(p) = pane {
                toggles.push(
                    Button::new(if compact { "" } else { p.title })
                        .a11y_label(p.title)
                        .leading_icon(region.icon())
                        .variant(if p.open {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Xs)
                        .on_click(Action::from_id(p.on_toggle))
                        .build(arena, theme),
                );
            }
        }
        let brand = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([
                Icon::new(IconKind::Grid)
                    .size(13.0)
                    .color(c.accent)
                    .build(arena, theme),
                text_semibold(arena, self.title, c.text, theme.type_scale.small),
            ])
            .build(arena);
        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(c.elevated)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([brand, div().row().gap(4.0).children(toggles).build(arena)])
            .build(arena);

        let mut mid = Vec::new();
        let mut drawers = Vec::new();
        if compact {
            for (region, pane) in [
                (DockRegion::Left, self.left),
                (DockRegion::Right, self.right),
            ] {
                if let Some(p) = pane.filter(|p| p.open) {
                    drawers.extend(self.drawer(arena, theme, base, region, p));
                }
            }
        } else if let Some(lp) = self.left.filter(|p| p.open) {
            let w = self.pane_size(arena, base, DockRegion::Left, lp.size, frame_h);
            mid.push(self.pane(arena, theme, base, DockRegion::Left, lp, Some(w)));
            mid.push(self.splitter(arena, theme, base, DockRegion::Left));
        }
        let center_hdr = pane_header(arena, theme, self.center_title, &[], None);
        let center_area = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .p(12.0)
            .scroll_y(base ^ 0x43_454E)
            .child(self.center_body)
            .build(arena);
        let mut center = vec![center_hdr, center_area];
        if let Some(bp) = self.bottom.filter(|p| p.open) {
            let h = self.pane_size(arena, base, DockRegion::Bottom, bp.size, frame_h);
            center.push(self.splitter(arena, theme, base, DockRegion::Bottom));
            center.push(self.pane(arena, theme, base, DockRegion::Bottom, bp, Some(h)));
        }
        mid.push(
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .h_full()
                .bg(c.canvas)
                .children(center)
                .build(arena),
        );
        if let Some(rp) = self.right.filter(|p| p.open && !compact) {
            let w = self.pane_size(arena, base, DockRegion::Right, rp.size, frame_h);
            mid.push(self.splitter(arena, theme, base, DockRegion::Right));
            mid.push(self.pane(arena, theme, base, DockRegion::Right, rp, Some(w)));
        }
        let workspace = div()
            .row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .children(mid.into_iter().chain(drawers))
            .build(arena);

        let open = [self.left, self.right, self.bottom]
            .iter()
            .filter(|p| p.is_some_and(|p| p.open))
            .count();
        let status_foot = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(4.0)
            .bg(c.elevated)
            .border_sides(eayui_core::BorderSides::only(1.0, 0.0, 0.0, 0.0, c.border))
            .children([
                text(
                    arena,
                    self.status.unwrap_or(self.center_title),
                    c.text_muted,
                    10.5,
                ),
                text(
                    arena,
                    format!("{} of 4 panes", open + 1),
                    c.text_muted,
                    10.5,
                ),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .h(frame_h)
            .clip()
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(theme.radius.lg)
            .children([top_bar, workspace, status_foot])
            .build(arena)
    }

    /// Compact-mode side pane: a scrim that closes it plus the pane floating
    /// over the centre, pinned to its own edge.
    fn drawer(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        base: u64,
        region: DockRegion,
        p: DockPane<'_>,
    ) -> [NodeId; 2] {
        let scrim = div()
            .absolute()
            .inset_all(0.0)
            // Layers of their own: text is drawn after every box of the same layer.
            .z_index(1)
            .bg(theme.colors.canvas.with_alpha(0.52))
            .accessible(Accessible::new(
                AccessRole::Button,
                format!("Close {}", p.title),
            ))
            .on_click(Action::from_id(p.on_toggle))
            .build(arena);
        let w = arena.fit_width(p.size.max(220.0), 24.0);
        let pane = self.pane(arena, theme, base, region, p, Some(w));
        let (left, right) = match region {
            DockRegion::Left => (Some(0.0), None),
            _ => (None, Some(0.0)),
        };
        let wrap = div()
            .col()
            .absolute()
            .inset(Some(0.0), right, Some(0.0), left)
            .z_index(2)
            .border(1.0, theme.colors.border)
            .box_shadow(theme.shadow.lg)
            .blocks_pointer()
            .child(pane)
            .build(arena);
        [scrim, wrap]
    }

    /// Current size of `region`: the app's preferred size, or the size the user
    /// dragged it to (live while dragging, kept afterwards).
    fn pane_size(
        &self,
        arena: &mut UiArena,
        base: u64,
        region: DockRegion,
        preferred: f32,
        frame_h: f32,
    ) -> f32 {
        let key = base ^ (region.salt() << 40);
        let committed = region.clamp(arena.auto_f32(key, preferred), frame_h);
        if !self.resizable {
            return region.clamp(preferred, frame_h);
        }
        let act = splitter_action(base, region);
        let live_key = key ^ 0x11FE;
        if let Some(drag) = arena.drag.filter(|d| d.source == act) {
            let (dx, dy) = drag.delta();
            let delta = match region {
                DockRegion::Left => dx,
                DockRegion::Right => -dx,
                DockRegion::Bottom => -dy,
            };
            let live = region.clamp(committed + delta, frame_h);
            arena.set_auto_f32(live_key, live);
            return live;
        }
        if let Some(live) = arena.take_auto_f32(live_key) {
            arena.set_auto_f32(key, live);
            return live;
        }
        committed
    }

    /// Draggable hairline between a pane and the centre (wider invisible grab area).
    fn splitter(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        base: u64,
        region: DockRegion,
    ) -> NodeId {
        let c = &theme.colors;
        let act = splitter_action(base, region);
        let active = arena.drag.is_some_and(|d| d.source == act);
        let line = if active { c.accent } else { c.border };
        let bottom = region == DockRegion::Bottom;
        let hair = if bottom {
            div().w_full().h(1.0).bg(line)
        } else {
            div().w(1.0).h_full().bg(line)
        }
        .build(arena);
        let mut grip = if bottom {
            div().col().w_full().h(5.0).justify_center()
        } else {
            div().row().w(5.0).h_full().justify_center()
        }
        .shrink_0()
        .child(hair);
        if self.resizable {
            let label = match region {
                DockRegion::Left => "Resize left pane",
                DockRegion::Right => "Resize right pane",
                DockRegion::Bottom => "Resize bottom pane",
            };
            grip = grip
                .hover_bg(c.accent.with_alpha(0.22))
                .cursor(if bottom {
                    CursorStyle::RowResize
                } else {
                    CursorStyle::ColResize
                })
                .accessible(Accessible::new(AccessRole::Slider, label))
                .on_drag(Action::from_id(act));
        }
        grip.build(arena)
    }

    #[allow(clippy::too_many_arguments)]
    fn pane(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        base: u64,
        region: DockRegion,
        p: DockPane<'_>,
        size: Option<f32>,
    ) -> NodeId {
        let (tabs, content) = p.resolve_tabs(arena, (base, region));
        let hdr = pane_header(arena, theme, p.title, &tabs, Some(p.on_toggle));
        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .p(8.0)
            .scroll_y(base ^ (region.salt() << 32))
            .child(content)
            .build(arena);
        let mut col = div()
            .col()
            .shrink_0()
            .bg(theme.colors.canvas)
            .children([hdr, body]);
        col = match (region, size) {
            (DockRegion::Bottom, Some(h)) => col.w_full().h(h),
            (_, Some(w)) => col.w(w).h_full(),
            _ => col,
        };
        col.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::{AUTO_ACTION, DragSession, Rect};

    #[test]
    fn dragging_the_left_splitter_resizes_and_keeps_the_size() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let panel = |arena: &mut UiArena| {
            let body = div().build(arena);
            let left = div().build(arena);
            DockPanel::new("IDE", "main.rs", body)
                .left_pane(DockPane::new(
                    "Explorer",
                    true,
                    180.0,
                    left,
                    Action::from_id(AUTO_ACTION),
                ))
                .id(7)
        };
        let size = |arena: &mut UiArena| {
            let p = panel(arena);
            p.pane_size(arena, 7, DockRegion::Left, 180.0, 320.0)
        };
        assert_eq!(size(&mut arena), 180.0);
        arena.drag = Some(DragSession {
            source: splitter_action(7, DockRegion::Left),
            source_bounds: Rect::default(),
            start: (100.0, 50.0),
            pos: (160.0, 50.0),
            target: None,
            target_bounds: None,
        });
        assert_eq!(size(&mut arena), 240.0, "live while dragging");
        arena.drag = None;
        assert_eq!(size(&mut arena), 240.0, "committed on release");
        assert_eq!(size(&mut arena), 240.0, "and kept");
        let _ = panel(&mut arena).build(&mut arena, &theme);
    }

    #[test]
    fn tabbed_pane_should_show_the_active_tab_body() {
        let mut arena = UiArena::default();
        let (a, b) = (div().build(&mut arena), div().build(&mut arena));
        let tabs = [("Terminal", a), ("Problems", b)];
        let auto = DockPane::new("Panel", true, 120.0, a, Action::from_id(AUTO_ACTION)).tabs(&tabs);
        let (strip, body) = auto.resolve_tabs(&mut arena, (7, DockRegion::Bottom));
        assert_eq!((strip.len(), body), (2, a));
        assert!(strip[0].2 && !strip[1].2);
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        struct TabPick(usize);
        impl eayui_core::Message for TabPick {}
        let controlled = auto.active_tab(1, TabPick);
        let (strip, body) = controlled.resolve_tabs(&mut arena, (7, DockRegion::Bottom));
        assert_eq!((body, strip[1].2), (b, true));
        assert_ne!(strip[0].1, strip[1].1);
    }

    #[test]
    fn compact_viewport_turns_side_panes_into_drawers() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.viewport_width = 390.0;
        let body = div().build(&mut arena);
        let left = div().build(&mut arena);
        let frame = DockPanel::new("IDE", "main.rs", body)
            .left_pane(DockPane::new(
                "Explorer",
                true,
                240.0,
                left,
                Action::from_id(5),
            ))
            .build(&mut arena, &theme);
        let workspace = arena.nodes[frame].children[1];
        // centre column + scrim + floating pane, no splitter.
        let kids = &arena.nodes[workspace].children;
        assert_eq!(kids.len(), 3);
        let layer = |i: usize| arena.nodes[kids[i]].style.z_index;
        assert!(layer(0) < layer(1) && layer(1) < layer(2));
    }
}
