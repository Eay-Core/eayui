//! Docked panel with the node tree and the properties of the selected node (#250).
//!
//! Every line has the same height, so only the visible ones are built and a click maps to a line
//! by arithmetic. Large trees cost no more to draw than small ones.

use super::overlay::{EDGE, line, placed};
use super::properties::{Property, properties};
use super::tree::{Row, Tree, node_name};
use super::{InspectNode, InspectSnapshot};
use crate::element::{NodeId, Rect, UiArena, div};
use crate::theme::EayTheme;
use winit::keyboard::NamedKey;

const ROW: f32 = 18.0;
const INDENT: f32 = 12.0;
/// Width of the expand arrow in front of a name.
const ARROW: f32 = 14.0;
const SEARCH_HEIGHT: f32 = 28.0;
/// The left edge can be dragged from this far on either side.
const GRIP: f32 = 4.0;
const MIN_WIDTH: f32 = 220.0;
/// Share of the height below the search box that the tree gets.
const TREE_SHARE: f32 = 0.55;

/// Where keyboard input goes. Set by clicking; clicking the app gives the keyboard back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    App,
    Search,
    Tree,
}

pub(crate) struct Panel {
    width: f32,
    /// It has a window of its own, so it is as wide as that and has no edge to drag.
    fills_window: bool,
    focus: Focus,
    resizing: bool,
    tree: Tree,
    tree_scroll: f32,
    props_scroll: f32,
    /// Row under the pointer; highlighted in the app instead of the selection.
    pub(super) hovered: Option<NodeId>,
    /// Node to bring into view on the next draw.
    reveal: Option<NodeId>,
    // From the last draw, for mapping events.
    rows: Vec<Row>,
    viewport: (f32, f32),
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            width: 340.0,
            fills_window: false,
            focus: Focus::App,
            resizing: false,
            tree: Tree::default(),
            tree_scroll: 0.0,
            props_scroll: 0.0,
            hovered: None,
            reveal: None,
            rows: Vec::new(),
            viewport: (0.0, 0.0),
        }
    }
}

impl Panel {
    pub(super) fn fill_window(&mut self, fill: bool) {
        self.fills_window = fill;
        self.hovered = None;
        self.leave();
    }

    pub(super) fn width(&self) -> f32 {
        if self.fills_window {
            return self.viewport.0;
        }
        let max = (self.viewport.0 * 0.9).max(1.0);
        self.width.clamp(MIN_WIDTH.min(max), max)
    }

    /// Search box, tree and properties, top to bottom.
    fn areas(&self) -> [Rect; 3] {
        let (width, height) = (self.width(), self.viewport.1);
        let list = (height - SEARCH_HEIGHT).max(0.0);
        let area = |y, height| Rect {
            x: self.viewport.0 - width,
            y,
            width,
            height,
        };
        let tree = (list * TREE_SHARE).round();
        [
            area(0.0, SEARCH_HEIGHT),
            area(SEARCH_HEIGHT, tree),
            area(SEARCH_HEIGHT + tree, list - tree),
        ]
    }

    /// Whether the panel or its resize edge is at `x`. A panel not drawn yet covers nothing.
    pub(super) fn covers(&self, x: f32) -> bool {
        self.viewport.0 > 0.0 && x >= self.viewport.0 - self.width() - GRIP
    }

    /// Whether `x` is on the edge that resizes the panel, or a resize is running.
    pub(super) fn on_grip(&self, x: f32) -> bool {
        !self.fills_window
            && (self.resizing || (x - (self.viewport.0 - self.width())).abs() <= GRIP)
    }

    pub(crate) fn wants_text(&self) -> bool {
        self.focus == Focus::Search
    }

    /// Selects nothing itself: expands and scrolls to `id` on the next draw.
    pub(super) fn show(&mut self, id: NodeId) {
        self.reveal = Some(id);
        self.props_scroll = 0.0;
    }

    pub(super) fn leave(&mut self) {
        self.focus = Focus::App;
    }

    fn row_at(&self, x: f32, y: f32) -> Option<Row> {
        let tree = self.areas()[1];
        let row = ((y - tree.y + self.tree_scroll) / ROW).floor() as usize;
        self.rows.get(row).copied().filter(|_| tree.contains(x, y))
    }

    /// Returns the node a press on a row selects.
    pub(super) fn pressed(&mut self, x: f32, y: f32) -> Option<NodeId> {
        if self.on_grip(x) {
            self.resizing = true;
            return None;
        }
        if self.areas()[0].contains(x, y) {
            self.focus = Focus::Search;
            return None;
        }
        self.focus = Focus::Tree;
        let row = self.row_at(x, y)?;
        let name_x = self.areas()[1].x + EDGE + row.depth as f32 * INDENT + ARROW;
        if row.expanded.is_some() && x < name_x {
            self.set_open(row, row.expanded == Some(false));
            return None;
        }
        self.props_scroll = 0.0;
        Some(row.id)
    }

