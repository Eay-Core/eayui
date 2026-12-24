//! Painted pages behind the glass: skies and abstract colour, drawn once in Rust and kept as
//! textures. A picture is light on black, stored as pigment with the light as alpha, so the
//! same texture glows on a dark page and tints a light one.

use eayui_core::{ImageId, UiArena};

type Rgb = [f32; 3];

/// Pictures this file paints, in picker order.
pub(crate) const ART: usize = 6;
const ART_ID: u64 = 0xB6_0000;
const PAGE: (u32, u32) = (1280, 800);
const SWATCH: (u32, u32) = (128, 48);

/// Texture of picture `kind`, painted on first use.
pub(crate) fn picture(arena: &mut UiArena, kind: usize, swatch: bool) -> ImageId {
    let id = ImageId(ART_ID + kind as u64 * 2 + u64::from(swatch));
    let (w, h) = if swatch { SWATCH } else { PAGE };
    arena
        .images
        .ensure_with(id, || (w, h, paint(kind, w as usize, h as usize)));
    id
}

fn paint(kind: usize, w: usize, h: usize) -> Vec<u8> {
    let art: fn(f32, f32) -> Rgb = match kind {
        0 => nebula,
        1 => planet,
        2 => aurora,
        3 => ink,
        4 => prism,
        _ => dunes,
    };
    // Soft shapes need half the points; only the stars are drawn at full size.
    let (cw, ch) = (w / 2 + 1, h / 2 + 1);
    let mut coarse = Vec::with_capacity(cw * ch);
    for y in 0..ch {
        for x in 0..cw {
            let (u, v) = (x as f32 * 2.0 / w as f32, y as f32 * 2.0 / h as f32);
            coarse.push(art(u, v));
        }
    }
    let mut light = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (i, j) = (x / 2, y / 2);
            let at = |i: usize, j: usize| coarse[j * cw + i];
            let (fx, fy) = ((x % 2) as f32 * 0.5, (y % 2) as f32 * 0.5);
            let top = mix(at(i, j), at(i + 1, j), fx);
            let low = mix(at(i, j + 1), at(i + 1, j + 1), fx);
            light.push(mix(top, low, fy));
        }
    }
    if kind < 3 && w > 400 {
        stars(&mut light, w, h, [620, 420, 260][kind]);
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for (n, c) in light.iter().enumerate() {
        // A little noise hides the steps in long dark gradients.
        let grain = (hash(n as i32, 7, 3) - 0.5) / 255.0;
        let a = c[0].max(c[1]).max(c[2]).clamp(0.0, 1.0);
        let k = if a > 0.001 { 1.0 / a } else { 0.0 };
        out.extend(c.map(|v| ((v * k).clamp(0.0, 1.0) * 255.0) as u8));
        out.push(((a + grain).clamp(0.0, 1.0) * 255.0) as u8);
    }
    out
}

/// `count` stars, a few of them large and soft, where the picture is dark enough.
fn stars(light: &mut [Rgb], w: usize, h: usize, count: i32) {
    for n in 0..count {
        let r = |k| hash(n, k, 11);
        let (cx, cy) = (r(1) * w as f32, r(2) * h as f32);
        let behind = light[cy as usize * w + cx as usize];
        // The night side of the planet is darker than any sky.
        if behind[0] > 0.45 || behind[2] < 0.03 {
            continue;
        }
        let bright = r(3).powi(5);
        let size = 0.7 + bright * 2.6;
        let tint = mix([0.75, 0.85, 1.0], [1.0, 0.88, 0.75], r(4));
        let reach = (size * 3.0).ceil() as i32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / size;
                let glow = (-d * d * 1.6).exp() * (0.35 + 0.65 * bright);
                add(&mut light[y as usize * w + x as usize], tint, glow);
            }
        }
    }
}

// ── Pictures: `u` and `v` run from 0 to 1 over the page ─────────────────────

fn nebula(u: f32, v: f32) -> Rgb {
    let (x, y) = (u * 1.6, v);
    let wx = fbm(x * 2.0 + 3.1, y * 2.0, 4) - 0.5;
    let wy = fbm(x * 2.0 - 7.7, y * 2.0 + 5.2, 4) - 0.5;
    let gas = fbm(x * 2.2 + wx * 2.4, y * 2.2 + wy * 2.4, 5);
    let dust = fbm(x * 4.0 - wy * 3.0 + 20.0, y * 4.0 + wx * 3.0, 5);
    // The cloud runs from the lower left to the upper right.
    let band = (-((y - 0.95 + x * 0.58 + wx * 0.7) * 2.1).powi(2)).exp();
    let hue = smooth(0.32, 0.68, fbm(x * 1.4 + 9.0, y * 1.4 + wx, 3));
    let far = mix([0.10, 0.22, 0.75], [0.62, 0.12, 0.70], hue);
    let near = mix([0.10, 0.72, 0.85], [1.0, 0.36, 0.42], hue);
    let g = smooth(0.34, 0.78, gas) * (0.25 + band);
    let mut c = scale(far, 0.10 + g * 0.95);
    add(&mut c, near, (g * smooth(0.5, 0.8, gas)).powi(2) * 0.9);
    scale(c, 1.0 - 0.75 * smooth(0.5, 0.72, dust) * band)
}

