use crate::theme::Rgba;
use std::collections::HashMap;

pub type NodeId = usize;
pub type ActionId = u64;
pub type ScrollId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDir {
    Row,
    Column,
}

#[derive(Debug, Clone)]
pub struct BoxStyle {
    pub direction: FlexDir,
    pub gap: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub flex_grow: f32,
    pub bg: Option<Rgba>,
    pub hover_bg: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub border_width: f32,
    pub radius: f32,
    pub clip: bool,
    pub scroll_id: Option<ScrollId>,
    pub z_index: i32,
    pub position_absolute: bool,
    pub inset: [Option<f32>; 4], // [top, right, bottom, left]
}

impl Default for BoxStyle {
    fn default() -> Self {
        Self {
            direction: FlexDir::Column,
            gap: 0.0,
            padding_x: 0.0,
            padding_y: 0.0,
            width: None,
            height: None,
            flex_grow: 0.0,
            bg: None,
            hover_bg: None,
            border_color: None,
            border_width: 0.0,
            radius: 0.0,
            clip: false,
            scroll_id: None,
            z_index: 0,
            position_absolute: false,
            inset: [None; 4],
        }
    }
}

#[derive(Debug, Clone)]
pub enum NodeKind {
    Container,
    Text {
        content: String,
        color: Rgba,
        font_size: f32,
    },
}

#[derive(Debug, Clone)]
pub struct UiNode {
    pub kind: NodeKind,
    pub style: BoxStyle,
    pub children: Vec<NodeId>,
    pub on_click: Option<ActionId>,
    pub computed_bounds: Rect,
    pub clip_rect: Option<Rect>,
    pub effective_z: i32,
    pub scroll_offset_y: f32,
    pub max_scroll_y: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }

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

#[derive(Default)]
pub struct UiArena {
    pub nodes: Vec<UiNode>,
    pub paint_order: Vec<NodeId>,
    pub hovered_action: Option<ActionId>,
    pub scroll_offsets: HashMap<ScrollId, f32>,
}

impl UiArena {
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.paint_order.clear();
    }

    pub fn alloc(&mut self, node: UiNode) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        id
    }

    pub fn is_hovered(&self, action_id: ActionId) -> bool {
        self.hovered_action == Some(action_id)
    }

    pub fn scroll_offset(&self, scroll_id: ScrollId) -> f32 {
        self.scroll_offsets.get(&scroll_id).copied().unwrap_or(0.0)
    }

    pub fn set_scroll_offset(&mut self, scroll_id: ScrollId, offset: f32) {
        self.scroll_offsets.insert(scroll_id, offset.max(0.0));
    }

    pub fn scroll_by(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(scroll_id) = node.style.scroll_id {
                let in_bounds = node.computed_bounds.contains(x, y)
                    && node.clip_rect.is_none_or(|clip| clip.contains(x, y));
                if in_bounds {
                    let current = self.scroll_offset(scroll_id);
                    let next = (current - delta_y).clamp(0.0, node.max_scroll_y);
                    if (next - current).abs() > f32::EPSILON {
                        self.scroll_offsets.insert(scroll_id, next);
                        return true;
                    }
                    return false;
                }
            }
        }
        false
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<ActionId> {
        let iter: Box<dyn Iterator<Item = NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if let Some(action) = node.on_click
                && node.computed_bounds.contains(x, y)
                && node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                return Some(action);
            }
        }
        None
    }
}

pub struct DivBuilder {
    style: BoxStyle,
    children: Vec<NodeId>,
    on_click: Option<ActionId>,
}

pub fn div() -> DivBuilder {
    DivBuilder {
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
    }
}

impl DivBuilder {
    pub fn row(mut self) -> Self {
        self.style.direction = FlexDir::Row;
        self
    }

    pub fn col(mut self) -> Self {
        self.style.direction = FlexDir::Column;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.style.gap = gap;
        self
    }

    pub fn p(mut self, padding: f32) -> Self {
        self.style.padding_x = padding;
        self.style.padding_y = padding;
        self
    }

    pub fn px(mut self, padding_x: f32) -> Self {
        self.style.padding_x = padding_x;
        self
    }

    pub fn py(mut self, padding_y: f32) -> Self {
        self.style.padding_y = padding_y;
        self
    }

    pub fn w(mut self, width: f32) -> Self {
        self.style.width = Some(width);
        self
    }

    pub fn h(mut self, height: f32) -> Self {
        self.style.height = Some(height);
        self
    }

    pub fn grow(mut self, factor: f32) -> Self {
        self.style.flex_grow = factor;
        self
    }

    pub fn bg(mut self, color: Rgba) -> Self {
        self.style.bg = Some(color);
        self
    }

    pub fn hover_bg(mut self, color: Rgba) -> Self {
        self.style.hover_bg = Some(color);
        self
    }

