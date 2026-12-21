//! Cached CPU anti-aliased rasterisation of arbitrary [`VectorPath`] runs via `tiny-skia`,
//! uploading results into [`ImageRegistry`](super::super::ImageRegistry) as straight-alpha RGBA8.

use super::super::{ImageFit, ImageId, ImageRegistry, NodeId, UiArena, div};
use super::vector_path::{FillRule, LineCap, LineJoin, PathVerb, StrokeStyle, VectorPath};
use crate::theme::Rgba;
use std::collections::HashMap;

/// High-bit tag keeping rasterised vector-path [`ImageId`]s disjoint from user image IDs.
const PATH_IMAGE_TAG: u64 = 0xE400_0000_0000_0000;
/// Mask for the 56-bit content hash stored inside the [`ImageId`].
const PATH_HASH_MASK: u64 = 0x00FF_FFFF_FFFF_FFFF;
/// Maximum cached path textures kept in CPU + GPU memory at once.
const MAX_CACHE_ENTRIES: usize = 256;
/// Maximum total cached RGBA8 bytes across all path textures (64 MiB).
const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;
/// Upper dimension guard for a single rasterised texture side in physical pixels.
const MAX_TEXTURE_DIM: u32 = 4096;

/// One vector-path draw operation inside a contiguous [`Canvas`](super::Canvas) path layer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PathDrawOp {
    Fill {
        path: VectorPath,
        color: Rgba,
        rule: FillRule,
    },
    Stroke {
        path: VectorPath,
        stroke: StrokeStyle,
        color: Rgba,
    },
}

#[derive(Debug, Clone, Copy)]
struct CacheEntry {
    id: ImageId,
    bytes: usize,
    last_used: u64,
}

/// Bounded LRU cache mapping hashed vector-path layers to [`ImageRegistry`] textures.
#[derive(Debug, Default)]
pub(crate) struct PathRasterCache {
    entries: HashMap<u64, CacheEntry>,
    total_bytes: usize,
    tick: u64,
    /// Number of cache hits (reused textures without re-rasterising).
    pub(crate) hits: u64,
    /// Number of cache misses (freshly rasterised textures).
    pub(crate) misses: u64,
}

impl PathRasterCache {
    /// Returns the number of cached path layer textures currently resident.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    fn touch(&mut self, key: u64, images: &ImageRegistry) -> Option<ImageId> {
        let entry = self.entries.get_mut(&key)?;
        if !images.contains(entry.id) {
            let removed = self.entries.remove(&key);
            if let Some(r) = removed {
                self.total_bytes = self.total_bytes.saturating_sub(r.bytes);
            }
            return None;
        }
        self.tick = self.tick.wrapping_add(1);
        entry.last_used = self.tick;
        self.hits += 1;
        Some(entry.id)
    }

    fn insert(
        &mut self,
        key: u64,
        w: u32,
        h: u32,
        pixels: Vec<u8>,
        images: &mut ImageRegistry,
    ) -> ImageId {
        let id = ImageId(PATH_IMAGE_TAG | (key & PATH_HASH_MASK));
        let bytes = pixels.len();
        self.tick = self.tick.wrapping_add(1);
        self.misses += 1;

        if let Some(old) = self.entries.remove(&key) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        images.insert(id, w, h, pixels);
        self.entries.insert(
            key,
            CacheEntry {
                id,
                bytes,
                last_used: self.tick,
            },
        );
        self.total_bytes += bytes;
        self.evict_if_needed(images);
        id
    }

    fn evict_if_needed(&mut self, images: &mut ImageRegistry) {
        while self.entries.len() > MAX_CACHE_ENTRIES || self.total_bytes > MAX_CACHE_BYTES {
            let Some((&oldest_key, _)) = self.entries.iter().min_by_key(|(_, e)| e.last_used)
            else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest_key) {
                self.total_bytes = self.total_bytes.saturating_sub(removed.bytes);
                images.remove(removed.id);
            }
        }
    }
}

