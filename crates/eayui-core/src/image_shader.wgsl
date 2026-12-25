struct Globals {
    viewport_size: vec2<f32>,
    scale_factor: f32,
    _pad: f32,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

@group(1) @binding(0)
var img_tex: texture_2d<f32>;

@group(1) @binding(1)
var img_sampler: sampler;

struct ImageInput {
    @location(0) rect: vec4<f32>,       // logical x, y, w, h
    @location(1) uv_rect: vec4<f32>,    // u_min, v_min, u_max, v_max
    @location(2) radii: vec4<f32>,      // logical [tl, tr, br, bl]
    @location(3) tint: vec4<f32>,       // r, g, b, opacity
    @location(4) transform: vec4<f32>,  // logical [pivot_x, pivot_y, scale, rotate_rad]
    @location(5) clip_rect: vec4<f32>,  // logical rounded clip [x, y, w, h]
    @location(6) clip_radii: vec4<f32>, // logical [tl, tr, br, bl]
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) loc_half: vec4<f32>,
    @location(2) world_meta: vec4<f32>,
    @location(3) radii: vec4<f32>,
    @location(4) tint: vec4<f32>,
    @location(5) clip_rect: vec4<f32>,
    @location(6) clip_radii: vec4<f32>,
};

fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(vec2<f32>(r.x, r.w), vec2<f32>(r.y, r.z), p.x > 0.0);
    let corner_r = select(rx.x, rx.y, p.y > 0.0);
    let cr = min(corner_r, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(cr, cr);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - cr;
}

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
fn vs_main(@builtin(vertex_index) vid: u32, inst: ImageInput) -> VertexOutput {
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
    let phys_rect = inst.rect * scale;
    // A turned edge crosses pixels, so its soft half needs room outside of the box.
    let pad = select(0.0, 1.0 / max(length(inst.transform.xy), 0.0001), abs(inst.transform.y) > 0.00001);
    let local = (corner - 0.5) * phys_rect.zw + (corner * 2.0 - 1.0) * pad;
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
    out.uv = mix(inst.uv_rect.xy, inst.uv_rect.zw, local / max(phys_rect.zw, vec2<f32>(0.001)) + 0.5);
    out.loc_half = vec4<f32>(local, phys_rect.zw * 0.5);
    out.world_meta = vec4<f32>(clip_space(pixel_pos, inst.transform.xy, inst.clip_rect, inst.clip_radii, scale), scale, 0.75 / max(length(inst.transform.xy), 0.0001));
    out.radii = inst.radii;
    out.tint = inst.tint;
    out.clip_rect = inst.clip_rect;
    out.clip_radii = select(inst.clip_radii, -1.0 - inst.clip_radii, inst.clip_radii < vec4<f32>(0.0));
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(img_tex, img_sampler, in.uv);
    let scale = in.world_meta.z;
    var clip_a = 1.0;
    if (in.clip_rect.z > 0.0 && in.clip_rect.w > 0.0) {
        let phys = in.clip_rect * scale;
        let half_c = phys.zw * 0.5;
        let d = sd_rounded_box_4(in.world_meta.xy - (phys.xy + half_c), half_c, in.clip_radii * scale);
        clip_a = 1.0 - smoothstep(-0.75, 0.75, d);
    }
    let dist = sd_rounded_box_4(in.loc_half.xy, in.loc_half.zw, in.radii * scale);
    let mask = (1.0 - smoothstep(-in.world_meta.w, in.world_meta.w, dist)) * clip_a;
    let out_a = texel.a * in.tint.a * mask;
    if (out_a <= 0.001) {
        discard;
    }
    return vec4<f32>(texel.rgb * in.tint.rgb, out_a);
}