    pub(crate) fn released(&mut self) {
        self.resizing = false;
    }

    /// Returns `true` when the panel looks different now.
    pub(crate) fn pointer_moved(&mut self, x: f32, y: f32) -> bool {
        if self.resizing {
            self.width = self.viewport.0 - x;
            return true;
        }
        let row = self.row_at(x, y).map(|r| r.id);
        std::mem::replace(&mut self.hovered, row) != row
    }

    /// Scrolls the list under `y`. The draw clamps the offset to the content.
    pub(crate) fn wheel(&mut self, y: f32, dy: f32) {
        if y < self.areas()[2].y {
            self.tree_scroll -= dy;
        } else {
            self.props_scroll -= dy;
        }
    }

    fn set_open(&mut self, row: Row, open: bool) {
        if open {
            self.tree.collapsed.remove(&row.id);
        } else {
            self.tree.collapsed.insert(row.id);
        }
    }

    pub(crate) fn typed(&mut self, text: &str) {
        self.tree
            .query
            .extend(text.chars().filter(|c| !c.is_control()));
        self.tree_scroll = 0.0;
    }

    /// Keys of the focused part. Returns `false` for keys the panel does not use.
    pub(super) fn key(&mut self, key: NamedKey, selected: &mut Option<NodeId>) -> bool {
        match (self.focus, key) {
            (Focus::Search, NamedKey::Backspace) => {
                self.tree.query.pop();
            }
            (Focus::Search, NamedKey::Escape) => {
                self.tree.query.clear();
                self.focus = Focus::App;
            }
            (Focus::Search, NamedKey::Enter | NamedKey::ArrowDown) => {
                self.select(self.rows.first().copied(), selected);
                self.focus = Focus::Tree;
            }
            // Other keys must not edit the app's focused field while the user searches.
            (Focus::Search, _) => {}
            (Focus::Tree, NamedKey::ArrowDown | NamedKey::ArrowUp) => {
                let at = self.rows.iter().position(|r| Some(r.id) == *selected);
                let next = match at {
                    Some(at) if key == NamedKey::ArrowUp => at.saturating_sub(1),
                    Some(at) => (at + 1).min(self.rows.len() - 1),
                    None => 0,
                };
                self.select(self.rows.get(next).copied(), selected);
            }
            (Focus::Tree, NamedKey::ArrowLeft | NamedKey::ArrowRight) => {
                let row = self.rows.iter().find(|r| Some(r.id) == *selected).copied();
                if let Some(row) = row.filter(|r| r.expanded.is_some()) {
                    self.set_open(row, key == NamedKey::ArrowRight);
                }
            }
            _ => return false,
        }
        true
    }

    fn select(&mut self, row: Option<Row>, selected: &mut Option<NodeId>) {
        if let Some(row) = row {
            *selected = Some(row.id);
            self.show(row.id);
        }
    }

    pub(super) fn draw(
        &mut self,
        arena: &mut UiArena,
        frame: &InspectSnapshot,
        viewport: (f32, f32),
        selected: Option<NodeId>,
        theme: &EayTheme,
    ) -> NodeId {
        self.viewport = viewport;
        let [search, tree, props] = self.areas();
        let reveal = self.reveal.take();
        if let Some(id) = reveal {
            self.tree.reveal(frame, id);
        }
        self.rows = self.tree.rows(frame);
        if let Some(at) = reveal.and_then(|id| self.rows.iter().position(|r| r.id == id)) {
            let top = at as f32 * ROW;
            if top < self.tree_scroll || top + ROW > self.tree_scroll + tree.height {
                self.tree_scroll = top - tree.height * 0.5;
            }
        }
        let lines = selected.map_or_else(Vec::new, |id| properties(frame, id));

        let c = &theme.colors;
        let mut parts = vec![self.search_box(arena, search, theme)];
        let rows = std::mem::take(&mut self.rows);
        let shown = visible(&mut self.tree_scroll, rows.len(), tree.height);
        let content: Vec<NodeId> = shown
            .map(|i| {
                let y = i as f32 * ROW - self.tree_scroll;
                self.tree_row(arena, rows[i], &frame.nodes[rows[i].id], y, selected, theme)
            })
            .collect();
        self.rows = rows;
        parts.push(list(arena, tree, search.x, content));
        let shown = visible(&mut self.props_scroll, lines.len(), props.height);
        let mut content: Vec<NodeId> = shown
            .map(|i| property_row(arena, &lines[i], i as f32 * ROW - self.props_scroll, theme))
            .collect();
        if lines.is_empty() {
            let hint = line(arena, "Select a node to see its properties", c.text_muted);
            content.push(at(EDGE, EDGE).child(hint).build(arena));
        }
        let border = div().w_full().h(1.0).bg(c.border_strong).absolute();
        content.push(border.inset(Some(0.0), None, None, Some(0.0)).build(arena));
        parts.push(list(arena, props, search.x, content));

        placed(Rect {
            height: self.viewport.1,
            ..search
        })
        .z_index(1)
        .clip()
        .bg(c.elevated)
        .border_left(1.0, c.border_strong)
        .children(parts)
        .build(arena)
    }

