//! In-window overlay: performance badge, hover-to-inspect and layout outlines (#249).
//!
//! The overlay is its own small tree in its own arena. It is laid out and emitted after the
//! app's frame, so the app's layout, hit-testing, focus and counters never see it.

use super::events::event_list;
use super::panel::Panel;
use super::{InspectNode, InspectSnapshot};
use crate::element::{
    Align, BorderStyle, BoxStyle, FontFamily, FontWeight, NodeId, Rect, UiArena, div, text_mono,
    text_no_wrap,
};
use crate::error::Result;
use crate::layout::compute_layout;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::text::TextEngine;
use crate::theme::{EayTheme, Rgba};
use winit::keyboard::NamedKey;

/// Click ids inside the overlay's own arena.
const PICK: u64 = 1;
const OUTLINES: u64 = 2;
const TREE: u64 = 3;
const EVENTS: u64 = 4;
const WINDOW: u64 = 5;

/// Whether the panel can move to a window of its own.
const HAS_WINDOWS: bool = cfg!(not(any(
    target_arch = "wasm32",
    target_os = "ios",
    target_os = "android"
)));

const FONT_SIZE: f32 = 11.0;
/// Space between the badge or label and what it must not touch.
pub(super) const EDGE: f32 = 8.0;

/// Overlay state of one window.
#[derive(Default)]
pub(crate) struct Overlay {
    open: bool,
    picking: bool,
    outlines: bool,
    events: bool,
    /// Node under the pointer while picking, or the one last clicked here or in the tree.
    /// shortcut: ids are positions in the tree, so the selection moves to another node when
    /// nodes are added before it; give nodes a stable identity if that gets in the way.
    selected: Option<NodeId>,
    panel: Option<Panel>,
    /// The panel shows in a window of its own instead of docked here.
    detached: bool,
    /// A press on the overlay was handled here, so its release must not reach the app.
    pressed: bool,
    arena: UiArena,
}

impl Overlay {
    /// Whether the overlay shows and takes clicks.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// F12 opens and closes the overlay; Escape ends picking, then drops the selection.
    /// `in_panel_window` tells which window has the keyboard while the panel is detached.
    /// Returns `true` when the key was meant for the overlay.
    pub(crate) fn key(&mut self, key: NamedKey, in_panel_window: bool) -> bool {
        if key != NamedKey::F12
            && in_panel_window == self.detached
            && let Some(panel) = &mut self.panel
            && panel.key(key, &mut self.selected)
        {
            return true;
        }
        match key {
            NamedKey::F12 => self.toggle(),
            NamedKey::Escape if self.open && (self.picking || self.selected.is_some()) => {
                self.picking = false;
                self.selected = None;
            }
            _ => return false,
        }
        true
    }

    /// Opens or closes the overlay. Closing resets it.
    pub(crate) fn toggle(&mut self) {
        let open = !self.open;
        *self = Self {
            open,
            ..Self::default()
        };
    }

    /// Whether the pointer at `(x, y)` belongs to the overlay (the app must not show hover states).
    pub(crate) fn owns_pointer(&self, x: f32) -> bool {
        self.picking || self.pressed || self.over_panel(x)
    }

    fn docked(&self) -> Option<&Panel> {
        self.panel.as_ref().filter(|_| !self.detached)
    }

    fn over_panel(&self, x: f32) -> bool {
        self.docked().is_some_and(|p| p.covers(x))
    }

