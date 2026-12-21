//! Play button and formatting helpers for [`super::AudioPlayer`].

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div};

/// Renders a crisp circular GPU Play/Pause transport button.
pub(crate) fn build_play_button(
    arena: &mut UiArena,
    theme: &EayTheme,
    playing: bool,
    size: f32,
    on_click: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let glyph = if playing {
        div()
            .row()
            .items_center()
            .justify_center()
            .gap(3.0)
            .children([
                div()
                    .w(3.0)
                    .h(11.0)
                    .rounded(1.0)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(3.0)
                    .h(11.0)
                    .rounded(1.0)
                    .bg(c.on_accent)
                    .build(arena),
            ])
            .build(arena)
    } else {
        // Stepped crisp geometric play triangle using 3 stacked bars
        div()
            .row()
            .items_center()
            .pl(2.0)
            .gap(1.0)
            .children([
                div()
                    .w(2.5)
                    .h(11.0)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(2.5)
                    .h(7.5)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(2.5)
                    .h(4.0)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
            ])
            .build(arena)
    };
    let mut btn = div()
        .row()
        .w(size)
        .h(size)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius.full)
        .bg(c.accent)
        .hover_bg(c.accent_hover)
        .child(glyph);
    if let Some(act) = on_click {
        let lbl = if playing { "Pause" } else { "Play" };
        btn = btn
            .on_click(Action::from_id(act))
            .accessible(Accessible::new(AccessRole::Button, lbl));
    }
    btn.build(arena)
}

pub(super) fn format_speed(speed: f32) -> String {
    if (speed - speed.round()).abs() < 0.01 {
        format!("{}x", speed.round() as i32)
    } else {
        format!("{speed:.2}x")
            .trim_end_matches('0')
            .replace(".x", "x")
    }
}
