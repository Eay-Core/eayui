// Liquid glass. Optics ported from rust-glass (MIT/Apache-2.0,
// https://github.com/nannndev/rust-glass, gpu/glass.wgsl): the surface is flat
// in the middle and curves down near its outline. A ray through the curved
// part is bent towards the middle, so pixels near the edge show the backdrop
// from further inside. Red bends more than blue (dispersion).
//
// Differences from the original: no light spill, and the backdrop comes from
// eayui's snapshot (already blurred when the material asks for it) instead of
// mip levels.
// Only textureSampleLevel is used, so non-uniform branches are WebGPU-safe.

struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(1) @binding(0) var src_tex: texture_2d<f32>;
@group(1) @binding(1) var src_sampler: sampler;

struct GlassParams {
    rect: vec4<f32>,       // logical [x, y, w, h]
    radii: vec4<f32>,      // logical [tl, tr, br, bl]
    clip_rect: vec4<f32>,  // logical rounded clip [x, y, w, h]
    clip_radii: vec4<f32>,
    transform: vec4<f32>,  // [pivot_x, pivot_y, scale, rotate_rad] (logical pivot)
    lens: vec4<f32>,       // physical [inner_amount, inner_height, outer_amount, outer_height]
    face: vec4<f32>,       // [dispersion, saturation, face_lo, face_hi]
    rim: vec4<f32>,        // [rim, rim_width_px, rim_base, dark_edge]
    light: vec4<f32>,      // [inner_glow, inner_shadow, dark, tint_follow]
    tint: vec4<f32>,
    backdrop: vec4<f32>,   // [backdrop uv per physical px x, y, press 0..1, 0]
    // Below: physical px, positions from the centre of `rect`.
    glow: vec4<f32>,       // [x, y, strength, radius]
    shadow: vec4<f32>,     // [opacity, blur, offset y, tint]
    form: vec4<f32>,       // [corner smoothing, fuse, shape count, quad padding]
    shapes: array<vec4<f32>, 8>,      // fused shapes [cx, cy, half w, half h]
    shape_tints: array<vec4<f32>, 8>,
    shape_radii: array<vec4<f32>, 2>,
};

@group(2) @binding(0) var<uniform> g: GlassParams;

struct VOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local: vec2<f32>,   // physical px from the centre, untransformed
    @location(1) screen: vec2<f32>,  // physical px on screen, transformed
};

fn xform(p: vec2<f32>) -> vec2<f32> {
    let a = g.transform.x;
    let b = g.transform.y;
    let t = g.transform.zw * globals.scale_factor;
    return vec2<f32>(a * p.x - b * p.y, b * p.x + a * p.y) + t;
}

@vertex
fn vs_glass(@builtin(vertex_index) vid: u32) -> VOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
    );
    let k = globals.scale_factor;
    let r = g.rect * k;
    let pad = g.form.w;
    let p = r.xy - vec2<f32>(pad) + quad[vid] * (r.zw + vec2<f32>(pad * 2.0));
    let sp = xform(p);
    var o: VOut;
    o.clip_pos = vec4<f32>(
        sp.x / globals.viewport_size.x * 2.0 - 1.0,
        1.0 - sp.y / globals.viewport_size.y * 2.0,
        0.0,
        1.0,
    );
    o.local = p - (r.xy + r.zw * 0.5);
    o.screen = sp;
    return o;
}

// Signed distance and outward normal of a box with corners of radius `cr`.
// `smoothing` 1 blends the corner into the sides (a superellipse) as Apple's
// continuous corners do. x = distance, yz = normal.
fn sd_round_n(p: vec2<f32>, b: vec2<f32>, cr: f32, smoothing: f32) -> vec3<f32> {
    let s = select(vec2<f32>(-1.0), vec2<f32>(1.0), p >= vec2<f32>(0.0));
    var r = vec2<f32>(cr);
    var n = 2.0;
    if (smoothing > 0.0) {
        // Room along each side for the longer curve; circles have none and stay circles.
        let room = clamp((b - r) / (0.35 * cr), vec2<f32>(0.0), vec2<f32>(1.0)) * smoothing;
        let both = min(room.x, room.y);
        r = min(r * (vec2<f32>(1.0) + mix(0.16, 0.35, both) * room), b);
        n = 2.0 + mix(0.18 * max(room.x, room.y), 0.83, both);
    }
    let q = abs(p) - b + r;
    if (q.x > 0.0 && q.y > 0.0) {
        if (smoothing <= 0.0) {
            let l = max(length(q), 1e-4);
            return vec3<f32>(l - cr, s * q / l);
        }
        let u = q / r;
        let l = max(pow(pow(u.x, n) + pow(u.y, n), 1.0 / n), 1e-4);
        let grad = vec2<f32>(pow(u.x, n - 1.0), pow(u.y, n - 1.0)) * pow(l, 1.0 - n) / r;
        let gl = max(length(grad), 1e-5);
        return vec3<f32>((l - 1.0) / gl, s * grad / gl);
    }
    let e = q - r;
    if (e.x > e.y) {
        return vec3<f32>(e.x, s.x, 0.0);
    }
    return vec3<f32>(e.y, 0.0, s.y);
}