    /// Whether the panel wants a window of its own.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn is_detached(&self) -> bool {
        self.detached
    }

    /// The detached panel, for events in its window.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn panel_window(&mut self) -> Option<&mut Panel> {
        self.panel.as_mut().filter(|_| self.detached)
    }

    fn detach(&mut self, detached: bool) {
        self.detached = detached;
        let panel = self.panel.get_or_insert_default();
        panel.fill_window(detached);
        self.show_selected();
    }

    /// Closes the panel, docked or not.
    pub(crate) fn close_panel(&mut self) {
        self.panel = None;
        self.detached = false;
    }

    /// Draws the detached panel as the content of its window, `viewport` large.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn draw_panel_window(
        &mut self,
        arena: &mut UiArena,
        frame: &InspectSnapshot,
        viewport: (f32, f32),
    ) -> NodeId {
        let selected = self.selected.filter(|id| *id < frame.nodes.len());
        let panel = self.panel_window();
        let panel = panel.map(|p| p.draw(arena, frame, viewport, selected, &EayTheme::dark()));
        div()
            .w(viewport.0)
            .h(viewport.1)
            .children(panel)
            .build(arena)
    }

    /// Whether the pointer at `x` can resize the panel.
    pub(crate) fn on_grip(&self, x: f32) -> bool {
        self.docked().is_some_and(|p| p.on_grip(x))
    }

    /// Whether typed characters go to the search box.
    pub(crate) fn wants_text(&self) -> bool {
        self.docked().is_some_and(Panel::wants_text)
    }

    /// Adds typed characters to the search. Returns `false` when they are meant for the app.
    pub(crate) fn typed(&mut self, text: &str) -> bool {
        let wanted = self.wants_text();
        if let Some(panel) = self.panel.as_mut().filter(|_| wanted) {
            panel.typed(text);
        }
        wanted
    }

    /// Scrolls the panel. Returns `false` when the pointer is over the app.
    pub(crate) fn wheel(&mut self, x: f32, y: f32, dy: f32) -> bool {
        let over = self.over_panel(x);
        if let Some(panel) = self.panel.as_mut().filter(|_| over) {
            panel.wheel(y, dy);
        }
        over
    }

    /// Tracks the node under the pointer while picking. Returns `true` if it changed.
    pub(crate) fn pointer_moved(
        &mut self,
        frame: Option<&InspectSnapshot>,
        x: f32,
        y: f32,
    ) -> bool {
        let over_panel = self.over_panel(x);
        let docked = self.panel.as_mut().filter(|_| !self.detached);
        let panel_changed = docked.is_some_and(|p| p.pointer_moved(x, y));
        if !self.picking {
            return panel_changed;
        }
        let over_overlay = over_panel || self.arena.hit_test(x, y).is_some();
        let hit = frame
            .filter(|_| !over_overlay)
            .and_then(|f| f.node_at(x, y));
        let picked = std::mem::replace(&mut self.selected, hit) != hit;
        picked || panel_changed
    }

    /// Handles a press at `(x, y)`. Returns `true` when the app must not see it.
    pub(crate) fn pressed(&mut self, frame: Option<&InspectSnapshot>, x: f32, y: f32) -> bool {
        if !self.open {
            return false;
        }
        if self.over_panel(x) {
            self.press_panel(x, y);
            self.pressed = true;
            return true;
        }
        if let Some(panel) = &mut self.panel {
            panel.leave();
        }
        match self.arena.hit_test(x, y) {
            Some(TREE) if self.panel.is_some() => self.close_panel(),
            Some(TREE) => self.detach(false),
            Some(WINDOW) => self.detach(!self.detached),
            Some(PICK) => {
                self.picking = !self.picking;
                self.selected = None;
            }
            Some(OUTLINES) => self.outlines = !self.outlines,
            Some(EVENTS) => self.events = !self.events,
            _ if self.picking => {
                // Keep the clicked node highlighted and give the pointer back to the app.
                self.pointer_moved(frame, x, y);
                self.picking = false;
                self.panel.get_or_insert_default();
                self.show_selected();
            }
            _ => return false,
        }
        self.pressed = true;
        true
    }

    /// A press on the panel, in whichever window it is.
    pub(crate) fn press_panel(&mut self, x: f32, y: f32) {
        if let Some(row) = self.panel.as_mut().and_then(|p| p.pressed(x, y)) {
            self.selected = Some(row);
            self.picking = false;
        }
    }

    fn show_selected(&mut self) {
        if let (Some(panel), Some(id)) = (&mut self.panel, self.selected) {
            panel.show(id);
        }
    }

    /// Whether the current press started on the overlay.
    pub(crate) fn holds_press(&self) -> bool {
        self.pressed
    }

    /// Handles a release. Returns `true` when the matching press was handled by the overlay.
    pub(crate) fn released(&mut self) -> bool {
        if let Some(panel) = &mut self.panel {
            panel.released();
        }
        std::mem::take(&mut self.pressed)
    }

    #[cfg(test)]
    pub(super) fn selection(&self) -> Option<NodeId> {
        self.selected
    }

    #[cfg(test)]
    pub(super) fn arena_hit(&self, x: f32, y: f32) -> Option<u64> {
        self.arena.hit_test(x, y)
    }

    /// Appends the overlay to `list`, after everything the app drew.
    pub(crate) fn emit(
        &mut self,
        frame: &InspectSnapshot,
        scale_factor: f32,
        text: &mut TextEngine,
        list: &mut FrameDrawList,
    ) -> Result<()> {
        self.arena.clear();
        if !self.open {
            return Ok(());
        }
        let theme = EayTheme::dark();
        let (width, height) = frame.viewport;
        let mut layers = Vec::new();
        if self.outlines {
            let color = theme.colors.info.with_alpha(0.55);
            for &id in &frame.paint_order {
                let clip = frame.nodes[id].clip_rect;
                layers.extend(self.shape(
                    &frame.nodes[id],
                    frame.nodes[id].border_box,
                    clip,
                    |s| {
                        outline(s, color, BorderStyle::Solid);
                    },
                ));
            }
        }
        // Node ids belong to one frame; the tree may have shrunk since the pointer moved.
        self.selected = self.selected.filter(|id| *id < frame.nodes.len());
        let docked = self.panel.as_mut().filter(|_| !self.detached);
        let panel = docked.map(|p| {
            let node = p.draw(
                &mut self.arena,
                frame,
                frame.viewport,
                self.selected,
                &theme,
            );
            (node, p.width())
        });
        let free_width = width - panel.map_or(0.0, |(_, w)| w);
        let row = self.panel.as_ref().and_then(|p| p.hovered);
        if let Some(id) = row.or(self.selected)
            && let Some(node) = frame.nodes.get(id)
        {
            self.box_model(node, &theme, &mut layers);
            layers.push(self.label(node, id, frame, free_width, &theme, text));
        }
        if self.events {
            layers.push(event_list(&mut self.arena, frame, &theme));
        }
        layers.push(self.badge(frame, width - free_width, &theme));
        layers.extend(panel.map(|(node, _)| node));
        let root = div()
            .w(width)
            .h(height)
            .children(layers)
            .build(&mut self.arena);
        compute_layout(&mut self.arena, root, width, height, text)?;
        self.arena.scale_factor = scale_factor;
        collect_instances(&self.arena, root, scale_factor, text, list);
        Ok(())
    }

    /// Draws `area` of `node` where the node really is on screen, including its transform.
    fn shape(
        &mut self,
        node: &InspectNode,
        area: Rect,
        clip: Option<Rect>,
        style: impl FnOnce(&mut BoxStyle),
    ) -> Option<NodeId> {
        if area.width <= 0.0 || area.height <= 0.0 {
            return None;
        }
        let [a, b, ..] = node.transform;
        let center = (area.x + area.width * 0.5, area.y + area.height * 0.5);
        let (cx, cy) =
            crate::element::transform::transform_point(node.transform, center.0, center.1);
        let (clip_x, clip_y) = clip.map_or((0.0, 0.0), |c| (c.x, c.y));
        let mut shape = placed(Rect {
            x: cx - area.width * 0.5 - clip_x,
            y: cy - area.height * 0.5 - clip_y,
            ..area
        })
        .scale(a.hypot(b))
        .rotate(b.atan2(a).to_degrees());
        style(&mut shape.style);
        let shape = shape.build(&mut self.arena);
        let Some(clip) = clip else { return Some(shape) };
        Some(placed(clip).clip().child(shape).build(&mut self.arena))
    }

    /// Margin and padding as coloured rings around the content area. A dashed frame marks the
    /// clip rectangle when it hides part of the node.
    fn box_model(&mut self, node: &InspectNode, theme: &EayTheme, layers: &mut Vec<NodeId>) {
        let c = &theme.colors;
        let sides = |e: crate::EdgeInsets| [e.top, e.right, e.bottom, e.left].map(|v| v.max(0.0));
        let ring = |style: &mut BoxStyle, widths: [f32; 4], color: Rgba| {
            style.border_sides = widths;
            style.border_color = Some(color.with_alpha(0.38));
        };
        let (margin, padding) = (sides(node.style.margin), sides(node.style.padding));
        let clip = node.clip_rect;
        if margin.iter().any(|v| *v > 0.0) {
            layers.extend(self.shape(node, node.margin_box(), clip, |s| {
                ring(s, margin, c.warning);
            }));
        }
        layers.extend(self.shape(node, node.content_box(), clip, |s| {
            s.bg = Some(c.info.with_alpha(0.30));
        }));
        if padding.iter().any(|v| *v > 0.0) {
            layers.extend(self.shape(node, node.border_box, clip, |s| ring(s, padding, c.success)));
        }
        layers.extend(self.shape(node, node.border_box, clip, |s| {
            outline(s, c.info, BorderStyle::Solid);
        }));
        if let Some(clip) = node.hidden_by() {
            let mut frame = placed(clip);
            outline(
                &mut frame.style,
                c.danger,
                BorderStyle::Dashed {
                    dash: 4.0,
                    gap: 3.0,
                },
            );
            layers.push(frame.build(&mut self.arena));
        }
    }

    /// Name, source position and size of `node`, next to it and inside the window.
    fn label(
        &mut self,
        node: &InspectNode,
        id: NodeId,
        frame: &InspectSnapshot,
        free_width: f32,
        theme: &EayTheme,
        text: &mut TextEngine,
    ) -> NodeId {
        let b = node.border_box;
        let widget = frame.widget_of(id);
        let name = match widget {
            Some((owner, tag)) if owner == id => tag.name.to_string(),
            Some((_, tag)) => format!("Node {id} in {}", tag.name),
            None => format!("Node {id}"),
        };
        let mut lines = vec![(name, theme.colors.text)];
        if let Some((_, tag)) = widget {
            lines.push((
                format!("{}:{}", tag.file, tag.line),
                theme.colors.text_secondary,
            ));
        }
        let size = format!(
            "{:.1} × {:.1} @ ({:.1}, {:.1})",
            b.width, b.height, b.x, b.y
        );
        lines.push((size, theme.colors.text_secondary));
        if node.hidden_by().is_some() {
            lines.push((
                "partly hidden by a clipping parent".into(),
                theme.colors.danger,
            ));
        }

        let (mut width, mut height) = (0.0_f32, 0.0);
        for (line, _) in &lines {
            let (w, h) = text.measure_text_styled(
                line,
                FONT_SIZE,
                FontWeight::Regular,
                FontFamily::Mono,
                None,
            );
            width = width.max(w);
            height += h;
        }
        let (width, height) = (width + 2.0 * EDGE, height + 2.0 * EDGE);
        let seen = node.visible_bounds();
        let below = seen.y + seen.height + EDGE;
        let fits_below = below + height <= frame.viewport.1;
        let top = if fits_below {
            below
        } else {
            seen.y - EDGE - height
        };
        let left = seen.x.min(free_width - width - EDGE).max(EDGE);
        let lines: Vec<NodeId> = lines
            .iter()
            .map(|(t, color)| self.line(t, *color))
            .collect();
        panel(theme)
            .inset(Some(top.max(EDGE)), None, None, Some(left))
            .children(lines)
            .build(&mut self.arena)
    }

    /// Frame timings, counts and the overlay's switches, in the bottom right corner of the app.
    fn badge(&mut self, frame: &InspectSnapshot, right: f32, theme: &EayTheme) -> NodeId {
        let (s, c) = (&frame.stats, &theme.colors);
        let layout = if s.reused_layout { "reused" } else { "full" };
        let lines = [
            (format!("{:.0} fps  {:.1} ms", s.fps, s.total_ms), c.text),
            (
                format!(
                    "view {:.1}  layout {:.1}  emit {:.1}  gpu {:.1}",
                    s.view_ms, s.layout_ms, s.emit_ms, s.gpu_submit_ms
                ),
                c.text_secondary,
            ),
            (
                format!(
                    "{layout} layout  {} nodes  {} rects  {} glyphs  {} batches",
                    s.nodes, s.rects, s.glyphs, s.scissor_batches
                ),
                c.text_secondary,
            ),
        ];
        let mut rows: Vec<NodeId> = lines
            .iter()
            .map(|(t, color)| self.line(t, *color))
            .collect();
        let switches = [
            ("Pick", PICK, self.picking),
            ("Outlines", OUTLINES, self.outlines),
            ("Tree", TREE, self.panel.is_some()),
            ("Events", EVENTS, self.events),
            ("Window", WINDOW, self.detached),
        ];
        let shown = switches.len() - usize::from(!HAS_WINDOWS);
        let switches = switches.into_iter().take(shown);
        let switches: Vec<NodeId> = switches
            .map(|(name, id, on)| {
                let (bg, fg) = if on {
                    (c.accent, c.on_accent)
                } else {
                    (c.hover, c.text)
                };
                let name = self.line(name, fg);
                let switch = div()
                    .px(EDGE)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(bg)
                    .child(name)
                    .build(&mut self.arena);
                self.arena.nodes[switch].on_click = Some(id);
                switch
            })
            .collect();
        rows.push(
            div()
                .row()
                .gap(6.0)
                .pt(4.0)
                .children(switches)
                .build(&mut self.arena),
        );
        panel(theme)
            .inset(None, Some(right + EDGE), Some(EDGE), None)
            .children(rows)
            .build(&mut self.arena)
    }

    fn line(&mut self, content: &str, color: Rgba) -> NodeId {
        line(&mut self.arena, content, color)
    }
}

/// One line of small monospace text.
pub(super) fn line(arena: &mut UiArena, content: &str, color: Rgba) -> NodeId {
    let node = text_mono(arena, content, color, FONT_SIZE);
    text_no_wrap(arena, node)
}

/// An empty box at `area`, relative to its parent.
pub(super) fn placed(area: Rect) -> crate::DivBuilder {
    div()
        .absolute()
        .inset(Some(area.y), None, None, Some(area.x))
        .w(area.width)
        .h(area.height)
}

pub(super) fn panel(theme: &EayTheme) -> crate::DivBuilder {
    let mut panel = div()
        .absolute()
        .z_index(1)
        .p(EDGE)
        .rounded(theme.radius.md)
        .bg(theme.colors.elevated.with_alpha(0.96));
    panel.style.align_items = Some(Align::Start);
    outline(
        &mut panel.style,
        theme.colors.border_strong,
        BorderStyle::Solid,
    );
    panel
}

fn outline(style: &mut BoxStyle, color: Rgba, pattern: BorderStyle) {
    style.border_width = 1.0;
    style.border_sides = [1.0; 4];
    style.border_color = Some(color);
    style.border_style = pattern;
}
