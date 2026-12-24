use super::emit_text::emit_text_glyphs;
use super::{FrameDrawList, ImageDrawItem, ImageInstance, RectInstance};
use crate::element::{
    BorderRadius, BorderStyle, BoxShadow, GpuShape, Gradient, ImageFit, NodeId, NodeKind, Rect,
    UiArena,
};
use crate::text::TextEngine;
use crate::theme::Rgba;

pub(super) fn emit_subtree(
    arena: &UiArena,
    node_id: NodeId,
    scale_factor: f32,
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
) {
    emit_single_node(arena, node_id, scale_factor, text_engine, draw_list);
    for &child in &arena.nodes[node_id].children {
        emit_subtree(arena, child, scale_factor, text_engine, draw_list);
    }
}

fn rounded_clip_arrays(rc: Option<(Rect, BorderRadius)>) -> ([f32; 4], [f32; 4]) {
    match rc {
        Some((r, radii)) => ([r.x, r.y, r.width, r.height], radii.to_array()),
        None => ([0.0; 4], [0.0; 4]),
    }
}

struct EncGrad {
    c: [[f32; 4]; 5],
    p: [f32; 4],
}

fn encode_gradient(grad: Gradient, opacity: f32) -> EncGrad {
    let map = |stops: [crate::element::GradientStop; 5]| {
        stops.map(|s| s.color.with_alpha(s.color.a * opacity).to_array())
    };
    match grad {
        Gradient::Linear {
            angle_deg,
            stops,
            stop_count,
        } => EncGrad {
            c: map(stops),
            p: [
                1.0 + (stop_count.clamp(2, 5) - 2) as f32 * 10.0,
                angle_deg.to_radians(),
                stops[1].offset,
                0.0,
            ],
        },
        Gradient::Radial {
            center,
            radius,
            stops,
            stop_count,
        } => EncGrad {
            c: map(stops),
            p: [
                2.0 + (stop_count.clamp(2, 5) - 2) as f32 * 10.0,
                center[0],
                center[1],
                radius.max(0.01),
            ],
        },
        Gradient::Conic {
            center,
            start_deg,
            stops,
            stop_count,
        } => EncGrad {
            c: map(stops),
            p: [
                3.0 + (stop_count.clamp(2, 5) - 2) as f32 * 10.0,
                center[0],
                center[1],
                start_deg.to_radians(),
            ],
        },
    }
}

