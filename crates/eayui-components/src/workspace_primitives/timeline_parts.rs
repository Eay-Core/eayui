use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, div, text_semibold};

use crate::{BadgeTone, Icon, IconKind};

use super::timeline::{TimelineMarker, TimelineRailStyle, TimelineStatus};

pub(super) fn status_colors(theme: &EayTheme, status: TimelineStatus) -> (Rgba, BadgeTone) {
    let c = &theme.colors;
    match status {
        TimelineStatus::Neutral => (c.text_muted, BadgeTone::Neutral),
        TimelineStatus::Completed => (c.success, BadgeTone::Success),
        TimelineStatus::Active => (c.accent, BadgeTone::Accent),
        TimelineStatus::Warning => (c.warning, BadgeTone::Warning),
        TimelineStatus::Danger => (c.danger, BadgeTone::Danger),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_marker(
    arena: &mut UiArena,
    theme: &EayTheme,
    marker: TimelineMarker,
    idx: usize,
    dot_col: Rgba,
    icon: Option<IconKind>,
    is_active: bool,
    is_done: bool,
) -> NodeId {
    let c = &theme.colors;
    match marker {
        TimelineMarker::Numbered => div()
            .row()
            .w(24.0)
            .h(24.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme.radius.full)
            .bg(if is_active {
                dot_col
            } else if is_done {
                dot_col.with_alpha(0.18)
            } else {
                c.elevated
            })
            .border(
                1.5,
                if is_active || is_done {
                    dot_col
                } else {
                    c.border_strong
                },
            )
            .child(text_semibold(
                arena,
                format!("{}", idx + 1),
                if is_active { c.on_accent } else { dot_col },
                11.0,
            ))
            .build(arena),
        TimelineMarker::Icon => div()
            .row()
            .w(26.0)
            .h(26.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme.radius.full)
            .bg(if is_active { dot_col } else { c.elevated })
            .border(
                1.5,
                if is_active || is_done {
                    dot_col
                } else {
                    c.border_strong
                },
            )
            .child(
                Icon::new(icon.unwrap_or(if is_done {
                    IconKind::Check
                } else {
                    IconKind::CircleDot
                }))
                .size(12.0)
                .color(if is_active { c.on_accent } else { dot_col })
                .build(arena, theme),
            )
            .build(arena),
        TimelineMarker::Ring => div()
            .row()
            .w(16.0)
            .h(16.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme.radius.full)
            .bg(if is_active {
                dot_col.with_alpha(0.22)
            } else {
                c.canvas
            })
            .border(2.0, dot_col)
            .child(
                div()
                    .w(6.0)
                    .h(6.0)
                    .rounded(theme.radius.full)
                    .bg(if is_active || is_done {
                        dot_col
                    } else {
                        c.border_strong
                    })
                    .build(arena),
            )
            .build(arena),
        TimelineMarker::Dot => div()
            .w(10.0)
            .h(10.0)
            .shrink_0()
            .bg(dot_col)
            .rounded(theme.radius.full)
            .build(arena),
    }
}

pub(super) fn build_vertical_connector(
    arena: &mut UiArena,
    theme: &EayTheme,
    style: TimelineRailStyle,
    col: Rgba,
    len: f32,
) -> NodeId {
    let c = &theme.colors;
    match style {
        TimelineRailStyle::Dashed => div()
            .col()
            .items_center()
            .gap(4.0)
            .children((0..3).map(|_| div().w(2.0).h(6.0).rounded(1.0).bg(col).build(arena)))
            .build(arena),
        TimelineRailStyle::Dotted => div()
            .col()
            .items_center()
            .gap(4.0)
            .children((0..4).map(|_| div().w(3.0).h(3.0).rounded(99.0).bg(col).build(arena)))
            .build(arena),
        TimelineRailStyle::Thick => div().w(4.0).h(len).bg(col).rounded(2.0).build(arena),
        TimelineRailStyle::Gradient => div()
            .w(2.5)
            .h(len)
            .rounded(2.0)
            .bg_gradient(Gradient::linear_stops(
                180.0,
                &[c.accent, c.info, c.border_strong],
            ))
            .build(arena),
        TimelineRailStyle::Solid => div().w(2.0).h(len).bg(col).rounded(1.0).build(arena),
    }
}

pub(super) fn build_horizontal_connector(
    arena: &mut UiArena,
    theme: &EayTheme,
    style: TimelineRailStyle,
    col: Rgba,
) -> NodeId {
    let c = &theme.colors;
    match style {
        TimelineRailStyle::Dashed => div()
            .row()
            .grow(1.0)
            .items_center()
            .justify_between()
            .gap(4.0)
            .children((0..4).map(|_| div().grow(1.0).h(2.0).rounded(1.0).bg(col).build(arena)))
            .build(arena),
        TimelineRailStyle::Dotted => div()
            .row()
            .grow(1.0)
            .items_center()
            .justify_between()
            .gap(4.0)
            .children((0..5).map(|_| div().w(3.0).h(3.0).rounded(99.0).bg(col).build(arena)))
            .build(arena),
        TimelineRailStyle::Thick => div().grow(1.0).h(4.0).bg(col).rounded(2.0).build(arena),
        TimelineRailStyle::Gradient => div()
            .grow(1.0)
            .h(2.5)
            .rounded(2.0)
            .bg_gradient(Gradient::linear_stops(
                90.0,
                &[c.accent, c.info, c.border_strong],
            ))
            .build(arena),
        TimelineRailStyle::Solid => div().grow(1.0).h(2.0).bg(col).rounded(1.0).build(arena),
    }
}
