//! Pure GPU surface patterns (diagonal hatch / arsir, cross-hatch, dot matrix) for [`super::TreemapCanvas`].

use super::TreemapTone;
use eayui_core::{GpuShape, NodeId, Rgba, UiArena, div};

/// Surface texture pattern overlaid onto [`super::TreemapCanvas`] tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TreemapPattern {
    /// Diagonal 45° hatched stripes ("mode arsir") rendered via GPU SDF lines.
    #[default]
    Hatched,
    /// Dual ±45° cross-hatch blueprint texture.
    CrossHatch,
    /// Repeating micro-dot matrix texture.
    Dots,
    /// Automatically varies pattern per tile tone for visual & accessibility distinction.
    Auto,
    /// Smooth directional gradient fill without texture overlay.
    Solid,
}

impl TreemapPattern {
    /// All selectable pattern modes in toolbar order.
    pub const ALL: [Self; 5] = [
        Self::Hatched,
        Self::CrossHatch,
        Self::Dots,
        Self::Auto,
        Self::Solid,
    ];

    /// Short display label for toolbar chips.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hatched => "Arsir",
            Self::CrossHatch => "Cross",
            Self::Dots => "Dots",
            Self::Auto => "Auto",
            Self::Solid => "Solid",
        }
    }

    /// Resolves `Auto` into a concrete tile pattern based on semantic tone and index.
    #[must_use]
    pub const fn resolve_for_tile(self, tone: TreemapTone, index: usize) -> Self {
        if !matches!(self, Self::Auto) {
            return self;
        }
        match tone {
            TreemapTone::Accent | TreemapTone::Warning => Self::Hatched,
            TreemapTone::Danger => Self::CrossHatch,
            TreemapTone::Info | TreemapTone::Violet => Self::Dots,
            TreemapTone::Success => {
                if index.is_multiple_of(2) {
                    Self::Hatched
                } else {
                    Self::Dots
                }
            }
            TreemapTone::Neutral => Self::Solid,
        }
    }
}

/// Emits pure GPU-instanced pattern nodes clipped tightly inside `[0..width, 0..height]`.
pub(super) fn emit_pattern_overlay(
    arena: &mut UiArena,
    pattern: TreemapPattern,
    width: f32,
    height: f32,
    accent: Rgba,
    selected: bool,
    dark_mode: bool,
    reveal: f32,
) -> Vec<NodeId> {
    if matches!(pattern, TreemapPattern::Solid) || width < 18.0 || height < 18.0 || reveal <= 0.02 {
        return Vec::new();
    }

    let base_alpha = match (selected, dark_mode) {
        (true, true) => 0.30,
        (true, false) => 0.26,
        (false, true) => 0.20,
        (false, false) => 0.18,
    } * reveal;
    let ink = accent.with_alpha(base_alpha);

    match pattern {
        TreemapPattern::Hatched => {
            emit_diagonal_lines(arena, width, height, 11.0, 1.35, ink, false)
        }
        TreemapPattern::CrossHatch => {
            let mut nodes = emit_diagonal_lines(arena, width, height, 14.0, 1.15, ink, false);
            nodes.extend(emit_diagonal_lines(
                arena,
                width,
                height,
                14.0,
                1.05,
                accent.with_alpha(base_alpha * 0.72),
                true,
            ));
            nodes
        }
        TreemapPattern::Dots => emit_dot_matrix(arena, width, height, 13.0, ink),
        TreemapPattern::Auto | TreemapPattern::Solid => Vec::new(),
    }
}

fn emit_diagonal_lines(
    arena: &mut UiArena,
    w: f32,
    h: f32,
    spacing: f32,
    thickness: f32,
    color: Rgba,
    reverse: bool,
) -> Vec<NodeId> {
    let mut nodes = Vec::new();
    let max_lines = 44_usize;
    let step = ((w + h) / max_lines as f32).max(spacing);

    if !reverse {
        // +45° diagonal: x + y = d
        let mut d = step * 0.65;
        while d < w + h {
            let x0 = (d - h).max(0.0);
            let y0 = d - x0;
            let x1 = d.min(w);
            let y1 = d - x1;
            if (x1 - x0) > 2.5 && (y0 - y1) > 2.5 {
                nodes.push(emit_line_quad(arena, (x0, y0), (x1, y1), thickness, color));
            }
            d += step;
        }
    } else {
        // -45° diagonal: x - y = d
        let mut d = -h + step * 0.65;
        while d < w {
            let x0 = d.max(0.0);
            let y0 = x0 - d;
            let x1 = (d + h).min(w);
            let y1 = x1 - d;
            if (x1 - x0) > 2.5 && (y1 - y0) > 2.5 {
                nodes.push(emit_line_quad(arena, (x0, y0), (x1, y1), thickness, color));
            }
            d += step;
        }
    }

    nodes
}

fn emit_line_quad(
    arena: &mut UiArena,
    a: (f32, f32),
    b: (f32, f32),
    thickness: f32,
    color: Rgba,
) -> NodeId {
    let pad = thickness + 1.0;
    let min_x = (a.0.min(b.0) - pad).max(0.0);
    let min_y = (a.1.min(b.1) - pad).max(0.0);
    let max_x = a.0.max(b.0) + pad;
    let max_y = a.1.max(b.1) + pad;
    let qw = (max_x - min_x).max(3.0);
    let qh = (max_y - min_y).max(3.0);
    let p0 = [
        ((a.0 - min_x) / qw).clamp(0.0, 1.0),
        ((a.1 - min_y) / qh).clamp(0.0, 1.0),
    ];
    let p1 = [
        ((b.0 - min_x) / qw).clamp(0.0, 1.0),
        ((b.1 - min_y) / qh).clamp(0.0, 1.0),
    ];
    div()
        .absolute()
        .inset(Some(min_y), None, None, Some(min_x))
        .w(qw)
        .h(qh)
        .bg(color)
        .gpu_shape(GpuShape::Line {
            p0,
            p1,
            thickness,
            dash: 0.0,
        })
        .build(arena)
}

fn emit_dot_matrix(arena: &mut UiArena, w: f32, h: f32, spacing: f32, color: Rgba) -> Vec<NodeId> {
    let cols = ((w / spacing).floor() as usize).clamp(1, 14);
    let rows = ((h / spacing).floor() as usize).clamp(1, 10);
    let step_x = (w / cols as f32).max(spacing);
    let step_y = (h / rows as f32).max(spacing);
    let mut nodes = Vec::with_capacity(cols * rows);

    for r in 0..rows {
        let y = 8.0 + r as f32 * step_y;
        if y + 3.0 > h {
            break;
        }
        let x_offset = if r % 2 == 1 { step_x * 0.5 } else { 0.0 };
        for c in 0..cols {
            let x = 8.0 + x_offset + c as f32 * step_x;
            if x + 3.0 > w {
                break;
            }
            nodes.push(
                div()
                    .absolute()
                    .inset(Some(y), None, None, Some(x))
                    .w(2.4)
                    .h(2.4)
                    .rounded(999.0)
                    .bg(color)
                    .build(arena),
            );
        }
    }
    nodes
}
