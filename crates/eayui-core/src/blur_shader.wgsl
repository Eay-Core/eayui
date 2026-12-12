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
    rect: vec4<f32>,       // logical [x, y, w, h]
    radii: vec4<f32>,      // logical [tl, tr, br, bl]
    direction: vec4<f32>,  // [dx, dy, blur_radius_px, mask_enabled]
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

@vertex
fn vs_blur(@builtin(vertex_index) vid: u32) -> VertexOutput {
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
    let pad = select(blur.direction.z * scale * 2.0, 0.0, blur.direction.w > 0.5);
    let phys_rect = blur.rect * scale;
    let draw_origin = phys_rect.xy - vec2<f32>(pad, pad);
    let draw_size = phys_rect.zw + vec2<f32>(pad * 2.0, pad * 2.0);
    var pixel_pos = draw_origin + corner * draw_size;

    let x_scale = blur.transform.z;
    let x_rot = blur.transform.w;
    if (abs(x_scale - 1.0) > 0.0001 || abs(x_rot) > 0.0001) {
        let pivot = blur.transform.xy * scale;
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
    out.screen_uv = clamp(pixel_pos / globals.viewport_size, vec2<f32>(0.0), vec2<f32>(1.0));
    let local_p = (draw_origin + corner * draw_size) - (phys_rect.xy + phys_rect.zw * 0.5);
    out.loc_half = vec4<f32>(local_p, phys_rect.zw * 0.5);
    out.world_meta = vec4<f32>(pixel_pos, scale, 0.0);
    return out;
}

@fragment
fn fs_blur(in: VertexOutput) -> @location(0) vec4<f32> {
    let scale = in.world_meta.z;
    let step_uv = (blur.direction.xy * blur.direction.z * scale) / max(globals.viewport_size, vec2<f32>(1.0));
    let w0 = 0.227027;
    let w1 = 0.1945946;
    let w2 = 0.1216216;
    let w3 = 0.054054;
    let w4 = 0.016216;

    var acc = textureSample(src_tex, src_sampler, in.screen_uv) * w0;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv + step_uv * 0.35, vec2<f32>(0.0), vec2<f32>(1.0))) * w1;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv - step_uv * 0.35, vec2<f32>(0.0), vec2<f32>(1.0))) * w1;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv + step_uv * 0.70, vec2<f32>(0.0), vec2<f32>(1.0))) * w2;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv - step_uv * 0.70, vec2<f32>(0.0), vec2<f32>(1.0))) * w2;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv + step_uv * 1.15, vec2<f32>(0.0), vec2<f32>(1.0))) * w3;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv - step_uv * 1.15, vec2<f32>(0.0), vec2<f32>(1.0))) * w3;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv + step_uv * 1.65, vec2<f32>(0.0), vec2<f32>(1.0))) * w4;
    acc += textureSample(src_tex, src_sampler, clamp(in.screen_uv - step_uv * 1.65, vec2<f32>(0.0), vec2<f32>(1.0))) * w4;

    var mask = 1.0;
    if (blur.direction.w > 0.5) {
        if (blur.clip_rect.z > 0.0 && blur.clip_rect.w > 0.0) {
            let phys = blur.clip_rect * scale;
            let half_c = phys.zw * 0.5;
            let dc = sd_rounded_box_4(in.world_meta.xy - (phys.xy + half_c), half_c, blur.clip_radii * scale);
            mask = 1.0 - smoothstep(-0.75, 0.75, dc);
        }
        let d = sd_rounded_box_4(in.loc_half.xy, in.loc_half.zw, blur.radii * scale);
        mask = mask * (1.0 - smoothstep(-0.75, 0.75, d));
    }
    if (mask <= 0.001) {
        discard;
    }

    return vec4<f32>(acc.rgb, mask);
}

@vertex
fn vs_blit(@builtin(vertex_index) vid: u32) -> VertexOutput {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let uv = quad[vid];
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    var out: VertexOutput;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.screen_uv = uv;
    out.loc_half = vec4<f32>(0.0);
    out.world_meta = vec4<f32>(0.0);
    return out;
}

@fragment
fn fs_blit(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(src_tex, src_sampler, in.screen_uv);
}
