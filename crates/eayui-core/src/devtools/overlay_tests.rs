use super::*;
use crate::element::{EdgeInsets, div};
use crate::layout::compute_layout;
use crate::renderer::{FrameDrawList, collect_instances};
use crate::text::TextEngine;
use winit::keyboard::NamedKey;

const VIEW: (f32, f32) = (600.0, 400.0);

struct App {
    arena: UiArena,
    text: TextEngine,
    root: NodeId,
    /// In a scrolled, clipping box: `row` is partly scrolled out at its top.
    row: NodeId,
    turned: NodeId,
}

fn app() -> App {
    let (mut arena, mut text) = (UiArena::default(), TextEngine::new());
    let a = &mut arena;
    let row = div()
        .w(180.0)
        .h(80.0)
        .shrink_0()
        .p(8.0)
        .debug_label("Row")
        .build(a);
    let rest = div().w(180.0).h(500.0).shrink_0().build(a);
    let list = div()
        .col()
        .w(200.0)
        .h(100.0)
        .margin(EdgeInsets::all(10.0))
        .scroll_y(7);
    let list = list.children([row, rest]).build(a);
    a.set_scroll_offset(7, 30.0);
    a.visual_scroll_offsets.insert(7, 30.0);
    let turned =
        div()
            .w(100.0)
            .h(20.0)
            .rotate(90.0)
            .absolute()
            .inset(Some(200.0), None, None, Some(300.0));
    let turned = turned.build(a);
    let root = div().col().items_start().children([list, turned]).build(a);
    compute_layout(a, root, VIEW.0, VIEW.1, &mut text).expect("layout");
    App {
        arena,
        text,
        root,
        row,
        turned,
    }
}

/// Opens the overlay and draws one frame so its buttons have positions.
fn opened(app: &mut App) -> (Overlay, InspectSnapshot) {
    let mut overlay = Overlay::default();
    assert!(overlay.key(NamedKey::F12, false));
    let frame = InspectSnapshot::capture(&app.arena);
    draw(&mut overlay, &frame, app);
    (overlay, frame)
}

fn draw(overlay: &mut Overlay, frame: &InspectSnapshot, app: &mut App) -> FrameDrawList {
    let mut list = FrameDrawList::default();
    collect_instances(&app.arena, app.root, 1.0, &mut app.text, &mut list);
    let drawn = list.commands.clone();
    overlay
        .emit(frame, 1.0, &mut app.text, &mut list)
        .expect("overlay layout");
    assert_eq!(
        list.commands[..drawn.len()],
        drawn[..],
        "the app's own commands are untouched"
    );
    list
}

/// Center of an overlay button; the badge sits in the bottom right corner.
fn button(overlay: &Overlay, id: u64) -> (f32, f32) {
    let find = |x: &f32, y: &f32| overlay.arena_hit(*x, *y) == Some(id);
    (0..VIEW.0 as i32)
        .flat_map(|x| {
            (0..VIEW.1 as i32)
                .step_by(4)
                .map(move |y| (x as f32, y as f32))
        })
        .find(|(x, y)| find(x, y))
        .expect("button on screen")
}

#[test]
fn picking_respects_scroll_clipping_and_rotation() {
    let app = app();
    let frame = InspectSnapshot::capture(&app.arena);
    // The list is at (10, 10); the row starts 30 px above its top edge.
    assert_eq!(frame.nodes[app.row].border_box.y, -20.0);
    assert_eq!(frame.node_at(50.0, 40.0), Some(app.row));
    assert_eq!(
        frame.node_at(50.0, 5.0),
        Some(app.root),
        "the scrolled-out part is not there"
    );
    assert_eq!(
        frame.nodes[app.row].hidden_by(),
        frame.nodes[app.row].clip_rect
    );
    assert_eq!(frame.nodes[app.row].visible_bounds().y, 10.0);
    // 100 x 20 at (300, 200), turned upright around its center (350, 210).
    assert_eq!(frame.node_at(350.0, 170.0), Some(app.turned));
    assert_eq!(frame.node_at(310.0, 210.0), Some(app.root));
    let seen = frame.nodes[app.turned].screen_bounds();
    assert!(
        (seen.width - 20.0).abs() < 0.01 && (seen.height - 100.0).abs() < 0.01,
        "{seen:?}"
    );
}