/// Emits a contiguous run of [`PathDrawOp`]s as a single cached, anti-aliased image child
/// clipped to `(canvas_w, canvas_h)` at `arena.scale_factor`.
pub(crate) fn emit_path_run(
    arena: &mut UiArena,
    ops: &[PathDrawOp],
    canvas_w: f32,
    canvas_h: f32,
) -> Option<NodeId> {
    if ops.is_empty() || canvas_w <= 0.0 || canvas_h <= 0.0 {
        return None;
    }

    let [bx0, by0, bx1, by1] = run_bounds(ops)?;
    let scale = arena.scale_factor.clamp(0.5, 4.0);
    // Quantize scale to 1/64 so identical display scales share cache keys.
    let q_scale = (scale * 64.0).round().max(32.0) / 64.0;

    // Clamp logical bounds to the canvas and snap to physical pixel edges for 1:1 texel mapping.
    let cx0 = bx0.max(0.0);
    let cy0 = by0.max(0.0);
    let cx1 = bx1.min(canvas_w);
    let cy1 = by1.min(canvas_h);
    if cx1 <= cx0 || cy1 <= cy0 {
        return None;
    }

    let px0 = (cx0 * q_scale).floor();
    let py0 = (cy0 * q_scale).floor();
    let px1 = (cx1 * q_scale).ceil();
    let py1 = (cy1 * q_scale).ceil();
    let phys_w = ((px1 - px0) as u32).clamp(1, MAX_TEXTURE_DIM);
    let phys_h = ((py1 - py0) as u32).clamp(1, MAX_TEXTURE_DIM);

    let ox = px0 / q_scale;
    let oy = py0 / q_scale;
    let lw = phys_w as f32 / q_scale;
    let lh = phys_h as f32 / q_scale;

    let key = hash_path_run(ops, q_scale, ox, oy, phys_w, phys_h);
    let image_id = if let Some(id) = arena.path_cache.touch(key, &arena.images) {
        id
    } else {
        let pixels = rasterise_ops(ops, ox, oy, q_scale, phys_w, phys_h)?;
        arena
            .path_cache
            .insert(key, phys_w, phys_h, pixels, &mut arena.images)
    };

    Some(
        div()
            .absolute()
            .inset(Some(oy), None, None, Some(ox))
            .w(lw)
            .h(lh)
            .bg_image(image_id, ImageFit::Fill)
            .build(arena),
    )
}

fn run_bounds(ops: &[PathDrawOp]) -> Option<[f32; 4]> {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for op in ops {
        let (path, pad) = match op {
            PathDrawOp::Fill { path, .. } => (path, 2.0),
            PathDrawOp::Stroke { path, stroke, .. } => (path, stroke.bounds_pad()),
        };
        if let Some([x0, y0, x1, y1]) = path.bounds() {
            min_x = min_x.min(x0 - pad);
            min_y = min_y.min(y0 - pad);
            max_x = max_x.max(x1 + pad);
            max_y = max_y.max(y1 + pad);
        }
    }
    (min_x < max_x && min_y < max_y).then_some([min_x, min_y, max_x, max_y])
}

fn rasterise_ops(
    ops: &[PathDrawOp],
    ox: f32,
    oy: f32,
    scale: f32,
    phys_w: u32,
    phys_h: u32,
) -> Option<Vec<u8>> {
    let mut pixmap = tiny_skia::Pixmap::new(phys_w, phys_h)?;
    let xform = tiny_skia::Transform::from_translate(-ox, -oy).post_scale(scale, scale);

    for op in ops {
        match op {
            PathDrawOp::Fill { path, color, rule } => {
                let Some(sk_path) = to_skia_path(path) else {
                    continue;
                };
                let mut paint = tiny_skia::Paint::default();
                paint.set_color_rgba8(
                    to_u8(color.r),
                    to_u8(color.g),
                    to_u8(color.b),
                    to_u8(color.a),
                );
                paint.anti_alias = true;
                let sk_rule = match rule {
                    FillRule::NonZero => tiny_skia::FillRule::Winding,
                    FillRule::EvenOdd => tiny_skia::FillRule::EvenOdd,
                };
                pixmap.fill_path(&sk_path, &paint, sk_rule, xform, None);
            }
            PathDrawOp::Stroke {
                path,
                stroke,
                color,
            } => {
                if stroke.width <= 0.0 {
                    continue;
                }
                let Some(sk_path) = to_skia_path(path) else {
                    continue;
                };
                let mut paint = tiny_skia::Paint::default();
                paint.set_color_rgba8(
                    to_u8(color.r),
                    to_u8(color.g),
                    to_u8(color.b),
                    to_u8(color.a),
                );
                paint.anti_alias = true;
                let sk_stroke = tiny_skia::Stroke {
                    width: stroke.width,
                    miter_limit: stroke.miter_limit,
                    line_cap: match stroke.cap {
                        LineCap::Butt => tiny_skia::LineCap::Butt,
                        LineCap::Round => tiny_skia::LineCap::Round,
                        LineCap::Square => tiny_skia::LineCap::Square,
                    },
                    line_join: match stroke.join {
                        LineJoin::Miter => tiny_skia::LineJoin::Miter,
                        LineJoin::Round => tiny_skia::LineJoin::Round,
                        LineJoin::Bevel => tiny_skia::LineJoin::Bevel,
                    },
                    dash: (!stroke.dash.is_empty())
                        .then(|| {
                            tiny_skia::StrokeDash::new(stroke.dash.clone(), stroke.dash_offset)
                        })
                        .flatten(),
                };
                pixmap.stroke_path(&sk_path, &paint, &sk_stroke, xform, None);
            }
        }
    }

    // `tiny-skia` stores premultiplied RGBA8; `image_shader.wgsl` expects straight RGBA8.
    // Demultiply in-place using `pixmap.take()` so opaque/transparent pixels avoid copies.
    let mut bytes = pixmap.take();
    for px in bytes.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let a16 = u16::from(a);
            let half = a16 >> 1;
            px[0] = ((u16::from(px[0]) * 255 + half) / a16).min(255) as u8;
            px[1] = ((u16::from(px[1]) * 255 + half) / a16).min(255) as u8;
            px[2] = ((u16::from(px[2]) * 255 + half) / a16).min(255) as u8;
        }
    }
    Some(bytes)
}

