use super::*;
use crate::element::Rect;

#[test]
fn physical_to_logical_should_divide_by_scale_factor() {
    let (lx, ly) = physical_to_logical(400.0, 200.0, 2.0);
    assert_eq!((lx, ly), (200.0, 100.0));
}

#[test]
fn logical_viewport_size_should_scale_physical_dimensions() {
    let (w, h) = logical_viewport_size(2240, 1480, 2.0);
    assert_eq!((w, h), (1120.0, 740.0));
}

#[test]
fn logical_hit_test_should_align_with_scaled_physical_cursor() {
    let button_bounds = Rect {
        x: 100.0,
        y: 50.0,
        width: 120.0,
        height: 36.0,
    };
    let (lx, ly) = physical_to_logical(250.0, 130.0, 2.0);
    assert!(button_bounds.contains(lx, ly));
}