// The radius in the quadrant of `p`, from [tl, tr, br, bl].
fn corner_radius(p: vec2<f32>, b: vec2<f32>, r4: vec4<f32>) -> f32 {
    let rx = select(vec2<f32>(r4.x, r4.w), vec2<f32>(r4.y, r4.z), p.x > 0.0);
    return max(min(select(rx.x, rx.y, p.y > 0.0), min(b.x, b.y)), 0.001);
}

fn sd_box(p: vec2<f32>, b: vec2<f32>, r4: vec4<f32>) -> f32 {
    return sd_round_n(p, b, corner_radius(p, b, r4), 0.0).x;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

fn vibrance(c: vec3<f32>, s: f32) -> vec3<f32> {
    return max(mix(vec3<f32>(luma(c)), c, s), vec3<f32>(0.0));
}

fn gauss(x: f32) -> f32 {
    return exp(-x * x);
}

// Quarter-circle bevel: 1 at the rim, falling steeply to 0 where the curve ends.
fn bevel(t: f32) -> f32 {
    let u = 1.0 - clamp(t, 0.0, 1.0);
    return 1.0 - sqrt(max(1.0 - u * u, 0.0));
}

// Displacement along the outward normal at `depth` px below the outline.
fn lens(depth: f32) -> f32 {
    return g.lens.z * bevel(depth / max(g.lens.w, 0.5))
        - g.lens.x * bevel(depth / max(g.lens.y, 0.5));
}

// Premultiplied: alpha is below 1 where a transparent window has nothing behind the glass.
fn sample_bg(p: vec2<f32>) -> vec4<f32> {
    let q = clamp(p, vec2<f32>(0.5), globals.viewport_size - vec2<f32>(0.5));
    return textureSampleLevel(src_tex, src_sampler, q * g.backdrop.xy, 0.0);
}

// Element space to screen space for directions (the element's own rotation).
fn to_screen(v: vec2<f32>) -> vec2<f32> {
    let ab = g.transform.xy;
    let s = length(ab);
    if (s < 0.0001) {
        return v;
    }
    let c = ab.x / s;
    let sn = ab.y / s;
    return vec2<f32>(v.x * c - v.y * sn, v.x * sn + v.y * c);
}

// The glass outline seen from one pixel.
struct Field {
    d: f32,             // signed distance
    n: vec2<f32>,       // outward normal
    tint: vec4<f32>,
    half: f32,          // half thickness of the body
    center: vec2<f32>,
};

// Several shapes merge like drops of liquid (a smooth minimum).
fn field(p: vec2<f32>) -> Field {
    let k = globals.scale_factor;
    var f: Field;
    f.tint = g.tint;
    if (g.form.z < 0.5) {
        let b = g.rect.zw * k * 0.5;
        let one = sd_round_n(p, b, corner_radius(p, b, g.radii * k), g.form.x);
        f.d = one.x;
        f.n = one.yz;
        f.half = min(b.x, b.y);
        return f;
    }
    let fuse = max(g.form.y, 0.001);
    f.d = 1e6;
    for (var i = 0; i < i32(g.form.z); i++) {
        let s = g.shapes[i];
        let o = sd_round_n(p - s.xy, s.zw, max(g.shape_radii[i / 4][i % 4], 0.001), g.form.x);
        let t = clamp(0.5 + 0.5 * (o.x - f.d) / fuse, 0.0, 1.0);
        f.n = mix(o.yz, f.n, t);
        f.tint = mix(g.shape_tints[i], f.tint, t);
        f.half = mix(min(s.z, s.w), f.half, t);
        f.center = mix(s.xy, f.center, t);
        f.d = mix(o.x, f.d, t) - fuse * t * (1.0 - t);
    }
    f.n = f.n / max(length(f.n), 1e-4);
    return f;
}

// How much of this pixel the outline (at distance `d`) covers.
fn coverage(d: f32) -> f32 {
    return smoothstep(0.72, -0.72, d);
}

fn clip_mask(in: VOut) -> f32 {
    let k = globals.scale_factor;
    if (g.clip_rect.z > 0.0 && g.clip_rect.w > 0.0) {
        let phys = g.clip_rect * k;
        let hc = phys.zw * 0.5;
        let dc = sd_box(in.screen - (phys.xy + hc), hc, g.clip_radii * k);
        return 1.0 - smoothstep(-0.75, 0.75, dc);
    }
    return 1.0;
}

// Drop shadow, premultiplied, tinted by the light that came through the glass.
fn drop_shadow(in: VOut, f: Field) -> vec4<f32> {
    if (g.shadow.x <= 0.0) {
        return vec4<f32>(0.0);
    }
    let k = globals.scale_factor;
    let d = field(in.local - vec2<f32>(0.0, g.shadow.z)).d;
    let soft = 1.0 / (1.0 + exp(min(d / (g.shadow.y * 0.38), 40.0)));
    let contact = exp(-max(f.d, 0.0) / (1.2 * k)) * min(g.rim.w, 0.3) * 0.3;
    let a = clamp(g.shadow.x * soft + contact, 0.0, 1.0);
    let xs = length(g.transform.xy);
    let through = mix(in.local - f.n * (max(f.d, 0.0) + f.half * 0.95), f.center, 0.55);
    let e = f.half * 0.45;
    var bg = vec4<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let tap = through + vec2<f32>(select(-e, e, (i & 1) == 1), select(-e, e, i > 1));
        bg += sample_bg(in.screen + to_screen(tap - in.local) * xs) * 0.25;
    }
    let c = vibrance(bg.rgb, 2.4);
    return vec4<f32>(min(c * c * 1.05, vec3<f32>(1.0)) * g.shadow.w * a, a);
}