fn to_skia_path(path: &VectorPath) -> Option<tiny_skia::Path> {
    let mut pb = tiny_skia::PathBuilder::new();
    for &verb in &path.verbs {
        match verb {
            PathVerb::MoveTo(x, y) => pb.move_to(x, y),
            PathVerb::LineTo(x, y) => pb.line_to(x, y),
            PathVerb::QuadTo(cx, cy, x, y) => pb.quad_to(cx, cy, x, y),
            PathVerb::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                pb.cubic_to(c1x, c1y, c2x, c2y, x, y);
            }
            PathVerb::Close => pb.close(),
        }
    }
    pb.finish()
}

#[inline]
fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[inline]
fn fnv_mix(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

#[inline]
fn fnv_f32(h: &mut u64, v: f32) {
    let canon = if v == 0.0 { 0.0f32 } else { v };
    fnv_mix(h, &canon.to_bits().to_le_bytes());
}

fn hash_path_run(
    ops: &[PathDrawOp],
    scale: f32,
    ox: f32,
    oy: f32,
    phys_w: u32,
    phys_h: u32,
) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    fnv_f32(&mut h, scale);
    fnv_f32(&mut h, ox);
    fnv_f32(&mut h, oy);
    fnv_mix(&mut h, &phys_w.to_le_bytes());
    fnv_mix(&mut h, &phys_h.to_le_bytes());
    for op in ops {
        match op {
            PathDrawOp::Fill { path, color, rule } => {
                fnv_mix(&mut h, &[1, *rule as u8]);
                hash_color(&mut h, *color);
                hash_verbs(&mut h, &path.verbs);
            }
            PathDrawOp::Stroke {
                path,
                stroke,
                color,
            } => {
                fnv_mix(&mut h, &[2, stroke.cap as u8, stroke.join as u8]);
                fnv_f32(&mut h, stroke.width);
                fnv_f32(&mut h, stroke.miter_limit);
                fnv_f32(&mut h, stroke.dash_offset);
                fnv_mix(&mut h, &(stroke.dash.len() as u32).to_le_bytes());
                for &d in &stroke.dash {
                    fnv_f32(&mut h, d);
                }
                hash_color(&mut h, *color);
                hash_verbs(&mut h, &path.verbs);
            }
        }
    }
    h
}

fn hash_color(h: &mut u64, c: Rgba) {
    fnv_f32(h, c.r);
    fnv_f32(h, c.g);
    fnv_f32(h, c.b);
    fnv_f32(h, c.a);
}

fn hash_verbs(h: &mut u64, verbs: &[PathVerb]) {
    fnv_mix(h, &(verbs.len() as u32).to_le_bytes());
    for &verb in verbs {
        match verb {
            PathVerb::MoveTo(x, y) => {
                fnv_mix(h, &[1]);
                fnv_f32(h, x);
                fnv_f32(h, y);
            }
            PathVerb::LineTo(x, y) => {
                fnv_mix(h, &[2]);
                fnv_f32(h, x);
                fnv_f32(h, y);
            }
            PathVerb::QuadTo(cx, cy, x, y) => {
                fnv_mix(h, &[3]);
                fnv_f32(h, cx);
                fnv_f32(h, cy);
                fnv_f32(h, x);
                fnv_f32(h, y);
            }
            PathVerb::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                fnv_mix(h, &[4]);
                fnv_f32(h, c1x);
                fnv_f32(h, c1y);
                fnv_f32(h, c2x);
                fnv_f32(h, c2y);
                fnv_f32(h, x);
                fnv_f32(h, y);
            }
            PathVerb::Close => fnv_mix(h, &[5]),
        }
    }
}
