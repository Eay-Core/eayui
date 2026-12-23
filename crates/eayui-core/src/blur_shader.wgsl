// Backdrop blur. The scene behind a frosted surface is scaled down in halving
// steps (`fs_down`), blurred at that size with a Gaussian whose taps sit one
// texel apart (`fs_gauss`, run once across and once down), and drawn back
// through the surface's rounded outline (`fs_frost`). Working small keeps the
// taps dense at any radius, so sharp content never shows up as repeated
// copies, and it touches far fewer pixels than blurring at full size.
//
// Only textureSampleLevel is used inside loops, so the module is WebGPU-safe.

struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

@group(1) @binding(0)
var src_tex: texture_2d<f32>;

@group(1) @binding(1)
var src_sampler: sampler;

struct BlurParams {
    rect: vec4<f32>,       // logical [x, y, w, h] (fs_frost)
    radii: vec4<f32>,      // logical [tl, tr, br, bl] (fs_frost)
    kernel: vec4<f32>,     // [dir_x, dir_y, sigma in source texels, 0] (fs_gauss)
    source: vec4<f32>,     // source uv per destination pixel [x, y, 0, 0]
    clip_rect: vec4<f32>,  // logical rounded clip [x, y, w, h]
    clip_radii: vec4<f32>, // logical [tl, tr, br, bl]
    transform: vec4<f32>,  // [pivot_x, pivot_y, scale, rotate_rad]
};

@group(2) @binding(0)
var<uniform> blur: BlurParams;

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) screen_uv: vec2<f32>,
    @location(1) loc_half: vec4<f32>,
    @location(2) world_meta: vec4<f32>,
};

fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(vec2<f32>(r.x, r.w), vec2<f32>(r.y, r.z), p.x > 0.0);
    let corner_r = select(rx.x, rx.y, p.y > 0.0);
    let cr = min(corner_r, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(cr, cr);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - cr;
}

fn unit_quad(vid: u32) -> vec2<f32> {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    return quad[vid];
}

// Whole-target quad; the caller's scissor limits the work.
@vertex
fn vs_blit(@builtin(vertex_index) vid: u32) -> VertexOutput {
    let uv = unit_quad(vid);
    var out: VertexOutput;
    out.clip_pos = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.screen_uv = uv;
    out.loc_half = vec4<f32>(0.0);
    out.world_meta = vec4<f32>(0.0);
    return out;
}

@fragment
fn fs_blit(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(src_tex, src_sampler, in.screen_uv);
}

// Halves the source: each output texel is the average of the 2x2 block under it.
@fragment
fn fs_down(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSampleLevel(src_tex, src_sampler, in.clip_pos.xy * blur.source.xy, 0.0);
}

// One direction of a Gaussian. Neighbouring texels are fetched in pairs
// through the bilinear filter, so 13 fetches cover 25 texels (2.5 sigma at
// the largest sigma the caller asks for).
@fragment
fn fs_gauss(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.clip_pos.xy * blur.source.xy;
    let step_uv = blur.kernel.xy * blur.source.xy;
    let sigma = max(blur.kernel.z, 0.05);
    let k = -0.5 / (sigma * sigma);
    var acc = textureSampleLevel(src_tex, src_sampler, uv, 0.0);
    var total = 1.0;
    for (var i = 0; i < 6; i++) {
        let a = f32(2 * i + 1);
        let b = a + 1.0;
        let wa = exp(k * a * a);
        let wb = exp(k * b * b);
        let w = wa + wb;
        let o = (a * wa + b * wb) / max(w, 1e-12);
        acc += (textureSampleLevel(src_tex, src_sampler, uv + step_uv * o, 0.0)
            + textureSampleLevel(src_tex, src_sampler, uv - step_uv * o, 0.0)) * w;
        total += 2.0 * w;
    }
    return acc / total;
}

// The surface's own quad (transformed like the element), one pixel larger
// than the outline so the anti-aliased edge is not cut off.
@vertex
fn vs_frost(@builtin(vertex_index) vid: u32) -> VertexOutput {
    let corner = unit_quad(vid);
    let scale = globals.scale_factor;
    let pad = 1.0;
    let phys_rect = blur.rect * scale;
    let draw_origin = phys_rect.xy - vec2<f32>(pad, pad);
    let draw_size = phys_rect.zw + vec2<f32>(pad * 2.0, pad * 2.0);
    let local_pos = draw_origin + corner * draw_size;
    var pixel_pos = local_pos;

    let xa = blur.transform.x;
    let xb = blur.transform.y;
    let xt = blur.transform.zw * scale;
    pixel_pos = vec2<f32>(
        xa * pixel_pos.x - xb * pixel_pos.y,
        xb * pixel_pos.x + xa * pixel_pos.y
    ) + xt;

    var out: VertexOutput;
    out.clip_pos = vec4<f32>(
        (pixel_pos.x / globals.viewport_size.x) * 2.0 - 1.0,
        1.0 - (pixel_pos.y / globals.viewport_size.y) * 2.0,
        0.0,
        1.0,
    );
    out.screen_uv = vec2<f32>(0.0);
    out.loc_half = vec4<f32>(local_pos - (phys_rect.xy + phys_rect.zw * 0.5), phys_rect.zw * 0.5);
    out.world_meta = vec4<f32>(pixel_pos, scale, 0.0);
    return out;
}

// How much of this pixel the rounded outline and rounded clip cover.
fn frost_mask(in: VertexOutput) -> f32 {
    let scale = in.world_meta.z;
    var mask = 1.0;
    if (blur.clip_rect.z > 0.0 && blur.clip_rect.w > 0.0) {
        let phys = blur.clip_rect * scale;
        let half_c = phys.zw * 0.5;
        let dc = sd_rounded_box_4(in.world_meta.xy - (phys.xy + half_c), half_c, blur.clip_radii * scale);
        mask = 1.0 - smoothstep(-0.75, 0.75, dc);
    }
    let d = sd_rounded_box_4(in.loc_half.xy, in.loc_half.zw, blur.radii * scale);
    return mask * (1.0 - smoothstep(-0.75, 0.75, d));
}

fn frost_color(in: VertexOutput) -> vec4<f32> {
    let px = clamp(in.world_meta.xy, vec2<f32>(0.5), globals.viewport_size - vec2<f32>(0.5));
    return textureSampleLevel(src_tex, src_sampler, px * blur.source.xy, 0.0);
}

// Draws the blurred backdrop through the rounded outline and rounded clip.
@fragment
fn fs_frost(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = frost_color(in);
    let mask = frost_mask(in);
    if (mask <= 0.001) {
        discard;
    }
    return vec4<f32>(color.rgb, mask);
}

// A canvas that lets the desktop through needs the same mix on alpha too, which one draw cannot
// blend: first take `mask` of the scene away, then add `mask` of the blurred (premultiplied) one.
@fragment
fn fs_frost_erase(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, frost_mask(in));
}

@fragment
fn fs_frost_add(in: VertexOutput) -> @location(0) vec4<f32> {
    return frost_color(in) * frost_mask(in);
}
