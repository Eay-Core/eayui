//! Issue #220 (toast manager: position, timeout, queue, solid surface, live regions)
//! and issue #224 (`DescriptionList`).

use eayui_components::{
    DescriptionItem, DescriptionList, DescriptionListStyle, Toast, ToastManager, ToastPosition,
    ToastSpec, ToastStyle, ToastTone, resolve_description_list_style, resolve_toast_style,
};
use eayui_core::element::NodeKind;
use eayui_core::{AccessRole, Accessible, Action, EayTheme, NodeId, UiArena, div};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Msg {
    Dismiss(u64),
}

impl eayui_core::Message for Msg {}

fn find_accessible(arena: &UiArena, root: NodeId, role: AccessRole) -> Option<&Accessible> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        if let Some(info) = &node.accessible
            && info.role == role
        {
            return Some(info);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

fn tick(manager: &mut ToastManager, arena: &mut UiArena, at: f32) -> bool {
    arena.now = std::time::Duration::from_secs_f32(at);
    manager.advance(arena, Msg::Dismiss)
}

// ---- #220 toast surface and live regions ---------------------------------

#[test]
fn toast_surface_is_solid_in_every_tone_and_theme() {
    for theme in [EayTheme::dark(), EayTheme::light()] {
        for tone in [
            ToastTone::Info,
            ToastTone::Success,
            ToastTone::Warning,
            ToastTone::Danger,
        ] {
            let s = resolve_toast_style(&theme, tone, ToastStyle::default());
            assert!(
                (s.bg.a - 1.0).abs() < f32::EPSILON,
                "toast background must be opaque for {tone:?}"
            );
            assert_eq!(s.bg, theme.colors.elevated);
        }
    }
}

#[test]
fn danger_toasts_are_assertive_and_other_tones_are_polite() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let danger = Toast::new("Failed", "Upload rejected")
        .tone(ToastTone::Danger)
        .build(&mut arena, &theme);
    assert!(find_accessible(&arena, danger, AccessRole::Alert).is_some());

    let mut arena = UiArena::default();
    let info = Toast::new("Saved", "Changes stored").build(&mut arena, &theme);
    assert!(find_accessible(&arena, info, AccessRole::Status).is_some());
    assert!(find_accessible(&arena, info, AccessRole::Alert).is_none());
}

// ---- #220 queue, timeouts, and updates -----------------------------------

#[test]
fn queue_shows_the_limit_and_promotes_when_a_slot_frees() {
    let mut manager = ToastManager::new(ToastPosition::TopRight).max_visible(3);
    let ids: Vec<u64> = (0..5)
        .map(|i| manager.push(ToastSpec::new(format!("Toast {i}")).persistent()))
        .collect();
    assert_eq!(manager.visible_len(), 3);
    assert_eq!(manager.queued_len(), 2);

    assert!(manager.dismiss(ids[0]));
    assert_eq!(manager.len(), 4);
    assert_eq!(manager.visible_len(), 3);
    assert_eq!(manager.queued_len(), 1);
    assert!(!manager.dismiss(ids[0]), "dismissing twice is a no-op");
}

#[test]
fn toast_expires_after_its_duration_and_keeps_exit_frames_running() {
    let mut manager = ToastManager::default();
    let mut arena = UiArena::default();
    manager.push(ToastSpec::new("Saved").duration(2.0));

    assert!(tick(&mut manager, &mut arena, 0.0));
    assert!(tick(&mut manager, &mut arena, 1.5));
    assert_eq!(manager.len(), 1, "still inside its 2 s budget");

    let running = tick(&mut manager, &mut arena, 2.5);
    assert_eq!(manager.len(), 0, "expired after 2 s");
    assert!(running, "the exit still has to end");
}

#[test]
fn time_nobody_saw_the_toast_does_not_count() {
    let mut manager = ToastManager::default();
    let mut arena = UiArena::default();
    manager.push(ToastSpec::new("Saved").duration(2.0));
    tick(&mut manager, &mut arena, 0.0);
    tick(&mut manager, &mut arena, 60.0);
    assert_eq!(manager.len(), 1, "the window was minimised for a minute");
    tick(&mut manager, &mut arena, 62.0);
    assert_eq!(manager.len(), 0);
}

#[test]
fn queued_toasts_start_their_timer_only_when_visible() {
    let mut manager = ToastManager::new(ToastPosition::BottomCenter).max_visible(1);
    let mut arena = UiArena::default();
    manager.push(ToastSpec::new("First").duration(1.0));
    manager.push(ToastSpec::new("Second").duration(1.0));

    tick(&mut manager, &mut arena, 0.0);
    tick(&mut manager, &mut arena, 0.9);
    tick(&mut manager, &mut arena, 2.0);
    assert_eq!(manager.len(), 1, "first expired; second is now visible");

    tick(&mut manager, &mut arena, 2.5);
    assert_eq!(manager.len(), 1, "second started its timer only now");

    tick(&mut manager, &mut arena, 3.2);
    assert_eq!(manager.len(), 0, "second expired after its own 1 s");
}