    pub fn border(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_width = width;
        self.style.border_color = Some(color);
        self
    }

    pub fn rounded(mut self, radius: f32) -> Self {
        self.style.radius = radius;
        self
    }

    pub fn clip(mut self) -> Self {
        self.style.clip = true;
        self
    }

    pub fn scroll_y(mut self, scroll_id: ScrollId) -> Self {
        self.style.clip = true;
        self.style.scroll_id = Some(scroll_id);
        self
    }

    pub fn z_index(mut self, z: i32) -> Self {
        self.style.z_index = z;
        self
    }

    pub fn absolute(mut self) -> Self {
        self.style.position_absolute = true;
        self
    }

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

    pub fn inset_all(self, value: f32) -> Self {
        self.inset(Some(value), Some(value), Some(value), Some(value))
    }

    pub fn on_click(mut self, action_id: ActionId) -> Self {
        self.on_click = Some(action_id);
        self
    }

    pub fn child(mut self, child_id: NodeId) -> Self {
        self.children.push(child_id);
        self
    }

    pub fn children(mut self, child_ids: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(child_ids);
        self
    }

    pub fn build(self, arena: &mut UiArena) -> NodeId {
        arena.alloc(UiNode {
            kind: NodeKind::Container,
            style: self.style,
            children: self.children,
            on_click: self.on_click,
            computed_bounds: Rect::default(),
            clip_rect: None,
            effective_z: 0,
            scroll_offset_y: 0.0,
            max_scroll_y: 0.0,
        })
    }
}

pub fn text(arena: &mut UiArena, content: impl Into<String>, color: Rgba, size: f32) -> NodeId {
    arena.alloc(UiNode {
        kind: NodeKind::Text {
            content: content.into(),
            color,
            font_size: size,
        },
        style: BoxStyle::default(),
        children: Vec::new(),
        on_click: None,
        computed_bounds: Rect::default(),
        clip_rect: None,
        effective_z: 0,
        scroll_offset_y: 0.0,
        max_scroll_y: 0.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_contains_should_accept_points_inside_bounds() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        };
        assert!(rect.contains(10.0, 20.0));
        assert!(rect.contains(60.0, 45.0));
        assert!(rect.contains(110.0, 70.0));
    }

    #[test]
    fn rect_contains_should_reject_points_outside_bounds() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        };
        assert!(!rect.contains(9.9, 25.0));
        assert!(!rect.contains(110.1, 25.0));
        assert!(!rect.contains(50.0, 19.9));
        assert!(!rect.contains(50.0, 70.1));
    }

    #[test]
    fn arena_should_allocate_sequential_ids_and_clear() {
        let mut arena = UiArena::default();
        let first = div().build(&mut arena);
        let second = div().build(&mut arena);
        assert_eq!(first, 0);
        assert_eq!(second, 1);
        assert_eq!(arena.nodes.len(), 2);

        arena.clear();
        assert!(arena.nodes.is_empty());
    }

    #[test]
    fn arena_is_hovered_should_match_hovered_action() {
        let mut arena = UiArena::default();
        assert!(!arena.is_hovered(42));
        arena.hovered_action = Some(42);
        assert!(arena.is_hovered(42));
        assert!(!arena.is_hovered(7));
    }

    #[test]
    fn rect_intersect_should_compute_overlapping_region() {
        let a = Rect {
            x: 10.0,
            y: 10.0,
            width: 100.0,
            height: 80.0,
        };
        let b = Rect {
            x: 50.0,
            y: 40.0,
            width: 100.0,
            height: 80.0,
        };
        assert_eq!(
            a.intersect(&b),
            Rect {
                x: 50.0,
                y: 40.0,
                width: 60.0,
                height: 50.0,
            }
        );
    }

    #[test]
    fn rect_to_physical_scissor_should_scale_and_clamp_to_framebuffer() {
        let rect = Rect {
            x: 10.0,
            y: 20.0,
            width: 200.0,
            height: 150.0,
        };
        assert_eq!(rect.to_physical_scissor(2.0, 300, 300), [20, 40, 280, 260]);
    }

    #[test]
    fn arena_scroll_by_should_clamp_within_max_scroll_y() {
        let mut arena = UiArena::default();
        let node_id = div().scroll_y(9).build(&mut arena);
        arena.nodes[node_id].computed_bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        };
        arena.nodes[node_id].max_scroll_y = 120.0;

        assert!(arena.scroll_by(50.0, 50.0, -40.0));
        assert_eq!(arena.scroll_offset(9), 40.0);

        assert!(arena.scroll_by(50.0, 50.0, -200.0));
        assert_eq!(arena.scroll_offset(9), 120.0);

        assert!(!arena.scroll_by(250.0, 50.0, -20.0));
    }
}