// The glass body, premultiplied: opaque wherever the backdrop is.
fn shade(in: VOut, f: Field) -> vec4<f32> {
    let k = globals.scale_factor;
    let d = f.d;
    let n = f.n;
    let half = f.half;
    let tint = f.tint;
    let depth = max(-d, 0.0);
    let xs = length(g.transform.xy);
    // The outline normal as it points on screen: a rotated element bends the
    // backdrop along its turned edge and is still lit from the top of the screen.
    let n_screen = to_screen(n);
    let ns = n_screen * xs;

    // Virtual light from above.
    let light_dir = vec2<f32>(0.0, -1.0);
    let facing = dot(n_screen, light_dir);
    let near = max(facing, 0.0);
    let far = max(-facing, 0.0);

    // Lens. Dispersion flips on the far side, where light leaves the body.
    let even = mix(1.0, -0.55, smoothstep(0.0, 0.5, far));
    let dispersion = g.face.x * even;
    let shift = lens(depth);
    // How many backdrop px one screen px covers along the normal; near the
    // rim this grows quickly, so those pixels are supersampled.
    let foot = abs(1.0 - lens(depth + 0.5) + lens(max(depth - 0.5, 0.0)));
    let spread = abs(shift * dispersion);

    var c: vec3<f32>;
    var a = 0.0;
    if (spread > 0.35 || foot > 1.3) {
        var sum = vec3<f32>(0.0);
        var wsum = vec3<f32>(0.0);
        for (var i = 0; i < 8; i++) {
            let t = (f32(i) + 0.5) / 8.0;
            // Wavelength and sub-pixel depth run through different orders.
            let sub = (f32((i * 5 + 2) % 8) + 0.5) / 8.0 - 0.5;
            let w = max(vec3<f32>(1.0) - abs(vec3<f32>(t) - vec3<f32>(0.0, 0.5, 1.0)) * 1.9, vec3<f32>(0.0));
            let hue = 1.0 - 2.0 * t;
            let kk = lens(max(depth + sub, 0.0)) * (1.0 + dispersion * hue) - sub;
            let s = sample_bg(in.screen + ns * kk);
            sum += s.rgb * w;
            a += s.a / 8.0;
            wsum += w;
        }
        c = sum / wsum;
    } else {
        let s = sample_bg(in.screen + ns * shift);
        c = s.rgb;
        a = s.a;
    }

    // Face: vibrancy, range compression, tint.
    c = vibrance(c, g.face.y);
    let lum = luma(c) / max(a, 0.004);
    c = vec3<f32>(g.face.z * a) + c * (g.face.w - g.face.z);
    if (tint.a > 0.0) {
        let toned = tint.rgb * (0.86 + 0.26 * lum) + vec3<f32>(0.05 * lum);
        c = mix(c, mix(tint.rgb, toned, g.light.w), tint.a);
        a = mix(a, 1.0, tint.a);
    }
    // Pressed glass lights up from within.
    let press = clamp(g.backdrop.z, 0.0, 1.0);
    let lit = press * mix(0.10, 0.07, g.light.z);
    c = mix(c, vec3<f32>(1.0), lit);
    a = mix(a, 1.0, lit);

    // Directional light: soft shade on the near side, focused light far side.
    let body = max(min(half * 0.95, 34.0 * k), 1.0);
    let e = 1.0 - smoothstep(0.0, body, depth);
    c = c * (1.0 - g.light.y * e * e * near);
    let glow = g.light.x * e * e * far;
    c = mix(c, vec3<f32>(1.0), glow);
    a = mix(a, 1.0, glow);

    // Dark line just inside the outline, coloured by the body behind it.
    let sd = -d;
    let edge = gauss(max(sd - 0.18 * k, 0.0) / max(0.40 * k, 0.7));
    if (edge > 0.01 && g.rim.w > 0.0) {
        let q = mix(in.local - n * half, f.center, 0.8);
        let behind = sample_bg(in.screen + to_screen(q - in.local) * xs);
        let body_c = vibrance(behind.rgb, 3.0);
        let kd = g.rim.w * edge * (1.0 - 0.92 * smoothstep(0.1, 0.8, far));
        c = mix(c, body_c * 0.5, kd);
        a = mix(a, behind.a, kd);
    }

    // The surface curving away: a band a shade darker on light glass and
    // lighter on dark glass, so the edge reads as the body turning.
    let dark = g.light.z;
    let band_w = max(min(g.lens.y * 0.55, half * 0.5), 2.0 * k);
    let band = 1.0 - smoothstep(0.0, band_w, depth);
    let turn = band * band * mix(0.05, 0.0, dark);
    c = mix(c, vec3<f32>(dark), turn);
    a = mix(a, 1.0, turn);

    // Specular rim: a fine line that fades softly into the body.
    let rw = max(g.rim.y, 0.9);
    let line = gauss((sd - rw * 0.55) / (rw * 0.68));
    let soft = exp(-max(sd, 0.0) / (rw * 3.2));
    let profile = 0.55 * line + 0.45 * soft * (1.0 - 0.5 * dark);
    let halo = exp(-depth / max(2.0 * k, 0.8)) * min(g.light.x * 2.4, 0.6) * smoothstep(0.0, 0.5, far);
    let dir = (1.0 - 0.9 * g.rim.w) * pow(near, 1.6) + pow(far, 1.2);
    let key = g.rim.z + (1.0 - g.rim.z) * min(dir, 1.0);
    let rim_rgb = mix(vec3<f32>(1.0), min(vibrance(c, 1.4) * 1.5 + 0.15, vec3<f32>(1.0)), 0.25);
    let rim_a = clamp(g.rim.x * (1.0 + 0.35 * press) * (key * profile + dir * halo), 0.0, 1.0);
    c = mix(c, rim_rgb, rim_a);
    a = clamp(mix(a, 1.0, rim_a), 0.0, 1.0);

    // Touch light: spreads from the pointer through the body and catches the
    // rim nearby.
    if (g.glow.z > 0.0) {
        let q = (in.local - g.glow.xy) / max(g.glow.w, 1.0);
        let w = g.glow.z * exp(-dot(q, q) * 1.6);
        let touch = clamp(w * (mix(0.42, 0.30, dark) + profile * 0.6), 0.0, 1.0);
        c = mix(c, vec3<f32>(1.0), touch);
        a = mix(a, 1.0, touch);
    }

    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(a)), a);
}

