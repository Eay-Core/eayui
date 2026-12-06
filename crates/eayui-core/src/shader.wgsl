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
    @location(2) border_color: vec4<f32>, // r, g, b, a
    @location(3) params: vec4<f32>,       // radius, border_width, shadow_blur, 0
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) fill_color: vec4<f32>,
    @location(3) border_color: vec4<f32>,
    @location(4) radius: f32,
    @location(5) border_width: f32,
    @location(6) shadow_blur: f32,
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
    out.radius = inst.params.x * scale;
    out.border_width = inst.params.y * scale;
    out.shadow_blur = inst.params.z * scale;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    if (in.shadow_blur > 0.0) {
        let inner_half = max(in.half_size - vec2<f32>(in.shadow_blur, in.shadow_blur), vec2<f32>(1.0, 1.0));
        let r = min(in.radius, min(inner_half.x, inner_half.y));
        let dist = sd_rounded_box(in.local_pos, inner_half, r);
        let t = clamp(dist / max(in.shadow_blur, 1.0), -1.0, 1.0);
        let soft = exp(-max(t, 0.0) * 3.0) * (1.0 - smoothstep(0.0, 1.0, t));
        let alpha = in.fill_color.a * soft;
        if (alpha <= 0.002) {
            discard;
        }
        return vec4<f32>(in.fill_color.rgb, alpha);
    }

    let r = min(in.radius, min(in.half_size.x, in.half_size.y));
    let dist = sd_rounded_box(in.local_pos, in.half_size, r);

    // Anti-aliased outer edge
    let outer_alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
    if (outer_alpha <= 0.001) {
        discard;
    }

    var color = in.fill_color;
    if (in.border_width > 0.0) {
        let inner_dist = dist + in.border_width;
        let border_mix = smoothstep(-0.75, 0.75, inner_dist);
        color = mix(in.fill_color, in.border_color, border_mix);
    }

    return vec4<f32>(color.rgb, color.a * outer_alpha);
}
