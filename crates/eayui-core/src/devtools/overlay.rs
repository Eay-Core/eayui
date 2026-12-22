//! In-window overlay: performance badge, hover-to-inspect and layout outlines (#249).
//!
//! The overlay is its own small tree in its own arena. It is laid out and emitted after the
//! app's frame, so the app's layout, hit-testing, focus and counters never see it.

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

const FONT_SIZE: f32 = 11.0;
/// Space between the badge or label and what it must not touch.
const EDGE: f32 = 8.0;

/// Overlay state of one window.
#[derive(Default)]
pub(crate) struct Overlay {
    open: bool,
    picking: bool,
    outlines: bool,
    /// Node under the pointer while picking, or the one last clicked.
    selected: Option<NodeId>,
    /// A press on the overlay was handled here, so its release must not reach the app.
    pressed: bool,
    arena: UiArena,
}

impl Overlay {
    /// F12 opens and closes the overlay; Escape ends picking, then drops the selection.
    /// Returns `true` when the key was meant for the overlay.
    pub(crate) fn key(&mut self, key: NamedKey) -> bool {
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

    /// Whether pointer movement belongs to the overlay (the app must not show hover states).
    pub(crate) fn picking(&self) -> bool {
        self.picking
    }

    /// Tracks the node under the pointer while picking. Returns `true` if it changed.
    pub(crate) fn pointer_moved(
        &mut self,
        frame: Option<&InspectSnapshot>,
        x: f32,
        y: f32,
    ) -> bool {
        if !self.picking {
            return false;
        }
        let over_badge = self.arena.hit_test(x, y).is_some();
        let hit = frame.filter(|_| !over_badge).and_then(|f| f.node_at(x, y));
        std::mem::replace(&mut self.selected, hit) != hit
    }

    /// Handles a press at `(x, y)`. Returns `true` when the app must not see it.
    pub(crate) fn pressed(&mut self, frame: Option<&InspectSnapshot>, x: f32, y: f32) -> bool {
        if !self.open {
            return false;
        }
        match self.arena.hit_test(x, y) {
            Some(PICK) => {
                self.picking = !self.picking;
                self.selected = None;
            }
            Some(OUTLINES) => self.outlines = !self.outlines,
            _ if self.picking => {
                // Keep the clicked node highlighted and give the pointer back to the app.
                self.pointer_moved(frame, x, y);
                self.picking = false;
            }
            _ => return false,
        }
        self.pressed = true;
        true
    }

    /// Whether the current press started on the overlay.
    pub(crate) fn holds_press(&self) -> bool {
        self.pressed
    }

    /// Handles a release. Returns `true` when the matching press was handled by the overlay.
    pub(crate) fn released(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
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
        if let Some(node) = self.selected.and_then(|id| frame.nodes.get(id)) {
            self.box_model(node, &theme, &mut layers);
            layers.push(self.label(node, self.selected.unwrap_or(0), frame, &theme, text));
        }
        layers.push(self.badge(frame, &theme));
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
                ring(s, margin, c.warning)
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
        let left = seen.x.min(frame.viewport.0 - width - EDGE).max(EDGE);
        let lines: Vec<NodeId> = lines
            .iter()
            .map(|(t, color)| self.line(t, *color))
            .collect();
        panel(theme)
            .inset(Some(top.max(EDGE)), None, None, Some(left))
            .children(lines)
            .build(&mut self.arena)
    }

    /// Frame timings, counts and the overlay's two switches, in the bottom right corner.
    fn badge(&mut self, frame: &InspectSnapshot, theme: &EayTheme) -> NodeId {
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
        ];
        let switches = switches.map(|(name, id, on)| {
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
        });
        rows.push(
            div()
                .row()
                .gap(6.0)
                .pt(4.0)
                .children(switches)
                .build(&mut self.arena),
        );
        panel(theme)
            .inset(None, Some(EDGE), Some(EDGE), None)
            .children(rows)
            .build(&mut self.arena)
    }

    fn line(&mut self, content: &str, color: Rgba) -> NodeId {
        let node = text_mono(&mut self.arena, content, color, FONT_SIZE);
        text_no_wrap(&mut self.arena, node)
    }
}

/// An empty box at `area`, relative to its parent.
fn placed(area: Rect) -> crate::DivBuilder {
    div()
        .absolute()
        .inset(Some(area.y), None, None, Some(area.x))
        .w(area.width)
        .h(area.height)
}

fn panel(theme: &EayTheme) -> crate::DivBuilder {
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