fn border_pattern_params(style: BorderStyle) -> (f32, f32) {
    match style {
        BorderStyle::Solid => (0.0, 0.0),
        BorderStyle::Dashed { dash, gap } => (dash.max(1.0), gap.max(1.0)),
        BorderStyle::Dotted { dot, gap } => (-dot.max(1.0), gap.max(1.0)),
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_drop_shadow(
    draw_list: &mut FrameDrawList,
    clip_rect: Option<Rect>,
    bounds: Rect,
    radii: BorderRadius,
    transform: [f32; 4],
    rc: ([f32; 4], [f32; 4]),
    shadow: BoxShadow,
    opacity: f32,
) {
    let blur = shadow.blur.max(0.5);
    let spread = shadow.spread;
    let sw = (bounds.width + spread * 2.0).max(1.0);
    let sh = (bounds.height + spread * 2.0).max(1.0);
    let sx = bounds.x - spread + shadow.offset_x;
    let sy = bounds.y - spread + shadow.offset_y;
    let s_radii = radii.expanded(spread).to_array();
    draw_list.push_rect(
        clip_rect,
        RectInstance {
            rect: [sx - blur, sy - blur, sw + blur * 2.0, sh + blur * 2.0],
            fill_color: shadow.color.with_alpha(shadow.color.a * opacity).to_array(),
            border_color: [0.0; 4],
            params: [blur, 0.0, 0.0, 0.0],
            radii: s_radii,
            border_widths: [0.0; 4],
            transform,
            clip_rect: rc.0,
            clip_radii: rc.1,
            grad_color1: [0.0; 4],
            grad_color2: [0.0; 4],
            grad_params: [0.0; 4],
            grad_color3: [0.0; 4],
            grad_color4: [0.0; 4],
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn emit_inset_shadow(
    draw_list: &mut FrameDrawList,
    clip_rect: Option<Rect>,
    bounds: Rect,
    radii: BorderRadius,
    transform: [f32; 4],
    rc: ([f32; 4], [f32; 4]),
    shadow: BoxShadow,
    opacity: f32,
) {
    let blur = shadow.blur.max(1.0);
    draw_list.push_rect(
        clip_rect,
        RectInstance {
            rect: [bounds.x, bounds.y, bounds.width, bounds.height],
            fill_color: shadow.color.with_alpha(shadow.color.a * opacity).to_array(),
            border_color: [0.0; 4],
            params: [-blur, 0.0, 0.0, 0.0],
            radii: radii.to_array(),
            border_widths: [0.0; 4],
            transform,
            clip_rect: rc.0,
            clip_radii: rc.1,
            grad_color1: [0.0; 4],
            grad_color2: [0.0; 4],
            grad_params: [shadow.offset_x, shadow.offset_y, shadow.spread, 0.0],
            grad_color3: [0.0; 4],
            grad_color4: [0.0; 4],
        },
    );
}

fn compute_image_placement(
    bounds: Rect,
    img_w: f32,
    img_h: f32,
    fit: ImageFit,
) -> ([f32; 4], [f32; 4]) {
    let bw = bounds.width.max(1.0);
    let bh = bounds.height.max(1.0);
    let box_ar = bw / bh;
    let img_ar = (img_w.max(1.0)) / (img_h.max(1.0));
    match fit {
        ImageFit::Fill => ([bounds.x, bounds.y, bw, bh], [0.0, 0.0, 1.0, 1.0]),
        ImageFit::Cover => {
            if img_ar > box_ar {
                let keep_u = box_ar / img_ar;
                let pad_u = (1.0 - keep_u) * 0.5;
                ([bounds.x, bounds.y, bw, bh], [pad_u, 0.0, 1.0 - pad_u, 1.0])
            } else {
                let keep_v = img_ar / box_ar;
                let pad_v = (1.0 - keep_v) * 0.5;
                ([bounds.x, bounds.y, bw, bh], [0.0, pad_v, 1.0, 1.0 - pad_v])
            }
        }
        ImageFit::Contain => {
            if img_ar > box_ar {
                let h = bw / img_ar;
                let y = bounds.y + (bh - h) * 0.5;
                ([bounds.x, y, bw, h], [0.0, 0.0, 1.0, 1.0])
            } else {
                let w = bh * img_ar;
                let x = bounds.x + (bw - w) * 0.5;
                ([x, bounds.y, w, bh], [0.0, 0.0, 1.0, 1.0])
            }
        }
    }
}

pub(super) fn emit_single_node(
    arena: &UiArena,
    node_id: NodeId,
    scale_factor: f32,
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
) {
    let node = &arena.nodes[node_id];
    let node_opacity = node.effective_opacity;
    if node_opacity <= 0.001 || !super::cull::node_is_visible(arena, node_id) {
        return;
    }
    let bounds = node.computed_bounds;
    let radii = node.style.radii;
    let xform = node.effective_transform;
    let rc = rounded_clip_arrays(node.rounded_clip);
    let linear_hover = arena.node_hover_factor(node_id);
    let hover_t = if linear_hover > 0.0 {
        1.0 - (1.0 - linear_hover).powi(3)
    } else {
        0.0
    };

    let effective_bg = match (node.style.bg, node.style.hover_bg) {
        (Some(base), Some(hover)) if hover_t > 0.0 => Some(crate::theme::Rgba {
            r: base.r + (hover.r - base.r) * hover_t,
            g: base.g + (hover.g - base.g) * hover_t,
            b: base.b + (hover.b - base.b) * hover_t,
            a: base.a + (hover.a - base.a) * hover_t,
        }),
        (None, Some(hover)) if hover_t > 0.0 => Some(hover.with_alpha(hover.a * hover_t)),
        (base, _) => base,
    };
    let effective_bg = match node.style.system_glass {
        Some(glass) => arena.system_glass_fill(node_id, glass, effective_bg),
        None => effective_bg,
    };

    // 1. Legacy single drop shadow + layered outer BoxShadows
    if let Some(shadow_color) = node.style.shadow_color
        && node.style.shadow_blur > 0.0
    {
        emit_drop_shadow(
            draw_list,
            node.clip_rect,
            bounds,
            radii,
            xform,
            rc,
            BoxShadow::drop(
                0.0,
                node.style.shadow_offset_y,
                node.style.shadow_blur,
                shadow_color,
            ),
            node_opacity,
        );
    }
    for &sh in &node.style.shadows {
        if !sh.inset {
            emit_drop_shadow(
                draw_list,
                node.clip_rect,
                bounds,
                radii,
                xform,
                rc,
                sh,
                node_opacity,
            );
        }
    }

    // 2. Frosted / glass backdrop (flushes everything painted before this node)
    let r4 = radii.to_array();
    super::backdrop::emit_backdrop(
        arena,
        node_id,
        bounds,
        r4,
        rc,
        xform,
        node_opacity,
        draw_list,
    );

    // 3. Main shape / fill / image / inset shadows / borders / outline
    if let Some(shape) = node.style.gpu_shape {
        let shape_paint = if let Some(grad) = node.style.gradient {
            Some(encode_gradient(grad, node_opacity))
        } else {
            effective_bg.map(|col| EncGrad {
                c: [
                    col.with_alpha(col.a * node_opacity).to_array(),
                    [0.0; 4],
                    [0.0; 4],
                    [0.0; 4],
                    [0.0; 4],
                ],
                p: [0.0; 4],
            })
        };
        if let Some(gp) = shape_paint {
            let (aux, params, shape_radii) = match shape {
                GpuShape::Arc {
                    inner_ratio,
                    start_rad,
                    sweep_rad,
                    gap_px,
                    rounded_caps,
                } => (
                    [gap_px, if rounded_caps { 1.0 } else { 0.0 }, 0.0, 0.0],
                    [inner_ratio, start_rad, sweep_rad, 1.0],
                    [0.0; 4],
                ),
                GpuShape::Line {
                    p0,
                    p1,
                    thickness,
                    dash,
                } => (
                    [p0[0], p0[1], p1[0], p1[1]],
                    [thickness, dash, 0.0, 2.0],
                    [0.0; 4],
                ),
                GpuShape::AreaTrap {
                    y0,
                    y1,
                    bottom_color,
                } => (
                    bottom_color
                        .with_alpha(bottom_color.a * node_opacity)
                        .to_array(),
                    [y0, y1, 0.0, 3.0],
                    [0.0; 4],
                ),
                GpuShape::Triangle { p0, p1, p2 } => (
                    [p0[0], p0[1], p1[0], p1[1]],
                    [p2[0], p2[1], 0.0, 4.0],
                    [0.0; 4],
                ),
                GpuShape::RoundedStroke { stroke } => {
                    ([0.0; 4], [stroke, 0.0, 0.0, 5.0], radii.to_array())
                }
            };
            draw_list.push_rect(
                node.clip_rect,
                RectInstance {
                    rect: [bounds.x, bounds.y, bounds.width, bounds.height],
                    fill_color: gp.c[0],
                    border_color: aux,
                    params,
                    radii: shape_radii,
                    border_widths: [0.0; 4],
                    transform: xform,
                    clip_rect: rc.0,
                    clip_radii: rc.1,
                    grad_color1: gp.c[1],
                    grad_color2: gp.c[2],
                    grad_params: gp.p,
                    grad_color3: gp.c[3],
                    grad_color4: gp.c[4],
                },
            );
        }
    } else {
        let bw = node.style.border_sides;
        let has_border = node.style.border_color.is_some()
            && (bw[0] > 0.0 || bw[1] > 0.0 || bw[2] > 0.0 || bw[3] > 0.0);
        let has_fill = effective_bg.is_some() || node.style.gradient.is_some();
        let has_inset = node.style.shadows.iter().any(|s| s.inset);
        let has_image = node.style.bg_image.is_some();
        let (dash_p, gap_p) = border_pattern_params(node.style.border_style);

        let border_rgba = node
            .style
            .border_color
            .map(|c| {
                if hover_t > 0.0 && node.on_click.is_some() {
                    let lift = 0.14 * hover_t;
                    [
                        (c.r + lift).min(1.0),
                        (c.g + lift).min(1.0),
                        (c.b + lift).min(1.0),
                        c.a * node_opacity,
                    ]
                } else {
                    c.with_alpha(c.a * node_opacity).to_array()
                }
            })
            .unwrap_or([0.0; 4]);

        let mut gp = if let Some(grad) = node.style.gradient {
            encode_gradient(grad, node_opacity)
        } else {
            let fill = effective_bg
                .map(|c| c.with_alpha(c.a * node_opacity).to_array())
                .unwrap_or([0.0; 4]);
            EncGrad {
                c: [fill, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]],
                p: [0.0; 4],
            }
        };
        if arena.active_node == Some(node_id) && gp.c[0][3] > 0.0 && node.style.gradient.is_none() {
            gp.c[0][0] *= 0.92;
            gp.c[0][1] *= 0.92;
            gp.c[0][2] *= 0.92;
        }

        let separate_border = has_image || has_inset;
        if has_fill || (has_border && !separate_border) {
            draw_list.push_rect(
                node.clip_rect,
                RectInstance {
                    rect: [bounds.x, bounds.y, bounds.width, bounds.height],
                    fill_color: gp.c[0],
                    border_color: if separate_border {
                        [0.0; 4]
                    } else {
                        border_rgba
                    },
                    params: if separate_border {
                        [0.0; 4]
                    } else {
                        [0.0, dash_p, gap_p, 0.0]
                    },
                    radii: radii.to_array(),
                    border_widths: if separate_border { [0.0; 4] } else { bw },
                    transform: xform,
                    clip_rect: rc.0,
                    clip_radii: rc.1,
                    grad_color1: gp.c[1],
                    grad_color2: gp.c[2],
                    grad_params: gp.p,
                    grad_color3: gp.c[3],
                    grad_color4: gp.c[4],
                },
            );
        }

        // Light where the pointer presses it; glass draws its own.
        if has_fill
            && node.style.liquid_glass.is_none()
            && let Some(([x, y], strength)) = arena.press_glow(node_id)
        {
            let light = |a: f32| Rgba::rgba8(255, 255, 255, 255).with_alpha(a);
            let grad = Gradient::Radial {
                center: [
                    (x - bounds.x) / bounds.width.max(1.0),
                    (y - bounds.y) / bounds.height.max(1.0),
                ],
                radius: 0.75,
                stops: [
                    light(0.2 * strength),
                    light(0.0),
                    light(0.0),
                    light(0.0),
                    light(0.0),
                ]
                .map(|color| crate::element::GradientStop { color, offset: 0.0 }),
                stop_count: 2,
            };
            let g = encode_gradient(grad, node_opacity);
            draw_list.push_rect(
                node.clip_rect,
                RectInstance {
                    rect: [bounds.x, bounds.y, bounds.width, bounds.height],
                    fill_color: g.c[0],
                    border_color: [0.0; 4],
                    params: [0.0; 4],
                    radii: radii.to_array(),
                    border_widths: [0.0; 4],
                    transform: xform,
                    clip_rect: rc.0,
                    clip_radii: rc.1,
                    grad_color1: g.c[1],
                    grad_color2: g.c[2],
                    grad_params: g.p,
                    grad_color3: g.c[3],
                    grad_color4: g.c[4],
                },
            );
        }

        if let Some(dec_img) = node.style.bg_image
            && let Some(data) = arena.images.get(dec_img.id)
        {
            let (img_rect, uv_rect) =
                compute_image_placement(bounds, data.width as f32, data.height as f32, dec_img.fit);
            draw_list.push_image(ImageDrawItem {
                clip_rect: node.clip_rect,
                image_id: dec_img.id,
                instance: ImageInstance {
                    rect: img_rect,
                    uv_rect,
                    radii: radii.to_array(),
                    tint: [
                        1.0,
                        1.0,
                        1.0,
                        (dec_img.opacity * node_opacity).clamp(0.0, 1.0),
                    ],
                    transform: xform,
                    clip_rect: rc.0,
                    clip_radii: rc.1,
                },
            });
        }

        if has_inset {
            for &sh in &node.style.shadows {
                if sh.inset {
                    emit_inset_shadow(
                        draw_list,
                        node.clip_rect,
                        bounds,
                        radii,
                        xform,
                        rc,
                        sh,
                        node_opacity,
                    );
                }
            }
        }

        if has_border && separate_border {
            draw_list.push_rect(
                node.clip_rect,
                RectInstance {
                    rect: [bounds.x, bounds.y, bounds.width, bounds.height],
                    fill_color: [0.0; 4],
                    border_color: border_rgba,
                    params: [0.0, dash_p, gap_p, 0.0],
                    radii: radii.to_array(),
                    border_widths: bw,
                    transform: xform,
                    clip_rect: rc.0,
                    clip_radii: rc.1,
                    grad_color1: [0.0; 4],
                    grad_color2: [0.0; 4],
                    grad_params: [0.0; 4],
                    grad_color3: [0.0; 4],
                    grad_color4: [0.0; 4],
                },
            );
        }
    }

    // 4. Outer Focus Ring / CSS Outline
    if let Some(outline) = node.style.outline
        && outline.width > 0.0
    {
        let expand = outline.offset + outline.width;
        draw_list.push_rect(
            node.clip_rect,
            RectInstance {
                rect: [
                    bounds.x - expand,
                    bounds.y - expand,
                    bounds.width + expand * 2.0,
                    bounds.height + expand * 2.0,
                ],
                fill_color: [0.0; 4],
                border_color: outline
                    .color
                    .with_alpha(outline.color.a * node_opacity)
                    .to_array(),
                params: [0.0; 4],
                radii: radii.expanded(expand).to_array(),
                border_widths: [outline.width; 4],
                transform: xform,
                clip_rect: rc.0,
                clip_radii: rc.1,
                grad_color1: [0.0; 4],
                grad_color2: [0.0; 4],
                grad_params: [0.0; 4],
                grad_color3: [0.0; 4],
                grad_color4: [0.0; 4],
            },
        );
    }

    // 5. Shaped Text Glyphs (with inherited transform and rounded clip)
    if matches!(node.kind, NodeKind::Text { .. }) {
        let start = draw_list.glyphs.len() as u32;
        emit_text_glyphs(text_engine, draw_list, node, scale_factor);
        let end = draw_list.glyphs.len() as u32;
        let has_xform = (xform[2] - 1.0).abs() > 1e-4 || xform[3].abs() > 1e-4;
        if has_xform || node.rounded_clip.is_some() {
            for g in &mut draw_list.glyphs[start as usize..end as usize] {
                g.transform = xform;
                g.clip_rect = rc.0;
                g.clip_radii = rc.1;
            }
        }
        draw_list.push_glyph_range(node.clip_rect, start, end);
    }
}