#[test]
fn inner_nodes_are_reported_with_the_widget_they_belong_to() {
    let mut arena = UiArena::default();
    let label = div().build(&mut arena);
    let wrap = div().child(label).build(&mut arena);
    let button = div().debug_label("Button").child(wrap).build(&mut arena);
    let root = div().child(button).build(&mut arena);
    let frame = InspectSnapshot::capture(&arena);
    let owner = |id| frame.widget_of(id).map(|(id, tag)| (id, tag.name));
    assert_eq!(owner(label), Some((button, "Button")));
    assert_eq!(owner(button), Some((button, "Button")));
    assert_eq!((owner(root), owner(99)), (None, None));
}

#[test]
fn a_closed_overlay_draws_nothing_and_takes_no_input() {
    let mut app = app();
    let frame = InspectSnapshot::capture(&app.arena);
    let mut overlay = Overlay::default();
    let before = draw(&mut overlay, &frame, &mut app).rects.len();
    assert!(!overlay.key(NamedKey::Escape, false) && !overlay.pressed(Some(&frame), 590.0, 390.0));
    assert!(!overlay.released() && !overlay.pointer_moved(Some(&frame), 50.0, 40.0));

    overlay.toggle();
    assert!(draw(&mut overlay, &frame, &mut app).rects.len() > before);
    assert!(
        !overlay.pressed(Some(&frame), 50.0, 40.0),
        "the app keeps its clicks while not picking"
    );
    overlay.toggle();
    assert_eq!(draw(&mut overlay, &frame, &mut app).rects.len(), before);
}

#[test]
fn pick_highlights_the_hovered_node_and_a_click_keeps_it() {
    let mut app = app();
    let (mut overlay, frame) = opened(&mut app);
    let badge_only = draw(&mut overlay, &frame, &mut app).rects.len();
    let (x, y) = button(&overlay, 1);
    assert!(overlay.pressed(Some(&frame), x, y) && overlay.owns_pointer(10.0));
    assert!(
        overlay.released() && !overlay.released(),
        "one release per press"
    );

    assert!(overlay.pointer_moved(Some(&frame), 50.0, 40.0));
    assert!(
        !overlay.pointer_moved(Some(&frame), 51.0, 40.0),
        "same node, no redraw needed"
    );
    // Padding ring, content, outline, clip frame and the label panel; the row has no margin.
    assert_eq!(
        draw(&mut overlay, &frame, &mut app).rects.len(),
        badge_only + 5
    );

    assert!(
        overlay.pressed(Some(&frame), 50.0, 40.0),
        "the click does not reach the app"
    );
    assert!(overlay.released() && !overlay.owns_pointer(10.0));
    // The click also opened the tree on that node, so there is more to draw now.
    let pinned = draw(&mut overlay, &frame, &mut app).rects.len();
    assert!(pinned > badge_only + 5);
    assert_eq!(overlay.selection(), Some(app.row));
    assert!(overlay.key(NamedKey::Escape, false));
    assert_eq!(overlay.selection(), None);
    assert!(draw(&mut overlay, &frame, &mut app).rects.len() < pinned);
    assert!(
        !overlay.key(NamedKey::Escape, false),
        "nothing left to close; the app gets Escape"
    );
}

#[test]
fn outlines_cover_every_painted_node_and_survive_a_shrinking_tree() {
    let mut app = app();
    let (mut overlay, frame) = opened(&mut app);
    let before = draw(&mut overlay, &frame, &mut app).rects.len();
    let (x, y) = button(&overlay, 2);
    overlay.pressed(Some(&frame), x, y);
    let visible = frame
        .nodes
        .iter()
        .filter(|n| n.visible_bounds().height > 0.0)
        .count();
    assert_eq!(
        draw(&mut overlay, &frame, &mut app).rects.len(),
        before + visible
    );

    let (x, y) = button(&overlay, 1);
    overlay.pressed(Some(&frame), x, y);
    overlay.pointer_moved(Some(&frame), 50.0, 40.0);
    overlay
        .emit(
            &InspectSnapshot::default(),
            1.0,
            &mut app.text,
            &mut FrameDrawList::default(),
        )
        .expect("a stale selection is ignored");
}
