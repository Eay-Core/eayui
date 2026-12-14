//! Procedural RGBA8 GPU demo photographs, LQIP placeholder texture, bundled asset
//! registration, and a pure-Rust spec-compliant PNG encoder for `Image::memory(&bytes)`.

use std::sync::OnceLock;

use eayui_components::image_id_for_key;
use eayui_core::{ImageId, UiArena};

/// Bundled asset key registered for the `Image::asset(...)` live demonstration.
pub const DEMO_ASSET_KEY: &str = "assets/photos/alpine-dusk.png";
/// Remote URL for the `Image::network(...)` live demonstration.
pub const DEMO_NET_URL: &str = "https://cdn.eayui.dev/media/neon-grid.webp";
/// Remote URL for the `Image::cached_network(...)` live demonstration.
pub const DEMO_CACHED_URL: &str = "https://cdn.eayui.dev/media/emerald-valley.jpg";
/// Low-resolution blurred placeholder texture ID for LQIP / `FadeInImage` demos.
pub const LQIP_PHOTO_ID: ImageId = ImageId(0xE0FF);

/// Metadata for a procedural RGBA8 demo photograph registered in [`eayui_core::ImageRegistry`].
#[derive(Debug, Clone, Copy)]
pub struct DemoPhotoSpec {
    /// GPU texture handle ID.
    pub id: ImageId,
    /// Display filename for toolbar and tooltips.
    pub filename: &'static str,
    /// Short caption title.
    pub title: &'static str,
    /// Technical dimensions and format label.
    pub meta: &'static str,
    /// Crisp corner badge tag.
    pub badge: &'static str,
    /// Simulated CDN URL used in cached network demos.
    pub cdn_url: &'static str,
}

/// Four procedural GPU photographs available across the Image preview, cache, and gallery.
pub const DEMO_PHOTOS: [DemoPhotoSpec; 4] = [
    DemoPhotoSpec {
        id: ImageId(0xE001),
        filename: "alpine-dusk.png",
        title: "Alpine Ridge at Dusk",
        meta: "3840 × 2160 · PNG · sRGB",
        badge: "4K",
        cdn_url: "https://cdn.eayui.dev/media/alpine-dusk.png",
    },
    DemoPhotoSpec {
        id: ImageId(0xE002),
        filename: "neon-grid.webp",
        title: "Horizon Perspective Grid",
        meta: "2560 × 1440 · WebP · HDR",
        badge: "WebP",
        cdn_url: "https://cdn.eayui.dev/media/neon-grid.webp",
    },
    DemoPhotoSpec {
        id: ImageId(0xE003),
        filename: "emerald-valley.jpg",
        title: "Emerald Valley Mist",
        meta: "4096 × 2730 · RAW · 16-bit",
        badge: "RAW",
        cdn_url: "https://cdn.eayui.dev/media/emerald-valley.jpg",
    },
    DemoPhotoSpec {
        id: ImageId(0xE004),
        filename: "studio-warmth.png",
        title: "Amber Studio Rings",
        meta: "2048 × 2048 · PNG · 1:1",
        badge: "1:1",
        cdn_url: "https://cdn.eayui.dev/media/studio-warmth.png",
    },
];

/// Registers all 4 demo textures, the LQIP placeholder, bundled asset, and network demo textures lazily.
pub fn ensure_demo_photos(arena: &mut UiArena) {
    let w = 240u32;
    let h = 150u32;
    arena
        .images
        .ensure_with(DEMO_PHOTOS[0].id, || gen_alpine_dusk(w, h));
    arena
        .images
        .ensure_with(DEMO_PHOTOS[1].id, || gen_neon_grid(w, h));
    arena
        .images
        .ensure_with(DEMO_PHOTOS[2].id, || gen_emerald_valley(w, h));
    arena
        .images
        .ensure_with(DEMO_PHOTOS[3].id, || gen_studio_warmth(180, 180));
    arena
        .images
        .ensure_with(LQIP_PHOTO_ID, || gen_alpine_dusk(16, 10));
    arena
        .images
        .ensure_with(image_id_for_key("asset", DEMO_ASSET_KEY), || {
            gen_alpine_dusk(w, h)
        });
    arena
        .images
        .ensure_with(image_id_for_key("net", DEMO_NET_URL), || {
            gen_neon_grid(w, h)
        });
    arena
        .images
        .ensure_with(image_id_for_key("cache", DEMO_CACHED_URL), || {
            gen_emerald_valley(w, h)
        });
}

/// Generates raw RGBA8 pixels for photo `idx` (`0..4`) for inserting into `ImageCache`.
pub fn generate_photo_rgba(idx: usize) -> (u32, u32, Vec<u8>) {
    match idx % 4 {
        0 => gen_alpine_dusk(240, 150),
        1 => gen_neon_grid(240, 150),
        2 => gen_emerald_valley(240, 150),
        _ => gen_studio_warmth(180, 180),
    }
}

/// Returns a real spec-compliant PNG byte slice decoded lazily by `Image::memory(&bytes)`.
pub fn demo_memory_png_bytes() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let (w, h, px) = gen_studio_warmth(48, 32);
        encode_uncompressed_png(w, h, &px)
    })
}

