//! Interactive liquid-glass playground for the `GlassPanel` docs page: pick a
//! preset and shape, tweak every optical parameter, and move the glass with
//! the pointer. All state lives in arena auto-state, so no app handlers.

use super::effects_view::glass_backdrop;
use eayui_components::{Button, ButtonSize, ButtonVariant, LiquidGlass, Slider, ui};
use eayui_core::{
    BoxDecoration, EayTheme, NodeId, UiArena, auto_drag_action, auto_set_action, auto_toggle_action,
};

const KEY: u64 = 0x61A5_0000;
const PRESET: u64 = KEY + 1;
const LAST_PRESET: u64 = 0x61A5_0002;
const SHAPE: u64 = KEY + 3;
const DARK: u64 = KEY + 4;
const SLIDER: u64 = KEY + 0x10;
const STAGE: u64 = 0x61A5_57A6_0000_0001;

const PRESETS: [(&str, LiquidGlass); 4] = [
    ("Regular", LiquidGlass::REGULAR),
    ("Clear", LiquidGlass::CLEAR),
    ("Thick", LiquidGlass::THICK),
    ("Lens", LiquidGlass::LENS),
];

/// `(label, min, max)` of each tweakable parameter, in [`param`] order.
const PARAMS: [(&str, f32, f32); 8] = [
    ("Refraction", 0.0, 60.0),
    ("Depth", 2.0, 40.0),
    ("Dispersion", 0.0, 1.2),
    ("Blur", 0.0, 20.0),
    ("Saturation", 0.5, 2.5),
    ("Rim", 0.0, 1.5),
    ("Dark edge", 0.0, 1.0),
    ("Inner glow", 0.0, 0.6),
];

fn param(g: &mut LiquidGlass, i: usize) -> &mut f32 {
    match i {
        0 => &mut g.refraction,
        1 => &mut g.depth,
        2 => &mut g.dispersion,
        3 => &mut g.blur,
        4 => &mut g.saturation,
        5 => &mut g.rim,
        6 => &mut g.dark_edge,
        _ => &mut g.inner_glow,
    }
}

/// Reads the playground state into a material; a preset click resets sliders.
fn current_glass(arena: &mut UiArena) -> (usize, LiquidGlass) {
    let preset = arena.auto_int(PRESET, 0, 0, PRESETS.len() as i64 - 1) as usize;
    let mut base = PRESETS[preset].1;
    let reset = arena.auto_f32(LAST_PRESET, -1.0) != preset as f32;
    arena.set_auto_f32(LAST_PRESET, preset as f32);
    let mut g = base;
    for (i, &(_, min, max)) in PARAMS.iter().enumerate() {
        let norm = ((*param(&mut base, i) - min) / (max - min)).clamp(0.0, 1.0);
        let key = SLIDER + i as u64;
        if reset {
            arena.set_auto_ratio(key, norm);
        }
        *param(&mut g, i) = min + arena.auto_ratio(key, norm) * (max - min);
    }
    (preset, g)
}

fn chip(arena: &mut UiArena, theme: &EayTheme, label: &str, on: bool, action: u64) -> NodeId {
    ui!(arena, theme =>
        Button(
            label.to_string(),
            variant: if on { ButtonVariant::Primary } else { ButtonVariant::Secondary },
            size: ButtonSize::Sm,
            on_click: eayui_core::Action::from_id(action),
        )
    )
}

/// Builds the playground: stage with movable glass on the left, controls right.
pub(crate) fn glass_playground(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let canvas_dark = 0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b < 0.5;
    let (preset, glass) = current_glass(arena);
    let dark = arena.auto_bool(DARK, canvas_dark);
    let shape = arena.auto_int(SHAPE, 0, 0, 2);
    let glass = glass.dark(dark);

    // Stage: glass follows the pointer, rests in the middle otherwise.
    let (sw, sh) = (arena.fit_width(520.0, 32.0), 300.0);
    let (w, h, r) = match shape {
        0 => (240.0, 150.0, 28.0),
        1 => (220.0, 64.0, 32.0),
        _ => (130.0, 130.0, 65.0),
    };
    let (cx, cy) = arena
        .pointer_in(STAGE)
        .map_or((sw / 2.0, sh / 2.0), |(x, y, _)| (x, y));
    let shapes: Vec<NodeId> = ["Card", "Capsule", "Circle"]
        .iter()
        .enumerate()
        .map(|(i, name)| {
            chip(
                arena,
                theme,
                name,
                i as i64 == shape,
                auto_set_action(SHAPE, i as u16),
            )
        })
        .collect();
    let dark_chip = chip(arena, theme, "Dark glass", dark, auto_toggle_action(DARK));
    let mut shapes = shapes;
    shapes.push(dark_chip);
    let mut g = glass;
    ui!(arena, theme =>
        Row(
            wrap,
            gap: 24.0,
            items_start,
            justify_center,
            children: [
                Container(
                    w: sw,
                    h: sh,
                    shrink_0,
                    rounded: 20.0,
                    clip,
                    track_bounds: STAGE,
                    children: [
                        glass_backdrop(arena, theme),
                        Row(
                            absolute,
                            inset: (
                                Some((cy - h / 2.0).clamp(0.0, sh - h)),
                                None,
                                None,
                                Some((cx - w / 2.0).clamp(0.0, (sw - w).max(0.0))),
                            ),
                            w: w,
                            h: h,
                            rounded: r,
                            decoration: BoxDecoration::new().liquid_glass(glass),
                            items_center,
                            justify_center,
                            child: Text(
                                PRESETS[preset].0,
                                color: c.text,
                                size: 15.0,
                                weight: SemiBold,
                            ),
                        ),
                    ],
                ),
                Column(
                    gap: 14.0,
                    w: 240.0,
                    children: [
                        Row(
                            wrap,
                            gap: 6.0,
                            children: [
                                // Controls.
                                for (i, (name, _)) in PRESETS.iter().enumerate() {
                                    chip(
                                        arena,
                                        theme,
                                        name,
                                        i == preset,
                                        auto_set_action(PRESET, i as u16),
                                    )
                                }
                            ],
                        ),
                        Row(wrap, gap: 6.0, children: [..shapes]),
                        Column(
                            gap: 10.0,
                            children: [
                                for (i, &(name, min, max)) in PARAMS.iter().enumerate() {
                                    Slider(
                                        *param(&mut g, i),
                                        min,
                                        max,
                                        label: name,
                                        width: 220.0,
                                        on_change: eayui_core::Action::from_id(auto_drag_action(
                                            SLIDER + i as u64,
                                        )),
                                    )
                                }
                            ],
                        ),
                        Text(
                            "Move the pointer over the stage to drag the glass.",
                            color: c.text_muted,
                            size: 12.0,
                        ),
                    ],
                ),
            ],
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_change_should_reset_sliders_to_the_preset() {
        let mut arena = UiArena::default();
        let (_, g) = current_glass(&mut arena);
        assert!((g.refraction - LiquidGlass::REGULAR.refraction).abs() < 1e-3);
        arena.set_auto_ratio(SLIDER, 1.0);
        assert!((current_glass(&mut arena).1.refraction - 60.0).abs() < 1e-3);
        assert!(arena.auto_state_action(auto_set_action(PRESET, 3)));
        let (p, g) = current_glass(&mut arena);
        assert_eq!(p, 3);
        assert!((g.refraction - LiquidGlass::LENS.refraction).abs() < 1e-3);
    }
}
