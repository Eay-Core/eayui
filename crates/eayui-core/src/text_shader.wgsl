struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

@group(1) @binding(0)
var atlas_tex: texture_2d<f32>;

@group(1) @binding(1)
var atlas_sampler: sampler;

@group(1) @binding(2)
var colour_tex: texture_2d<f32>;

struct GlyphInput {
    @location(0) rect: vec4<f32>,       // physical x, y, w, h
    @location(1) uv_rect: vec4<f32>,    // u_min, v_min, u_max, v_max
    @location(2) color: vec4<f32>,      // r, g, b, a
    @location(3) transform: vec4<f32>,  // logical [pivot_x, pivot_y, scale, rotate_rad]
    @location(4) clip_rect: vec4<f32>,  // logical rounded clip [x, y, w, h]
    @location(5) clip_radii: vec4<f32>, // logical [tl, tr, br, bl]
    @location(6) color_glyph: f32,      // 1.0 = colour atlas (emoji), 0.0 = monochrome
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world_meta: vec4<f32>, // (pixel_pos.xy, scale, color_glyph)
    @location(3) clip_rect: vec4<f32>,
    @location(4) clip_radii: vec4<f32>,
};

fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(vec2<f32>(r.x, r.w), vec2<f32>(r.y, r.z), p.x > 0.0);
    let corner_r = select(rx.x, rx.y, p.y > 0.0);
    let cr = min(corner_r, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(cr, cr);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - cr;
}

@vertex
fn vs_main(@builtin(vertex_index) vid: u32, inst: GlyphInput) -> VertexOutput {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );

    let corner = quad[vid];
    let scale = globals.scale_factor;
    var pixel_pos = inst.rect.xy + corner * inst.rect.zw;

    let x_scale = inst.transform.z;
    let x_rot = inst.transform.w;
    if (abs(x_scale - 1.0) > 0.0001 || abs(x_rot) > 0.0001) {
        let pivot = inst.transform.xy * scale;
        let d = (pixel_pos - pivot) * x_scale;
        let c = cos(x_rot);
        let s = sin(x_rot);
        pixel_pos = pivot + vec2<f32>(d.x * c - d.y * s, d.x * s + d.y * c);
    }

    let ndc = vec2<f32>(
        (pixel_pos.x / globals.viewport_size.x) * 2.0 - 1.0,
        1.0 - (pixel_pos.y / globals.viewport_size.y) * 2.0
    );

    var out: VertexOutput;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.uv = mix(inst.uv_rect.xy, inst.uv_rect.zw, corner);
    out.color = inst.color;
    out.world_meta = vec4<f32>(pixel_pos, scale, inst.color_glyph);
    out.clip_rect = inst.clip_rect;
    out.clip_radii = inst.clip_radii;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Both atlases are sampled unconditionally (uniform control flow); the per-glyph flag
    // only selects which result is used.
    let mono = textureSample(atlas_tex, atlas_sampler, in.uv).r;
    let colour = textureSample(colour_tex, atlas_sampler, in.uv);
    let is_colour = in.world_meta.w > 0.5;
    let coverage = select(mono, colour.a, is_colour);
    let rgb = select(in.color.rgb, colour.rgb, is_colour);
    var clip_a = 1.0;
    if (in.clip_rect.z > 0.0 && in.clip_rect.w > 0.0) {
        let scale = in.world_meta.z;
        let phys = in.clip_rect * scale;
        let half_c = phys.zw * 0.5;
        let center = phys.xy + half_c;
        let d = sd_rounded_box_4(in.world_meta.xy - center, half_c, in.clip_radii * scale);
        clip_a = 1.0 - smoothstep(-0.75, 0.75, d);
    }
    let alpha = in.color.a * coverage * clip_a;
    if (alpha <= 0.001) {
        discard;
    }
    return vec4<f32>(rgb, alpha);
}
