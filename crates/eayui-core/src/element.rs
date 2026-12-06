use crate::theme::Rgba;

pub type NodeId = usize;
pub type ActionId = u64;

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
}

#[derive(Debug, Clone, Copy, Default)]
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
}

#[derive(Default)]
pub struct UiArena {
    pub nodes: Vec<UiNode>,
    pub hovered_action: Option<ActionId>,
}

impl UiArena {
    pub fn clear(&mut self) {
        self.nodes.clear();
    }

    pub fn alloc(&mut self, node: UiNode) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        id
    }

    pub fn is_hovered(&self, action_id: ActionId) -> bool {
        self.hovered_action == Some(action_id)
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
        })
    }
}

pub fn text(arena: &mut UiArena, content: impl Into<String>, color: Rgba, size: f32) -> NodeId {
    let text_str = content.into();
    let approx_width = (text_str.len() as f32) * (size * 0.56);
    arena.alloc(UiNode {
        kind: NodeKind::Text {
            content: text_str,
            color,
            font_size: size,
        },
        style: BoxStyle {
            width: Some(approx_width.max(4.0)),
            height: Some(size * 1.35),
            ..Default::default()
        },
        children: Vec::new(),
        on_click: None,
        computed_bounds: Rect::default(),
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
}
