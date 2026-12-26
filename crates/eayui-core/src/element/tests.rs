use super::*;
use crate::element::Action;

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
    assert!(!arena.is_hovered(Action::from_id(42)));
    arena.hovered_action = Some(42);
    assert!(arena.is_hovered(Action::from_id(42)));
    assert!(!arena.is_hovered(Action::from_id(7)));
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

/// Every node is built and copied each frame, so a large field that few nodes use belongs in a `Box`.
#[test]
fn nodes_stay_small() {
    let size = size_of::<UiNode>();
    assert!(size <= 1200, "a node takes {size} bytes");
}