#[test]
fn focus_on_the_dismiss_control_pauses_the_timer() {
    let mut manager = ToastManager::default();
    let mut arena = UiArena::default();
    let id = manager.push(ToastSpec::new("Working").duration(1.0));

    tick(&mut manager, &mut arena, 0.0);
    arena.keyboard_focus_action = Some(Action::from(Msg::Dismiss(id)).id());
    tick(&mut manager, &mut arena, 5.0);
    assert_eq!(manager.len(), 1, "focused toast does not expire");

    arena.keyboard_focus_action = None;
    tick(&mut manager, &mut arena, 5.5);
    assert_eq!(
        manager.len(),
        1,
        "half a second of its budget is still left"
    );
    tick(&mut manager, &mut arena, 6.5);
    assert_eq!(manager.len(), 0, "expires once focus leaves");
}

#[test]
fn persistent_toasts_stay_until_dismissed_and_update_restarts_timers() {
    let mut manager = ToastManager::default();
    let mut arena = UiArena::default();
    let loading = manager.push(ToastSpec::new("Uploading").persistent());
    tick(&mut manager, &mut arena, 0.0);
    tick(&mut manager, &mut arena, 60.0);
    assert!(manager.contains(loading), "persistent toast stays open");

    assert!(
        manager.update(
            loading,
            ToastSpec::new("Uploaded")
                .tone(ToastTone::Success)
                .duration(1.0)
        )
    );
    tick(&mut manager, &mut arena, 60.2);
    tick(&mut manager, &mut arena, 61.5);
    assert!(
        !manager.contains(loading),
        "updated toast now auto-dismisses"
    );

    assert!(!manager.update(loading, ToastSpec::new("Gone")));
}

#[test]
fn clear_and_empty_views() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut manager = ToastManager::new(ToastPosition::TopLeft);
    assert!(manager.is_empty());
    assert!(manager.view(&mut arena, &theme, Msg::Dismiss).is_none());

    manager.push(ToastSpec::new("A").persistent());
    manager.push(ToastSpec::new("B").persistent());
    let node = manager.view(&mut arena, &theme, Msg::Dismiss);
    assert!(node.is_some(), "a non-empty manager renders a layer");
    assert!(
        !arena.wants_continuous_frame,
        "a toast that only waits lets the app sleep"
    );

    manager.clear();
    assert!(manager.is_empty());
}

#[test]
fn every_position_renders_a_layer() {
    let theme = EayTheme::light();
    for position in [
        ToastPosition::TopLeft,
        ToastPosition::TopCenter,
        ToastPosition::TopRight,
        ToastPosition::BottomLeft,
        ToastPosition::BottomCenter,
        ToastPosition::BottomRight,
    ] {
        let mut arena = UiArena::default();
        let mut manager = ToastManager::new(position);
        manager.push(
            ToastSpec::new("Hello")
                .message("World")
                .tone(ToastTone::Success),
        );
        assert!(manager.view(&mut arena, &theme, Msg::Dismiss).is_some());
    }
}

// ---- #224 DescriptionList -------------------------------------------------

#[test]
fn description_list_resolves_compact_and_regular_sizes() {
    let theme = EayTheme::dark();
    let regular = resolve_description_list_style(&theme, false, DescriptionListStyle::default());
    let compact = resolve_description_list_style(&theme, true, DescriptionListStyle::default());
    assert_eq!(regular.label, theme.colors.text_muted);
    assert_eq!(regular.value, theme.colors.text);
    assert!(compact.value_size < regular.value_size);
    assert!(compact.cell_pad < regular.cell_pad);

    let styled = resolve_description_list_style(
        &theme,
        false,
        DescriptionListStyle {
            label: Some(theme.colors.accent),
            radius: Some(3.0),
            ..Default::default()
        },
    );
    assert_eq!(styled.label, theme.colors.accent);
    assert!((styled.radius - 3.0).abs() < f32::EPSILON);
}

#[test]
fn description_list_builds_text_missing_node_and_spanning_items() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let badge = div().build(&mut arena);

    let root = DescriptionList::new([
        DescriptionItem::new("Order", "#1042"),
        DescriptionItem::missing("Phone"),
        DescriptionItem::node("Status", badge),
        DescriptionItem::new("Address", "1 Main St").span(2),
        DescriptionItem::new("Clamped", "x").span(9),
    ])
    .columns(3)
    .placeholder("No value")
    .labels_beside(true)
    .bordered(true)
    .compact(true)
    .build(&mut arena, &theme);

    assert!(arena.nodes[root].children.len() >= 2, "rows were built");
    let all_text: Vec<String> = arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect();
    assert!(
        all_text.iter().any(|t| t == "No value"),
        "missing value uses placeholder"
    );
    assert!(all_text.iter().any(|t| t == "#1042"));
}

#[test]
fn description_list_default_placeholder_and_empty_list() {
    let theme = EayTheme::light();
    let mut arena = UiArena::default();
    let _ = DescriptionList::new(Vec::<DescriptionItem<'_>>::new()).build(&mut arena, &theme);

    let mut arena = UiArena::default();
    let _ = DescriptionList::new([DescriptionItem::missing("Notes")]).build(&mut arena, &theme);
    let defaults: Vec<String> = arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect();
    assert!(
        defaults.iter().any(|t| t == "—"),
        "default placeholder is an em dash"
    );
}

#[test]
fn toast_style_override_still_applies() {
    let theme = EayTheme::dark();
    let custom = eayui_core::Rgba::hex(0x112233);
    let s = resolve_toast_style(
        &theme,
        ToastTone::Info,
        ToastStyle {
            bg: Some(custom),
            ..Default::default()
        },
    );
    assert_eq!(s.bg, custom);
}
