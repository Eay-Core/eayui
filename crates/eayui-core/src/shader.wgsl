struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

struct RectInput {
    @location(0) rect: vec4<f32>,         // x, y, w, h
    @location(1) fill_color: vec4<f32>,   // r, g, b, a
    @location(2) border_color: vec4<f32>, // r, g, b, a (or shape params for modes 1..4)
    @location(3) params: vec4<f32>,       // mode 0: [radius, border_w, shadow_blur, 0]
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) fill_color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) scale: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32, inst: RectInput) -> VertexOutput {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );

    let uv = quad[vid];
    let scale = globals.scale_factor;
    let phys_rect = inst.rect * scale;
    let pixel_pos = phys_rect.xy + uv * phys_rect.zw;
    let ndc = vec2<f32>(
        (pixel_pos.x / globals.viewport_size.x) * 2.0 - 1.0,
        1.0 - (pixel_pos.y / globals.viewport_size.y) * 2.0
    );

    var out: VertexOutput;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local_pos = (uv - 0.5) * phys_rect.zw;
    out.half_size = phys_rect.zw * 0.5;
    out.fill_color = inst.fill_color;
    out.border_color = inst.border_color;
    out.params = inst.params;
    out.scale = scale;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

fn sd_triangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
    let e0 = p1 - p0;
    let e1 = p2 - p1;
    let e2 = p0 - p2;
    let v0 = p - p0;
    let v1 = p - p1;
    let v2 = p - p2;

    let pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 0.0001), 0.0, 1.0);
    let pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 0.0001), 0.0, 1.0);
    let pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 0.0001), 0.0, 1.0);

    let s = sign(e0.x * e2.y - e0.y * e2.x);
    let d0 = vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    let d1 = vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    let d2 = vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    let d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let mode = in.params.w;

    // Mode 1: Anti-aliased SDF Pie / Donut / Radial Arc
    if (mode > 0.5 && mode < 1.5) {
        let inner_ratio = clamp(in.params.x, 0.0, 0.98);
        let start_a = in.params.y;
        let sweep = clamp(in.params.z, 0.0, 6.2831853);
        if (sweep <= 0.0005) {
            discard;
        }
        let gap_px = in.border_color.x * in.scale;
        let rounded_caps = in.border_color.y;
        let outer_r = min(in.half_size.x, in.half_size.y) - 1.0;
        let inner_r = outer_r * inner_ratio;
        let p = in.local_pos;
        let rad = length(p);

        var d: f32;
        if (sweep >= 6.2820) {
            if (inner_ratio <= 0.001) {
                d = rad - outer_r;
            } else {
                let mid_r = 0.5 * (outer_r + inner_r);
                let half_t = 0.5 * (outer_r - inner_r);
                d = abs(rad - mid_r) - half_t;
            }
        } else {
            let mid_a = start_a + sweep * 0.5;
            let half_a = sweep * 0.5;
            let ca = cos(-mid_a);
            let sa = sin(-mid_a);
            let rp = vec2<f32>(p.x * ca - p.y * sa, abs(p.x * sa + p.y * ca));
            let sc = vec2<f32>(cos(half_a), sin(half_a));
            let theta = atan2(rp.y, rp.x);

            if (rounded_caps > 0.5 && inner_ratio > 0.001) {
                let mid_r = 0.5 * (outer_r + inner_r);
                let half_t = 0.5 * (outer_r - inner_r);
                if (theta > half_a) {
                    d = length(rp - sc * mid_r) - half_t;
                } else {
                    d = abs(rad - mid_r) - half_t;
                }
            } else {
                var d_rad: f32;
                if (inner_ratio <= 0.001) {
                    d_rad = rad - outer_r;
                } else {
                    let mid_r = 0.5 * (outer_r + inner_r);
                    let half_t = 0.5 * (outer_r - inner_r);
                    d_rad = abs(rad - mid_r) - half_t;
                }
                let proj = max(dot(rp, sc), 0.0);
                let dist_ray = length(rp - sc * proj);
                let d_ang = select(dist_ray, -dist_ray, theta <= half_a) + gap_px;
                d = max(d_rad, d_ang);
            }
        }

        let alpha = 1.0 - smoothstep(-0.75, 0.75, d);
        if (alpha <= 0.001) {
            discard;
        }
        return vec4<f32>(in.fill_color.rgb, in.fill_color.a * alpha);
    }

    // Mode 2: Anti-aliased SDF Line Segment (Solid or Dashed)
    if (mode >= 1.5 && mode < 2.5) {
        let size = in.half_size * 2.0;
        let a = (in.border_color.xy - vec2<f32>(0.5, 0.5)) * size;
        let b = (in.border_color.zw - vec2<f32>(0.5, 0.5)) * size;
        let pa = in.local_pos - a;
        let ba = b - a;
        let ba_len_sq = max(dot(ba, ba), 0.0001);
        let h = clamp(dot(pa, ba) / ba_len_sq, 0.0, 1.0);
        let thick = max(in.params.x * in.scale, 1.0);
        let dist = length(pa - ba * h) - thick * 0.5;
        var alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
        let dash = in.params.y * in.scale;
        if (dash > 0.5) {
            let along = h * sqrt(ba_len_sq);
            let period = dash * 2.0;
            let phase = along - floor(along / period) * period;
            let dash_mask = 1.0 - smoothstep(dash - 0.75, dash + 0.75, phase);
            alpha = alpha * dash_mask;
        }
        if (alpha <= 0.001) {
            discard;
        }
        return vec4<f32>(in.fill_color.rgb, in.fill_color.a * alpha);
    }

    // Mode 3: Anti-aliased Vertical-Gradient Area Trapezoid
    if (mode >= 2.5 && mode < 3.5) {
        let size = in.half_size * 2.0;
        let pos = in.local_pos + in.half_size;
        let u = clamp(pos.x / max(size.x, 0.001), 0.0, 1.0);
        let top_y = mix(in.params.x, in.params.y, u) * size.y;
        let slope = (in.params.y - in.params.x) * size.y / max(size.x, 0.001);
        let d_top = (top_y - pos.y) / sqrt(1.0 + slope * slope);
        let alpha = 1.0 - smoothstep(-0.75, 0.75, d_top);
        if (alpha <= 0.001) {
            discard;
        }
        let v = clamp(pos.y / max(size.y, 0.001), 0.0, 1.0);
        let col = mix(in.fill_color, in.border_color, v);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 4: Anti-aliased Filled Triangle
    if (mode >= 3.5) {
        let size = in.half_size * 2.0;
        let p0 = (in.border_color.xy - vec2<f32>(0.5, 0.5)) * size;
        let p1 = (in.border_color.zw - vec2<f32>(0.5, 0.5)) * size;
        let p2 = (in.params.xy - vec2<f32>(0.5, 0.5)) * size;
        let d = sd_triangle(in.local_pos, p0, p1, p2);
        let alpha = 1.0 - smoothstep(-0.75, 0.75, d);
        if (alpha <= 0.001) {
            discard;
        }
        return vec4<f32>(in.fill_color.rgb, in.fill_color.a * alpha);
    }

    // Mode 0: Standard Rounded Box & Drop Shadow
    let radius_px = in.params.x * in.scale;
    let border_w = in.params.y * in.scale;
    let shadow_blur = in.params.z * in.scale;

    if (shadow_blur > 0.0) {
        let inner_half = max(in.half_size - vec2<f32>(shadow_blur, shadow_blur), vec2<f32>(1.0, 1.0));
        let r = min(radius_px, min(inner_half.x, inner_half.y));
        let dist = sd_rounded_box(in.local_pos, inner_half, r);
        let t = clamp(dist / max(shadow_blur, 1.0), -1.0, 1.0);
        let soft = exp(-max(t, 0.0) * 3.0) * (1.0 - smoothstep(0.0, 1.0, t));
        let alpha = in.fill_color.a * soft;
        if (alpha <= 0.002) {
            discard;
        }
        return vec4<f32>(in.fill_color.rgb, alpha);
    }

    let r = min(radius_px, min(in.half_size.x, in.half_size.y));
    let dist = sd_rounded_box(in.local_pos, in.half_size, r);

    // Anti-aliased outer edge
    let outer_alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
    if (outer_alpha <= 0.001) {
        discard;
    }

    var color = in.fill_color;
    if (border_w > 0.0) {
        let inner_dist = dist + border_w;
        let border_mix = smoothstep(-0.75, 0.75, inner_dist);
        color = mix(in.fill_color, in.border_color, border_mix);
    }

    return vec4<f32>(color.rgb, color.a * outer_alpha);
}