fn planet(u: f32, v: f32) -> Rgb {
    let (x, y) = (u * 1.6, v);
    let mist = smooth(0.45, 0.9, fbm(x * 1.8, y * 1.8 + 4.0, 4));
    let mut c = scale([0.16, 0.14, 0.55], 0.12 + mist * 0.55);
    let (dx, dy, r) = (x - 1.12, y - 0.62, 0.27);
    let d = (dx * dx + dy * dy).sqrt() / r;
    // Air around the lit side.
    let sun = ((-dx - dy) / (d * r * 1.414).max(0.001)).clamp(-1.0, 1.0);
    let halo = (-(d - 1.0).max(0.0) * 9.0).exp() * smooth(-0.4, 1.0, sun);
    if d >= 1.0 {
        add(&mut c, [0.30, 0.55, 1.0], halo * 0.55);
    } else {
        let nz = (1.0 - d * d).sqrt();
        let (nx, ny) = (dx / r, dy / r);
        let lit = (-0.62 * nx - 0.55 * ny + 0.56 * nz).max(0.0);
        let tilt = ny * 0.95 + nx * 0.28;
        let swirl = fbm(nx * 2.5 + 2.0, tilt * 9.0, 4) - 0.5;
        let bands = 0.5 + 0.5 * (tilt * 13.0 + swirl * 5.0).sin();
        let body = mix([0.96, 0.42, 0.36], [1.0, 0.80, 0.52], bands);
        let body = mix(body, [0.55, 0.24, 0.72], smooth(0.1, 0.9, tilt));
        c = scale(body, 0.02 + lit * 0.96);
        add(&mut c, [0.35, 0.6, 1.0], (d * d).powi(6) * lit * 0.5);
    }
    // Its ring: behind the planet above the middle, in front below it.
    let (rx, ry) = (dx * 0.94 + dy * -0.34, (dx * 0.34 + dy * 0.94) * 4.2);
    let ring = (rx * rx + ry * ry).sqrt() / r;
    if (1.25..2.05).contains(&ring) && (d >= 1.0 || ry > 0.0) {
        let grooves = 0.45 + 0.55 * noise(ring * 34.0, 1.0);
        let edge = smooth(1.25, 1.32, ring) * (1.0 - smooth(1.92, 2.05, ring));
        c = mix(c, scale([0.98, 0.78, 0.66], 0.75), grooves * edge * 0.8);
    }
    c
}

fn aurora(u: f32, v: f32) -> Rgb {
    let x = u * 1.6;
    let mut c = mix([0.02, 0.05, 0.16], [0.03, 0.16, 0.22], v);
    for (n, (base, tall, near, far)) in [
        (0.40, 0.42, [0.10, 0.95, 0.58], [0.45, 0.20, 0.95]),
        (0.62, 0.55, [0.15, 0.90, 0.80], [0.90, 0.22, 0.72]),
        (0.86, 0.50, [0.30, 0.98, 0.45], [0.15, 0.40, 0.98]),
    ]
    .into_iter()
    .enumerate()
    {
        let k = n as f32 * 13.7;
        let foot = base + (fbm(x * 1.5 + k, k, 3) - 0.5) * 0.55;
        let rise = (foot - v) / tall;
        if rise < -0.12 {
            continue;
        }
        let body = if rise < 0.0 {
            1.0 + rise / 0.12
        } else {
            (-rise * 2.6).exp()
        };
        let folds = 0.35 + 0.65 * noise(x * 26.0 + (v * 3.0 + k).sin() * 1.2, k);
        let reach = smooth(0.25, 0.65, fbm(x * 1.1 + k * 2.0, 3.0, 3));
        let hue = mix(near, far, smooth(0.05, 0.75, rise));
        add(&mut c, hue, body.max(0.0).powf(1.2) * folds * reach * 0.85);
    }
    c
}

fn ink(u: f32, v: f32) -> Rgb {
    let (x, y) = (u * 1.6, v);
    let ax = fbm(x * 1.1 + 1.0, y * 1.1, 3);
    let ay = fbm(x * 1.1 + 8.0, y * 1.1 + 2.8, 3);
    let bx = fbm(x + ax * 2.2, y + ay * 2.2, 2);
    let flow = fbm(x * 0.8 + bx * 2.6, y * 0.8 + ax * 2.4, 3);
    const INKS: [Rgb; 6] = [
        [0.10, 0.10, 0.50],
        [0.05, 0.50, 0.85],
        [0.08, 0.78, 0.66],
        [1.00, 0.62, 0.20],
        [0.98, 0.22, 0.42],
        [0.50, 0.12, 0.72],
    ];
    let at = smooth(0.22, 0.78, flow) * 1.7 + bx * 0.9;
    let at = at.fract() * INKS.len() as f32;
    let i = at as usize % INKS.len();
    let c = mix(
        INKS[i],
        INKS[(i + 1) % INKS.len()],
        smooth(0.0, 1.0, at.fract()),
    );
    // Veins where two inks meet.
    let vein = ((flow * 46.0).sin() * 0.5 + 0.5).powi(6);
    scale(c, 0.62 + 0.38 * ay + vein * 0.12)
}

