struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

struct RectInput {
    @location(0) rect: vec4<f32>,          // logical x, y, w, h
    @location(1) fill_color: vec4<f32>,    // solid fill RGBA or gradient stop 0
    @location(2) border_color: vec4<f32>,  // border RGBA (or shape aux for modes 1..4)
    @location(3) params: vec4<f32>,        // mode 0: [shadow_blur (+drop/-inset), dash_len (+dash/-dot), dash_gap, mode]
    @location(4) radii: vec4<f32>,         // logical [tl, tr, br, bl]
    @location(5) border_widths: vec4<f32>, // logical [top, right, bottom, left]
    @location(6) transform: vec4<f32>,     // [pivot_x, pivot_y, scale, rotate_rad]
    @location(7) clip_rect: vec4<f32>,     // logical rounded clip [x, y, w, h] (w <= 0 = off)
    @location(8) clip_radii: vec4<f32>,    // logical rounded clip [tl, tr, br, bl]
    @location(9) grad_color1: vec4<f32>,   // gradient stop 1 RGBA
    @location(10) grad_color2: vec4<f32>,  // gradient stop 2 RGBA
    @location(11) grad_params: vec4<f32>,  // [kind, p1, p2, p3] or inset [ox, oy, spread, 0]
    @location(12) grad_color3: vec4<f32>,  // gradient stop 3 RGBA (4- & 5-stop)
    @location(13) grad_color4: vec4<f32>,  // gradient stop 4 RGBA (5-stop)
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) loc_half: vec4<f32>,      // (local_pos.xy, half_size.xy)
    @location(1) world_meta: vec4<f32>,    // (clip_space.xy, scale, half width of a soft edge in local px)
    @location(2) fill_color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) params: vec4<f32>,
    @location(5) radii: vec4<f32>,
    @location(6) border_widths: vec4<f32>,
    @location(7) clip_rect: vec4<f32>,
    @location(8) clip_radii: vec4<f32>,
    @location(9) grad_color1: vec4<f32>,
    @location(10) grad_color2: vec4<f32>,
    @location(11) grad_params: vec4<f32>,
    @location(12) grad_color3: vec4<f32>,
    @location(13) grad_color4: vec4<f32>,
};

// Where a pixel lies for the rounded clip. Negative radii (`-1 - r`) mark a clip that is turned
// as far as this instance, so the pixel is turned back around the middle of the clip.
fn clip_space(pixel_pos: vec2<f32>, turn: vec2<f32>, clip_rect: vec4<f32>, clip_radii: vec4<f32>, scale: f32) -> vec2<f32> {
    if (clip_radii.x >= 0.0) {
        return pixel_pos;
    }
    let center = (clip_rect.xy + clip_rect.zw * 0.5) * scale;
    let c = turn / max(length(turn), 0.0001);
    let v = pixel_pos - center;
    return center + vec2<f32>(c.x * v.x + c.y * v.y, c.x * v.y - c.y * v.x);
}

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
    // A turned edge crosses pixels, so its soft half needs room outside of the box.
    let pad = select(0.0, 1.0 / max(length(inst.transform.xy), 0.0001), abs(inst.transform.y) > 0.00001 && (inst.params.w < 0.5 || inst.params.w > 4.5));
    let local = (uv - 0.5) * phys_rect.zw + (uv * 2.0 - 1.0) * pad;
    var pixel_pos = phys_rect.xy + phys_rect.zw * 0.5 + local;

    let xa = inst.transform.x;
    let xb = inst.transform.y;
    let xt = inst.transform.zw * scale;
    pixel_pos = vec2<f32>(
        xa * pixel_pos.x - xb * pixel_pos.y,
        xb * pixel_pos.x + xa * pixel_pos.y
    ) + xt;

    let ndc = vec2<f32>(
        (pixel_pos.x / globals.viewport_size.x) * 2.0 - 1.0,
        1.0 - (pixel_pos.y / globals.viewport_size.y) * 2.0
    );

    var out: VertexOutput;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.loc_half = vec4<f32>(local, phys_rect.zw * 0.5);
    out.world_meta = vec4<f32>(clip_space(pixel_pos, inst.transform.xy, inst.clip_rect, inst.clip_radii, scale), scale, 0.75 / max(length(inst.transform.xy), 0.0001));
    out.fill_color = inst.fill_color;
    out.border_color = inst.border_color;
    out.params = inst.params;
    out.radii = inst.radii;
    out.border_widths = inst.border_widths;
    out.clip_rect = inst.clip_rect;
    out.clip_radii = select(inst.clip_radii, -1.0 - inst.clip_radii, inst.clip_radii < vec4<f32>(0.0));
    out.grad_color1 = inst.grad_color1;
    out.grad_color2 = inst.grad_color2;
    out.grad_params = inst.grad_params;
    out.grad_color3 = inst.grad_color3;
    out.grad_color4 = inst.grad_color4;
    return out;
}

