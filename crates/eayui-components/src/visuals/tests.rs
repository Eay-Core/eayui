use super::*;

#[test]
fn wrap_slide_index_should_wrap_both_directions() {
    assert_eq!(wrap_slide_index(0, -1, 3), 2);
    assert_eq!(wrap_slide_index(2, 1, 3), 0);
    assert_eq!(wrap_slide_index(1, 1, 3), 2);
}

#[test]
fn carousel_api_should_clamp_or_loop_cleanly() {
    let mut api = CarouselApi::new(5);
    assert!(!api.can_scroll_prev());
    assert!(api.can_scroll_next());
    api.scroll_prev();
    assert_eq!(api.selected_snap(), 0);
    api.scroll_next();
    assert_eq!(api.selected_snap(), 1);
    api.scrub_ratio(1.0);
    assert_eq!(api.selected_snap(), 4);
    assert!(!api.can_scroll_next());

    let mut looping = CarouselApi::new(5).with_loop(true);
    assert!(looping.can_scroll_prev());
    looping.scroll_prev();
    assert_eq!(looping.selected_snap(), 4);
}

#[test]
fn snap_count_should_account_for_multi_item_basis() {
    assert_eq!(Carousel::snap_count_for(5, 1.0, CarouselAlign::Start), 5);
    assert_eq!(
        Carousel::snap_count_for(5, 1.0 / 3.0, CarouselAlign::Start),
        3
    );
    assert_eq!(Carousel::snap_count_for(5, 0.5, CarouselAlign::Start), 4);
    assert_eq!(
        Carousel::snap_count_for(5, 1.0 / 3.0, CarouselAlign::Center),
        5
    );
}