fn prism(u: f32, v: f32) -> Rgb {
    let (x, y) = (u * 1.6, v);
    let height = |x: f32, y: f32| {
        let bend = (y * 2.6 + x * 0.8).sin() * 0.35 + (noise(x * 1.7, y * 1.7) - 0.5) * 0.8;
        let s = x * 0.9 + y * 0.75 + bend;
        (s * 9.5).sin() * 0.5 + (s * 4.3 + 1.7).sin() * 0.5
    };
    let here = height(x, y);
    let (gx, gy) = (
        (height(x + 0.004, y) - here) / 0.004,
        (height(x, y + 0.004) - here) / 0.004,
    );
    let len = (gx * gx + gy * gy + 40.0).sqrt();
    let lit = ((-gx * 0.6 - gy * 0.45 + 4.6) / len).clamp(0.0, 1.0);
    let shine = lit.powi(14);
    let hue = u * 0.50 + v * 0.30 + here * 0.14 + 0.55;
    let wave = |k: f32| 0.5 + 0.5 * (std::f32::consts::TAU * (hue + k)).cos();
    let c = [wave(0.02), wave(0.34) * 0.72, wave(0.66)];
    let mut c = scale(c, 0.30 + lit * 0.85);
    add(&mut c, [1.0, 0.92, 0.96], shine * 0.35);
    c
}

fn dunes(u: f32, v: f32) -> Rgb {
    let x = u * 1.6;
    let mut c = mix([0.16, 0.10, 0.42], [0.98, 0.42, 0.40], smooth(0.0, 0.62, v));
    let sun = ((x - 1.05).powi(2) + (v - 0.40).powi(2)).sqrt();
    add(&mut c, [1.0, 0.55, 0.25], (-sun * 4.5).exp() * 0.8);
    c = mix(c, [1.0, 0.90, 0.68], 1.0 - smooth(0.112, 0.118, sun));
    for (n, (top, front)) in [
        (0.54, [0.72, 0.26, 0.48]),
        (0.64, [0.48, 0.17, 0.46]),
        (0.75, [0.27, 0.11, 0.40]),
        (0.87, [0.11, 0.07, 0.27]),
    ]
    .into_iter()
    .enumerate()
    {
        let k = n as f32 * 5.3;
        let ridge = top + (noise(x * 2.1 + k, k) - 0.5) * 0.20 + (noise(x * 0.8, k) - 0.5) * 0.12;
        let depth = v - ridge;
        // Light along the ridge, falling off down the slope.
        let shade = scale(front, 0.8 + 0.75 * (-depth.max(0.0) * 16.0).exp());
        c = mix(c, shade, smooth(-0.002, 0.002, depth));
    }
    c
}

// ── Helpers ─────────────────────────────────────────────────────────────────

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn scale(c: Rgb, k: f32) -> Rgb {
    c.map(|v| v * k)
}

fn add(c: &mut Rgb, light: Rgb, k: f32) {
    for (v, l) in c.iter_mut().zip(light) {
        *v += l * k;
    }
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: i32, y: i32, seed: i32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393))
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_274_126_177)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFF_FFFF) as f32 / 16_777_216.0
}

fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(0.0, 1.0, x - ix), smooth(0.0, 1.0, y - iy));
    let at = |dx: i32, dy: i32| hash(ix as i32 + dx, iy as i32 + dy, 1);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (low - top) * fy
}

/// Noise in `octaves` layers, between 0 and 1.
fn fbm(mut x: f32, mut y: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut all) = (0.0, 0.5, 0.0);
    for _ in 0..octaves {
        sum += noise(x, y) * amp;
        all += amp;
        amp *= 0.5;
        // Turned a little each time, so the grid does not show.
        (x, y) = (x * 1.6 - y * 1.2 + 3.7, x * 1.2 + y * 1.6 + 1.3);
    }
    sum / all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_colour_and_differs_from_the_others() {
        let all: Vec<Vec<u8>> = (0..ART).map(|k| paint(k, 128, 48)).collect();
        for (k, px) in all.iter().enumerate() {
            assert_eq!(px.len(), 128 * 48 * 4);
            let vivid = px.chunks(4).filter(|p| {
                let (hi, lo) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
                p[3] > 40 && hi - lo > 60
            });
            assert!(vivid.count() > 128 * 48 / 10, "picture {k}");
            assert!(all[..k].iter().all(|other| other != px), "picture {k}");
        }
    }
}