@fragment
fn fs_glass(in: VOut) -> @location(0) vec4<f32> {
    let f = field(in.local);
    let cov = coverage(f.d);
    let mask = clip_mask(in);
    let under = drop_shadow(in, f) * (1.0 - cov);
    let a = cov + under.a;
    if (a * mask <= 0.001) {
        discard;
    }
    // Not premultiplied: this pipeline multiplies by alpha when it blends.
    let c = shade(in, f).rgb;
    if (under.a <= 0.0) {
        return vec4<f32>(c, cov * mask);
    }
    return vec4<f32>((c * cov + under.rgb) / a, a * mask);
}

// The two draws of a canvas that lets the desktop through; see `fs_frost_erase`.
@fragment
fn fs_glass_erase(in: VOut) -> @location(0) vec4<f32> {
    let f = field(in.local);
    let cov = coverage(f.d);
    let a = cov + drop_shadow(in, f).a * (1.0 - cov);
    return vec4<f32>(0.0, 0.0, 0.0, a * clip_mask(in));
}

@fragment
fn fs_glass_add(in: VOut) -> @location(0) vec4<f32> {
    let f = field(in.local);
    let cov = coverage(f.d);
    let out = shade(in, f) * cov + drop_shadow(in, f) * (1.0 - cov);
    return out * clip_mask(in);
}
