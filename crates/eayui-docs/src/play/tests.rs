use super::*;
use crate::catalog::COMPONENTS;
use std::collections::BTreeMap;
use std::time::Duration;

/// Settings that work but do not show in a tree of nodes built without a window.
const UNSEEN: &[(&str, &str)] = &[
    // Needs a pointer.
    ("slider", "glass"),
    ("switch", "glass"),
    ("drag-drop", "feedback"),
    ("drag-drop", "placeholder"),
    ("drag-drop", "axis"),
    ("glow-card", "color"),
    ("glow-card", "size"),
    ("magnetic", "strength"),
    ("magnetic", "max_offset"),
    ("pattern-background", "accent"),
    ("pattern-background", "lens_radius"),
    ("swipe-deck", "threshold"),
    ("swipe-deck", "tilt"),
    // Shows after another setting changes.
    ("data-table", "empty_message"),
    ("virtual-list", "empty_text"),
    ("chart", "pattern"),
    ("image", "loading_preset"),
    ("video-player", "subtitle_text"),
    ("interactive-tabs", "animated"),
    ("swap", "distance"),
    ("drawer", "side_width"),
    ("carousel", "align"),
    ("pagination", "max_visible"),
    ("flip-board", "flip_ms"),
    ("bank-card", "code"),
    // Needs positions from the last layout.
    ("text-area", "auto_grow"),
    ("context-menu", "align"),
    ("dropdown-menu", "align"),
    ("popover", "align"),
    ("nav-links", "indicator"),
    ("sliver-app-bar", "mode"),
    // Painted on a canvas.
    ("hardware-knob", "height"),
    ("hardware-switch", "finish"),
    ("hardware-switch", "stiffness"),
    ("device-mockup", "folded"),
    ("confetti", "count"),
    ("confetti", "power"),
    ("confetti", "gravity"),
    ("confetti", "particle_size"),
    ("confetti", "duration_ms"),
];

fn frame(arena: &mut UiArena, id: ComponentId) -> (String, Vec<Knob>, String) {
    arena.clear();
    let theme = EayTheme::dark();
    let played = render(arena, &theme, id, &PlaygroundState::default());
    let mut nodes: String = arena.nodes.iter().map(|n| format!("{n:?}\n")).collect();
    // What moves on a spring or a timer has not arrived yet.
    let springs: BTreeMap<_, _> = arena.spring_values.iter().collect();
    let eased: BTreeMap<_, _> = arena.animated_values.iter().collect();
    let tweens: BTreeMap<_, _> = arena.tweens.iter().collect();
    nodes.push_str(&format!("{springs:?}{eased:?}{tweens:?}"));
    (nodes, played.knobs, played.code)
}

/// What a component looks like over two seconds, after `prepare` changed its settings.
fn film(id: ComponentId, prepare: impl Fn(&mut UiArena)) -> (String, String) {
    let arena = &mut UiArena::default();
    arena.elapsed_secs = 1.0;
    arena.now = Duration::from_secs(1);
    frame(arena, id);
    prepare(arena);
    let (mut pictures, mut last) = (String::new(), String::new());
    for secs in [1.05, 1.3, 3.0] {
        arena.elapsed_secs = secs;
        arena.now = Duration::from_secs_f32(secs);
        let (nodes, _, code) = frame(arena, id);
        pictures.push_str(&nodes);
        last = code;
    }
    (pictures, last)
}

/// Gives `knob` a value that is not its default.
fn change(arena: &mut UiArena, knob: &Knob) {
    match &knob.control {
        Control::Pick(_, chosen) => {
            arena.auto_state_action(auto_set_action(knob.key, u16::from(*chosen == 0)));
        }
        Control::Flag(_) => {
            arena.auto_state_action(auto_toggle_action(knob.key));
        }
        Control::Number(value, min, max, _) => {
            let low = (value - min) / (max - min) < 0.5;
            arena.auto_state_drag(auto_drag_action(knob.key), if low { 0.85 } else { 0.1 });
        }
        Control::Text(_) => arena.set_auto_field_text(knob.key, "Changed"),
    }
}

#[test]
fn every_setting_of_every_component_changes_the_picture_and_the_code() {
    let mut idle = Vec::new();
    for doc in COMPONENTS.iter() {
        let (_, knobs, _) = frame(&mut UiArena::default(), doc.id);
        assert!(!knobs.is_empty(), "{} has no settings", doc.name);
        let (before, code) = film(doc.id, |_| {});
        for knob in &knobs {
            let (after, new_code) = film(doc.id, |arena| change(arena, knob));
            if before == after && !UNSEEN.contains(&(doc.slug, knob.name)) {
                idle.push(format!("{}.{}", doc.slug, knob.name));
            }
            if code == new_code {
                idle.push(format!("{}.{} (code)", doc.slug, knob.name));
            }
        }
    }
    assert!(idle.is_empty(), "{} do nothing: {idle:#?}", idle.len());
}

#[test]
fn components_do_not_share_the_same_settings() {
    let mut seen = std::collections::HashMap::new();
    for doc in COMPONENTS.iter() {
        let (_, knobs, code) = frame(&mut UiArena::default(), doc.id);
        let names: Vec<_> = knobs.iter().map(|k| k.name).collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{} repeats a setting", doc.name);
        assert!(!code.contains("(k."), "{}: {code}", doc.name);
        seen.entry(names).or_insert_with(Vec::new).push(doc.name);
    }
    seen.retain(|_, names| names.len() > 1);
    assert!(seen.is_empty(), "same settings: {seen:#?}");
}

#[test]
fn the_code_shows_values_in_place_of_settings() {
    let (_, _, code) = frame(&mut UiArena::default(), ComponentId::Switch);
    let expected = r#"Switch::new("Background refresh", true)
    .on_click(Msg::Toggle)
    .description("Fetch new mail while the app is closed.")
    .size(ControlSize::Md)
    .build(arena, theme)"#;
    assert_eq!(code, expected);
}