    fn search_box(&self, arena: &mut UiArena, area: Rect, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let focused = self.focus == Focus::Search;
        let query = &self.tree.query;
        let text = match (focused, query.is_empty()) {
            (true, _) => line(arena, &format!("{query}▏"), c.text),
            (false, false) => line(arena, query, c.text),
            (false, true) => line(
                arena,
                "Search name, file, text or node number",
                c.text_muted,
            ),
        };
        placed(Rect { x: 0.0, ..area })
            .row()
            .items_center()
            .px(EDGE)
            .clip()
            .bg(if focused { c.hover } else { c.surface })
            .child(text)
            .build(arena)
    }

    fn tree_row(
        &self,
        arena: &mut UiArena,
        row: Row,
        node: &InspectNode,
        y: f32,
        selected: Option<NodeId>,
        theme: &EayTheme,
    ) -> NodeId {
        let c = &theme.colors;
        let is_selected = selected == Some(row.id);
        let color = |normal| if is_selected { c.on_accent } else { normal };
        let arrow = match row.expanded {
            Some(true) => "▾",
            Some(false) => "▸",
            None => "",
        };
        let arrow = line(arena, arrow, color(c.text_muted));
        let mut cells = vec![div().w(ARROW).shrink_0().child(arrow).build(arena)];
        let named = if node.tag.is_some() {
            c.text
        } else {
            c.text_secondary
        };
        cells.push(line(arena, &node_name(node, row.id), color(named)));
        if let Some(text) = &node.text {
            cells.push(line(arena, &format!("{text:?}"), color(c.success)));
        }
        if let Some(tag) = node.tag {
            let file = tag.file.rsplit(['/', '\\']).next().unwrap_or(tag.file);
            cells.push(line(
                arena,
                &format!("{file}:{}", tag.line),
                color(c.text_muted),
            ));
        }
        let badges = badges(node).join(" ");
        if !badges.is_empty() {
            cells.push(line(arena, &badges, color(c.info)));
        }
        let mut out = at(0.0, y)
            .w_full()
            .h(ROW)
            .pl(EDGE + row.depth as f32 * INDENT)
            .row()
            .items_center()
            .gap(6.0)
            .children(cells);
        if is_selected {
            out = out.bg(c.accent);
        } else if self.hovered == Some(row.id) {
            out = out.bg(c.hover);
        }
        out.build(arena)
    }
}

/// Short markers for what is easy to miss in a tree.
fn badges(node: &InspectNode) -> Vec<String> {
    let s = &node.style;
    let flags = [
        (node.interactive, "click"),
        (s.scroll_id.is_some() || s.scroll_x_id.is_some(), "scroll"),
        (s.clip, "clip"),
        (node.opacity <= 0.0, "hidden"),
    ];
    let mut out: Vec<String> = flags.iter().filter(|f| f.0).map(|f| f.1.into()).collect();
    if s.z_index != 0 {
        out.push(format!("z{}", s.z_index));
    }
    out
}

fn property_row(arena: &mut UiArena, property: &Property, y: f32, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let row = at(0.0, y)
        .w_full()
        .h(ROW)
        .px(EDGE)
        .row()
        .items_center()
        .gap(6.0);
    match property {
        Property::Section(name) => {
            let name = line(arena, name, c.text_muted);
            row.child(name).build(arena)
        }
        Property::Value(name, value, color) => {
            let name = line(arena, name, c.text_secondary);
            let mut cells = vec![div().w(104.0).shrink_0().child(name).build(arena)];
            if let Some(color) = color {
                let swatch = div().w(10.0).h(10.0).shrink_0().bg(*color);
                cells.push(swatch.border(1.0, c.border_strong).build(arena));
            }
            cells.push(line(arena, value, c.text));
            row.children(cells).build(arena)
        }
    }
}

/// Clamps `scroll` and returns the lines that show in `height`.
fn visible(scroll: &mut f32, lines: usize, height: f32) -> std::ops::Range<usize> {
    let max = (lines as f32 * ROW - height).max(0.0);
    *scroll = scroll.clamp(0.0, max);
    let first = (*scroll / ROW).floor() as usize;
    let last = ((*scroll + height) / ROW).ceil().max(0.0) as usize;
    first.min(lines)..last.min(lines)
}

fn at(x: f32, y: f32) -> crate::DivBuilder {
    div().absolute().inset(Some(y), None, None, Some(x))
}

/// Clipped box for `rows` at `area`, relative to a panel that starts at `panel_x`.
fn list(arena: &mut UiArena, area: Rect, panel_x: f32, rows: Vec<NodeId>) -> NodeId {
    let area = Rect {
        x: area.x - panel_x,
        ..area
    };
    placed(area).clip().children(rows).build(arena)
}