fn gen_alpine_dusk(w: u32, h: u32) -> (u32, u32, Vec<u8>) {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let sun_dx = u - 0.72;
            let sun_dy = (v - 0.30) * (h as f32 / w as f32);
            let sun_d = (sun_dx * sun_dx + sun_dy * sun_dy).sqrt();
            let glow = (1.0 - (sun_d * 3.2).min(1.0)).powf(2.0);
            let ridge1 = 0.56 + 0.11 * (u * 7.5 + 0.6).sin() + 0.05 * (u * 19.0).cos();
            let ridge2 = 0.72 + 0.08 * (u * 5.2 + 2.1).sin() + 0.03 * (u * 15.0).cos();
            let (r, g, b) = if v > ridge2 {
                (
                    16.0 + 18.0 * (1.0 - v),
                    22.0 + 20.0 * (1.0 - v),
                    42.0 + 25.0 * (1.0 - v),
                )
            } else if v > ridge1 {
                (
                    38.0 + 36.0 * glow,
                    36.0 + 28.0 * glow,
                    72.0 + 26.0 * (1.0 - v),
                )
            } else {
                (
                    26.0 + 170.0 * v.powf(1.3) + 70.0 * glow,
                    34.0 + 92.0 * v.powf(1.5) + 65.0 * glow,
                    88.0 + 55.0 * (1.0 - v) + 40.0 * glow,
                )
            };
            px.extend_from_slice(&[
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    (w, h, px)
}

fn gen_neon_grid(w: u32, h: u32) -> (u32, u32, Vec<u8>) {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let gx = ((u * 12.0).fract() - 0.5).abs();
            let gy = ((v * 8.0).fract() - 0.5).abs();
            let line = if gx < 0.035 || gy < 0.045 { 1.0 } else { 0.0 };
            let orb =
                (1.0 - (((u - 0.5).powi(2) + (v - 0.45).powi(2)).sqrt() * 2.1).min(1.0)).powf(1.8);
            let r = 14.0 + 70.0 * orb + 52.0 * line * (1.0 - v * 0.4) + 38.0 * u;
            let g = 18.0 + 145.0 * orb + 175.0 * line * (0.4 + 0.6 * v);
            let b = 36.0 + 210.0 * orb + 225.0 * line;
            px.extend_from_slice(&[
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    (w, h, px)
}

fn gen_emerald_valley(w: u32, h: u32) -> (u32, u32, Vec<u8>) {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / h as f32;
        for x in 0..w {
            let u = x as f32 / w as f32;
            let wave1 = 0.46 + 0.09 * (u * 6.0).sin() + 0.04 * (u * 14.0).cos();
            let wave2 = 0.68 + 0.07 * (u * 8.0 + 1.4).sin();
            let mist = (1.0 - ((v - 0.52).abs() * 4.5).min(1.0)).powf(1.5);
            let (r, g, b) = if v > wave2 {
                (10.0, 48.0 + 26.0 * (1.0 - v), 42.0 + 22.0 * (1.0 - v))
            } else if v > wave1 {
                (20.0 + 55.0 * mist, 96.0 + 62.0 * mist, 80.0 + 56.0 * mist)
            } else {
                (
                    165.0 + 55.0 * v + 25.0 * mist,
                    218.0 + 26.0 * (1.0 - v),
                    206.0 + 34.0 * (1.0 - v),
                )
            };
            px.extend_from_slice(&[
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    (w, h, px)
}

fn gen_studio_warmth(w: u32, h: u32) -> (u32, u32, Vec<u8>) {
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = (y as f32 / h as f32) * 2.0 - 1.0;
        for x in 0..w {
            let u = (x as f32 / w as f32) * 2.0 - 1.0;
            let dist = (u * u + v * v).sqrt();
            let rings = ((dist * 11.0).sin() * 0.5 + 0.5).powf(2.0);
            let glow = (1.0 - (dist * 0.85).min(1.0)).powf(1.5);
            let r = 34.0 + 198.0 * glow + 42.0 * rings;
            let g = 20.0 + 118.0 * glow + 34.0 * rings * (1.0 - dist.min(1.0));
            let b = 28.0 + 48.0 * (1.0 - glow) + 28.0 * rings;
            px.extend_from_slice(&[
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    (w, h, px)
}

/// Minimal pure-Rust RGBA8 stored-DEFLATE PNG encoder (zero extra dependencies).
fn encode_uncompressed_png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = (w as usize) * 4;
    let mut raw = Vec::with_capacity((row_bytes + 1) * (h as usize));
    for y in 0..(h as usize) {
        raw.push(0); // filter type None
        raw.extend_from_slice(&rgba[y * row_bytes..(y + 1) * row_bytes]);
    }
    // zlib stream using uncompressed DEFLATE blocks (max 65535 bytes per block)
    let mut zlib = Vec::with_capacity(raw.len() + 32);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut offset = 0;
    while offset < raw.len() {
        let end = (offset + 65_535).min(raw.len());
        let chunk = &raw[offset..end];
        let is_final = u8::from(end == raw.len());
        let len = chunk.len() as u16;
        zlib.push(is_final);
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(chunk);
        offset = end;
    }
    let adler = adler32(&raw);
    zlib.extend_from_slice(&adler.to_be_bytes());

    let mut out = Vec::with_capacity(zlib.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &zlib);
    write_png_chunk(&mut out, b"IEND", &[]);
    out
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = 0xffff_ffffu32;
    for &b in kind.iter().chain(data.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    (s2 << 16) | s1
}