// Per-corner rounded box SDF: r = vec4(tl, tr, br, bl) in physical pixels.
fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(vec2<f32>(r.x, r.w), vec2<f32>(r.y, r.z), p.x > 0.0);
    let corner_r = select(rx.x, rx.y, p.y > 0.0);
    let cr = min(corner_r, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(cr, cr);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - cr;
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

fn eval_clip_alpha(pixel_pos: vec2<f32>, scale: f32, clip_rect: vec4<f32>, clip_radii: vec4<f32>) -> f32 {
    if (clip_rect.z <= 0.0 || clip_rect.w <= 0.0) {
        return 1.0;
    }
    let phys = clip_rect * scale;
    let half_c = phys.zw * 0.5;
    let center = phys.xy + half_c;
    let d = sd_rounded_box_4(pixel_pos - center, half_c, clip_radii * scale);
    return 1.0 - smoothstep(-0.75, 0.75, d);
}

fn eval_gradient(
    uv: vec2<f32>,
    c0: vec4<f32>,
    c1: vec4<f32>,
    c2: vec4<f32>,
    c3: vec4<f32>,
    c4: vec4<f32>,
    gp: vec4<f32>,
) -> vec4<f32> {
    let kind = gp.x;
    if (kind < 0.5) {
        return c0;
    }
    var t = 0.0;
    let tier = floor(kind / 10.0);
    let n_stops = clamp(tier + 2.0, 2.0, 5.0);
    let base_kind = kind - tier * 10.0;
    if (base_kind < 1.5) {
        // Linear gradient: gp.y = angle_rad (CSS: 0=up, 90=right, 180=down)
        let dir = vec2<f32>(sin(gp.y), -cos(gp.y));
        let proj = dot(uv - vec2<f32>(0.5, 0.5), dir);
        let extent = 0.5 * (abs(dir.x) + abs(dir.y));
        t = clamp(proj / max(extent * 2.0, 0.0001) + 0.5, 0.0, 1.0);
    } else if (base_kind < 2.5) {
        // Radial gradient: gp.yz = center, gp.w = radius
        let d = length(uv - gp.yz);
        t = clamp(d / max(gp.w, 0.0001), 0.0, 1.0);
    } else {
        // Conic / sweep gradient: gp.yz = center, gp.w = start_rad (0 = 12 o'clock)
        let v = uv - gp.yz;
        let a = atan2(v.x, -v.y) - gp.w;
        let tau = 6.2831853;
        t = fract(a / tau);
    }
    let scaled = clamp(t, 0.0, 1.0) * (n_stops - 1.0);
    if (scaled <= 1.0) {
        return mix(c0, c1, scaled);
    }
    if (scaled <= 2.0) {
        return mix(c1, c2, scaled - 1.0);
    }
    if (scaled <= 3.0) {
        return mix(c2, c3, scaled - 2.0);
    }
    return mix(c3, c4, clamp(scaled - 3.0, 0.0, 1.0));
}

// Approximate arc-length parameter around a rounded box perimeter for uniform dashed/dotted borders.
fn perimeter_arc_pos(p: vec2<f32>, half_size: vec2<f32>, r: vec4<f32>) -> f32 {
    let min_h = min(half_size.x, half_size.y);
    let rtl = min(r.x, min_h);
    let rtr = min(r.y, min_h);
    let rbr = min(r.z, min_h);
    let rbl = min(r.w, min_h);
    let top_len = max(half_size.x * 2.0 - rtl - rtr, 0.0);
    let right_len = max(half_size.y * 2.0 - rtr - rbr, 0.0);
    let bot_len = max(half_size.x * 2.0 - rbr - rbl, 0.0);
    let left_len = max(half_size.y * 2.0 - rbl - rtl, 0.0);
    let pi_half = 1.5707963;

    // Top edge
    if (p.y < 0.0 && abs(p.y) >= abs(p.x) * (half_size.y / max(half_size.x, 1.0))) {
        let x0 = -half_size.x + rtl;
        let x1 = half_size.x - rtr;
        if (p.x < x0) {
            let v = p - vec2<f32>(x0, -half_size.y + rtl);
            let a = atan2(v.y, v.x) + 3.1415926; // 0..pi/2
            return top_len + right_len + bot_len + left_len + (rtr + rbr + rbl) * pi_half + a * rtl;
        }
        if (p.x > x1) {
            let v = p - vec2<f32>(x1, -half_size.y + rtr);
            let a = atan2(v.y, v.x) + pi_half; // 0..pi/2
            return top_len + clamp(a, 0.0, pi_half) * rtr;
        }
        return p.x - x0;
    }
    let off_r = top_len + rtr * pi_half;
    // Right edge
    if (p.x > 0.0 && abs(p.x) >= abs(p.y) * (half_size.x / max(half_size.y, 1.0))) {
        let y0 = -half_size.y + rtr;
        let y1 = half_size.y - rbr;
        if (p.y < y0) {
            let v = p - vec2<f32>(half_size.x - rtr, y0);
            let a = atan2(v.y, v.x) + pi_half;
            return top_len + clamp(a, 0.0, pi_half) * rtr;
        }
        if (p.y > y1) {
            let v = p - vec2<f32>(half_size.x - rbr, y1);
            let a = atan2(v.y, v.x);
            return off_r + right_len + clamp(a, 0.0, pi_half) * rbr;
        }
        return off_r + (p.y - y0);
    }
    let off_b = off_r + right_len + rbr * pi_half;
    // Bottom edge
    if (p.y >= 0.0) {
        let x0 = -half_size.x + rbl;
        let x1 = half_size.x - rbr;
        if (p.x > x1) {
            let v = p - vec2<f32>(x1, half_size.y - rbr);
            let a = atan2(v.y, v.x);
            return off_r + right_len + clamp(a, 0.0, pi_half) * rbr;
        }
        if (p.x < x0) {
            let v = p - vec2<f32>(x0, half_size.y - rbl);
            let a = atan2(v.y, v.x) - pi_half;
            return off_b + bot_len + clamp(a, 0.0, pi_half) * rbl;
        }
        return off_b + (x1 - p.x);
    }
    let off_l = off_b + bot_len + rbl * pi_half;
    let y1 = half_size.y - rbl;
    return off_l + max(y1 - p.y, 0.0);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let local_pos = in.loc_half.xy;
    let half_size = in.loc_half.zw;
    let pixel_pos = in.world_meta.xy;
    let scale = in.world_meta.z;
    let aa = in.world_meta.w;
    let clip_alpha = eval_clip_alpha(pixel_pos, scale, in.clip_rect, in.clip_radii);
    if (clip_alpha <= 0.001) {
        discard;
    }

    let mode = in.params.w;

    // Mode 1: Anti-aliased SDF Pie / Donut / Radial Arc
    if (mode > 0.5 && mode < 1.5) {
        let inner_ratio = clamp(in.params.x, 0.0, 0.98);
        let start_a = in.params.y;
        let sweep = clamp(in.params.z, 0.0, 6.2831853);
        if (sweep <= 0.0005) { discard; }
        let gap_px = in.border_color.x * scale;
        let rounded_caps = in.border_color.y;
        let outer_r = min(half_size.x, half_size.y) - 1.0;
        let inner_r = outer_r * inner_ratio;
        let rad = length(local_pos);
        var d: f32;
        if (sweep >= 6.2820) {
            if (inner_ratio <= 0.001) {
                d = rad - outer_r;
            } else {
                let mid_r = 0.5 * (outer_r + inner_r);
                d = abs(rad - mid_r) - 0.5 * (outer_r - inner_r);
            }
        } else {
            let mid_a = start_a + sweep * 0.5;
            let half_a = sweep * 0.5;
            let ca = cos(-mid_a);
            let sa = sin(-mid_a);
            let rp = vec2<f32>(local_pos.x * ca - local_pos.y * sa, abs(local_pos.x * sa + local_pos.y * ca));
            let sc = vec2<f32>(cos(half_a), sin(half_a));
            let theta = atan2(rp.y, rp.x);
            if (rounded_caps > 0.5 && inner_ratio > 0.001) {
                let mid_r = 0.5 * (outer_r + inner_r);
                let half_t = 0.5 * (outer_r - inner_r);
                if (theta > half_a) { d = length(rp - sc * mid_r) - half_t; }
                else { d = abs(rad - mid_r) - half_t; }
            } else {
                var d_rad: f32;
                if (inner_ratio <= 0.001) { d_rad = rad - outer_r; }
                else {
                    let mid_r = 0.5 * (outer_r + inner_r);
                    d_rad = abs(rad - mid_r) - 0.5 * (outer_r - inner_r);
                }
                let proj = max(dot(rp, sc), 0.0);
                let dist_ray = length(rp - sc * proj);
                let d_ang = select(dist_ray, -dist_ray, theta <= half_a) + gap_px;
                d = max(d_rad, d_ang);
            }
        }
        let alpha = (1.0 - smoothstep(-aa, aa, d)) * clip_alpha;
        if (alpha <= 0.001) { discard; }
        let box_uv = clamp((local_pos + half_size) / max(half_size * 2.0, vec2<f32>(0.001)), vec2<f32>(0.0), vec2<f32>(1.0));
        let col = eval_gradient(box_uv, in.fill_color, in.grad_color1, in.grad_color2, in.grad_color3, in.grad_color4, in.grad_params);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 2: Anti-aliased SDF Line Segment (Solid, Dashed, or Gradient)
    if (mode >= 1.5 && mode < 2.5) {
        let size = half_size * 2.0;
        let a = (in.border_color.xy - vec2<f32>(0.5, 0.5)) * size;
        let b = (in.border_color.zw - vec2<f32>(0.5, 0.5)) * size;
        let pa = local_pos - a;
        let ba = b - a;
        let ba_len_sq = max(dot(ba, ba), 0.0001);
        let h = clamp(dot(pa, ba) / ba_len_sq, 0.0, 1.0);
        let thick = max(in.params.x * scale, 1.0);
        let dist = length(pa - ba * h) - thick * 0.5;
        var alpha = 1.0 - smoothstep(-aa, aa, dist);
        let dash = in.params.y * scale;
        if (dash > 0.5) {
            let along = h * sqrt(ba_len_sq);
            let period = dash * 2.0;
            let phase = along - floor(along / period) * period;
            alpha = alpha * (1.0 - smoothstep(dash - aa, dash + aa, phase));
        }
        alpha = alpha * clip_alpha;
        if (alpha <= 0.001) { discard; }
        let box_uv = clamp((local_pos + half_size) / max(size, vec2<f32>(0.001)), vec2<f32>(0.0), vec2<f32>(1.0));
        let col = eval_gradient(box_uv, in.fill_color, in.grad_color1, in.grad_color2, in.grad_color3, in.grad_color4, in.grad_params);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 3: Anti-aliased Vertical-Gradient Area Trapezoid
    if (mode >= 2.5 && mode < 3.5) {
        let size = half_size * 2.0;
        let pos = local_pos + half_size;
        let u = clamp(pos.x / max(size.x, 0.001), 0.0, 1.0);
        let top_y = mix(in.params.x, in.params.y, u) * size.y;
        let slope = (in.params.y - in.params.x) * size.y / max(size.x, 0.001);
        let d_top = (top_y - pos.y) / sqrt(1.0 + slope * slope);
        let alpha = (1.0 - smoothstep(-aa, aa, d_top)) * clip_alpha;
        if (alpha <= 0.001) { discard; }
        let v = clamp(pos.y / max(size.y, 0.001), 0.0, 1.0);
        let col = mix(in.fill_color, in.border_color, v);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 4: Anti-aliased Filled Triangle (Solid or Gradient)
    if (mode >= 3.5 && mode < 4.5) {
        let size = half_size * 2.0;
        let p0 = (in.border_color.xy - vec2<f32>(0.5, 0.5)) * size;
        let p1 = (in.border_color.zw - vec2<f32>(0.5, 0.5)) * size;
        let p2 = (in.params.xy - vec2<f32>(0.5, 0.5)) * size;
        let d = sd_triangle(local_pos, p0, p1, p2);
        let alpha = (1.0 - smoothstep(-aa, aa, d)) * clip_alpha;
        if (alpha <= 0.001) { discard; }
        let box_uv = clamp((local_pos + half_size) / max(size, vec2<f32>(0.001)), vec2<f32>(0.0), vec2<f32>(1.0));
        let col = eval_gradient(box_uv, in.fill_color, in.grad_color1, in.grad_color2, in.grad_color3, in.grad_color4, in.grad_params);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 5: Anti-aliased Hollow Rounded Box Stroke (Solid or Gradient)
    if (mode >= 4.5) {
        let r_phys = in.radii * scale;
        let d_out = sd_rounded_box_4(local_pos, half_size, r_phys);
        let sw = max(in.params.x * scale, 1.0);
        let d_in = d_out + sw;
        let alpha = (1.0 - smoothstep(-aa, aa, d_out)) * smoothstep(-aa, aa, d_in) * clip_alpha;
        if (alpha <= 0.001) { discard; }
        let box_uv = clamp((local_pos + half_size) / max(half_size * 2.0, vec2<f32>(0.001)), vec2<f32>(0.0), vec2<f32>(1.0));
        let col = eval_gradient(box_uv, in.fill_color, in.grad_color1, in.grad_color2, in.grad_color3, in.grad_color4, in.grad_params);
        return vec4<f32>(col.rgb, col.a * alpha);
    }

    // Mode 0: Full BoxDecoration (Per-Corner SDF, Gradients, Per-Side/Dashed/Dotted Border, Drop & Inset Shadow)
    let r_phys = in.radii * scale;
    let shadow_blur_param = in.params.x;

    // Outer Drop Shadow (shadow_blur_param > 0)
    if (shadow_blur_param > 0.0) {
        let blur = shadow_blur_param * scale;
        let inner_half = max(half_size - vec2<f32>(blur, blur), vec2<f32>(1.0, 1.0));
        let dist = sd_rounded_box_4(local_pos, inner_half, r_phys);
        let t = clamp(dist / max(blur, 1.0), -1.0, 1.0);
        let soft = exp(-max(t, 0.0) * 3.0) * (1.0 - smoothstep(0.0, 1.0, t));
        let alpha = in.fill_color.a * soft * clip_alpha;
        if (alpha <= 0.002) { discard; }
        return vec4<f32>(in.fill_color.rgb, alpha);
    }

    let dist = sd_rounded_box_4(local_pos, half_size, r_phys);
    let outer_alpha = (1.0 - smoothstep(-aa, aa, dist)) * clip_alpha;
    if (outer_alpha <= 0.001) {
        discard;
    }

    // Inset Shadow (shadow_blur_param < 0)
    if (shadow_blur_param < 0.0) {
        let blur = max(-shadow_blur_param * scale, 1.0);
        let off = in.grad_params.xy * scale;
        let spread = in.grad_params.z * scale;
        let inner_b = max(half_size - vec2<f32>(spread, spread), vec2<f32>(0.0, 0.0));
        let inner_r = max(r_phys - vec4<f32>(spread, spread, spread, spread), vec4<f32>(0.0));
        let d_in = sd_rounded_box_4(local_pos - off, inner_b, inner_r);
        let depth = max(-d_in, 0.0);
        let t = clamp(depth / blur, 0.0, 1.0);
        let inner_glow = select(exp(-t * 3.0) * (1.0 - smoothstep(0.0, 1.0, t)), 1.0, d_in >= 0.0);
        let alpha = in.fill_color.a * inner_glow * outer_alpha;
        if (alpha <= 0.002) { discard; }
        return vec4<f32>(in.fill_color.rgb, alpha);
    }

    // Fill colour (Solid or Linear/Radial/Conic Gradient)
    let box_uv = clamp((local_pos + half_size) / max(half_size * 2.0, vec2<f32>(0.001)), vec2<f32>(0.0), vec2<f32>(1.0));
    let base_fill = eval_gradient(box_uv, in.fill_color, in.grad_color1, in.grad_color2, in.grad_color3, in.grad_color4, in.grad_params);
    var color = base_fill;

    // Per-side Border (Solid, Dashed, or Dotted)
    var bw = in.border_widths * scale; // [top, right, bottom, left]
    let max_bw = max(max(bw.x, bw.y), max(bw.z, bw.w));
    // A side without a border ends outside, or its soft edge would show as a faint line.
    bw = select(bw, vec4<f32>(-2.0 * aa), bw <= vec4<f32>(0.0));
    if (max_bw > 0.0 && in.border_color.a > 0.001) {
        var inner_dist: f32;
        if (abs(bw.x - bw.y) < 0.01 && abs(bw.y - bw.z) < 0.01 && abs(bw.z - bw.w) < 0.01) {
            inner_dist = dist + bw.x;
        } else {
            let inner_b = max(half_size - vec2<f32>((bw.w + bw.y) * 0.5, (bw.x + bw.z) * 0.5), vec2<f32>(0.0, 0.0));
            let inner_c = vec2<f32>((bw.w - bw.y) * 0.5, (bw.x - bw.z) * 0.5);
            let ir = vec4<f32>(
                max(r_phys.x - max(bw.x, bw.w), 0.0),
                max(r_phys.y - max(bw.x, bw.y), 0.0),
                max(r_phys.z - max(bw.z, bw.y), 0.0),
                max(r_phys.w - max(bw.z, bw.w), 0.0)
            );
            inner_dist = sd_rounded_box_4(local_pos - inner_c, inner_b, ir);
        }
        var border_mix = smoothstep(-aa, aa, inner_dist);

        // Dashed (params.y > 0) or Dotted (params.y < 0)
        let dash_param = in.params.y;
        if (abs(dash_param) > 0.01 && border_mix > 0.001) {
            let perim = perimeter_arc_pos(local_pos, half_size, r_phys);
            let gap = max(in.params.z * scale, 1.0);
            if (dash_param > 0.0) {
                let dash = max(dash_param * scale, 1.0);
                let period = dash + gap;
                let phase = perim - floor(perim / period) * period;
                let d_mask = 1.0 - smoothstep(dash - aa, dash + aa, phase);
                border_mix = border_mix * d_mask;
            } else {
                let dot_d = max(-dash_param * scale, 1.0);
                let dot_r = dot_d * 0.5;
                let period = dot_d + gap;
                let phase = perim - floor(perim / period) * period;
                let center_d = dist + max_bw * 0.5;
                let dot_dist = length(vec2<f32>(phase - dot_r, center_d)) - dot_r;
                border_mix = border_mix * (1.0 - smoothstep(-aa, aa, dot_dist));
            }
        }

        // Alpha-aware blend so borders over transparent fills stay crisp.
        let out_a = mix(base_fill.a, in.border_color.a, border_mix);
        let out_rgb = select(
            mix(base_fill.rgb, in.border_color.rgb, border_mix),
            in.border_color.rgb,
            base_fill.a <= 0.001
        );
        color = vec4<f32>(out_rgb, out_a);
    }

    return vec4<f32>(color.rgb, color.a * outer_alpha);
}
