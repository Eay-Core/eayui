use super::{BorderRadius, BorderSides, BoxShadow, Gradient, Outline};
use crate::theme::Rgba;
use std::collections::HashMap;
use thiserror::Error;

/// Failure while decoding encoded image bytes into RGBA8.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ImageDecodeError {
    /// `image` crate could not decode the buffer (unsupported or corrupt).
    #[error("image decode failed: {0}")]
    Decode(String),
}

/// Decodes PNG/JPEG (and other `image`-supported) bytes into tightly packed RGBA8.
///
/// Use with [`ImageRegistry::insert`] / [`ImageRegistry::ensure_with`] then
/// [`DecorationImage::new`].
pub fn decode_rgba8(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), ImageDecodeError> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| ImageDecodeError::Decode(e.to_string()))?
        .to_rgba8();
    let w = img.width().max(1);
    let h = img.height().max(1);
    Ok((w, h, img.into_raw()))
}

/// Parses an SVG document from `bytes` and rasterises it into tightly packed straight-alpha RGBA8
/// sized to fit within `target_w` × `target_h` physical pixels while preserving aspect ratio.
///
/// Returns [`ImageDecodeError::Decode`] for malformed or zero-sized SVG data without panicking.
pub fn decode_svg_rgba8(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
) -> Result<(u32, u32, Vec<u8>), ImageDecodeError> {
    let opts = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(bytes, &opts)
        .map_err(|e| ImageDecodeError::Decode(e.to_string()))?;
    let size = tree.size();
    let svg_w = size.width();
    let svg_h = size.height();
    if !svg_w.is_finite() || !svg_h.is_finite() || svg_w <= 0.0 || svg_h <= 0.0 {
        return Err(ImageDecodeError::Decode(
            "SVG has invalid dimensions".into(),
        ));
    }
    let tw = target_w.clamp(1, 4096) as f32;
    let th = target_h.clamp(1, 4096) as f32;
    let scale = (tw / svg_w).min(th / svg_h);
    let out_w = (svg_w * scale).round().clamp(1.0, 4096.0) as u32;
    let out_h = (svg_h * scale).round().clamp(1.0, 4096.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(out_w, out_h)
        .ok_or_else(|| ImageDecodeError::Decode("SVG pixmap allocation failed".into()))?;
    let xform = tiny_skia::Transform::from_scale(out_w as f32 / svg_w, out_h as f32 / svg_h);
    resvg::render(&tree, xform, &mut pixmap.as_mut());

    // `resvg` writes premultiplied RGBA8; demultiply in-place for `image_shader.wgsl`.
    let mut pixels = pixmap.take();
    for px in pixels.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let a16 = u16::from(a);
            let half = a16 >> 1;
            px[0] = ((u16::from(px[0]) * 255 + half) / a16).min(255) as u8;
            px[1] = ((u16::from(px[1]) * 255 + half) / a16).min(255) as u8;
            px[2] = ((u16::from(px[2]) * 255 + half) / a16).min(255) as u8;
        }
    }
    Ok((out_w, out_h, pixels))
}

/// Stable identifier referencing a GPU-uploaded RGBA8 texture in [`ImageRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageId(pub u64);

/// Aspect-ratio sizing behaviour for [`DecorationImage`] (mirrors CSS `object-fit` / Flutter `BoxFit`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ImageFit {
    /// Scales uniformly to fill the entire container, cropping overflow evenly.
    #[default]
    Cover,
    /// Scales uniformly so the entire image fits inside the container without cropping.
    Contain,
    /// Stretches independently in X and Y to fill the exact container bounds.
    Fill,
}

/// CPU-side RGBA8 pixel buffer registered for GPU texture rendering.
#[derive(Debug, Clone)]
pub struct ImageData {
    /// Texture width in pixels (`>= 1`).
    pub width: u32,
    /// Texture height in pixels (`>= 1`).
    pub height: u32,
    /// Tightly packed `width * height * 4` RGBA8 bytes.
    pub pixels: Vec<u8>,
    /// Monotonic revision counter bumped when image pixels change.
    pub generation: u64,
}

impl ImageData {
    /// Creates an [`ImageData`] buffer from tightly packed RGBA8 bytes (`width * height * 4`).
    #[must_use]
    pub fn from_rgba(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        let expected = (w as usize) * (h as usize) * 4;
        let mut buf = pixels;
        buf.resize(expected, 255);
        Self {
            width: w,
            height: h,
            pixels: buf,
            generation: 1,
        }
    }
}

/// Persistent image store owned by [`crate::UiArena`] and synced lazily to GPU textures.
#[derive(Debug, Default)]
pub struct ImageRegistry {
    /// Registered textures keyed by [`ImageId`].
    pub entries: HashMap<ImageId, ImageData>,
    next_gen: u64,
}

impl ImageRegistry {
    /// Registers or replaces an RGBA8 texture under `id`.
    pub fn insert(&mut self, id: ImageId, width: u32, height: u32, pixels: Vec<u8>) {
        self.next_gen = self.next_gen.wrapping_add(1).max(1);
        let mut data = ImageData::from_rgba(width, height, pixels);
        data.generation = self.next_gen;
        self.entries.insert(id, data);
    }

    /// Registers `id` only if not already present (ideal for calling inside `view()`).
    pub fn ensure_with<F>(&mut self, id: ImageId, build: F)
    where
        F: FnOnce() -> (u32, u32, Vec<u8>),
    {
        if !self.entries.contains_key(&id) {
            let (w, h, px) = build();
            self.insert(id, w, h, px);
        }
    }

    /// Looks up registered [`ImageData`] by `id`.
    #[must_use]
    pub fn get(&self, id: ImageId) -> Option<&ImageData> {
        self.entries.get(&id)
    }

    /// Returns `true` if `id` is currently registered in the texture store.
    #[must_use]
    pub fn contains(&self, id: ImageId) -> bool {
        self.entries.contains_key(&id)
    }

    /// Removes `id` from the texture store, returning `true` if it was present.
    pub fn remove(&mut self, id: ImageId) -> bool {
        self.entries.remove(&id).is_some()
    }
}

/// Background image decoration rendered with per-corner rounded masking and [`ImageFit`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct DecorationImage {
    /// Identifier of a registered texture in [`ImageRegistry`].
    pub id: ImageId,
    /// How the image fits within the container's bounds.
    pub fit: ImageFit,
    /// Image opacity multiplier (`0.0..=1.0`).
    pub opacity: f32,
}

impl DecorationImage {
    /// Creates a full-opacity background image decoration with `fit`.
    #[must_use]
    pub const fn new(id: ImageId, fit: ImageFit) -> Self {
        Self {
            id,
            fit,
            opacity: 1.0,
        }
    }

    /// Sets the image opacity multiplier (`0.0..=1.0`).
    #[must_use]
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }
}

/// Flutter-inspired unified container decoration bundle usable with [`crate::DivBuilder::decoration`].
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BoxDecoration {
    /// Optional solid background fill colour.
    pub color: Option<Rgba>,
    /// Optional GPU linear, radial, or conic gradient (overrides solid `color` fill).
    pub gradient: Option<Gradient>,
    /// Optional GPU texture background image (`DecorationImage`).
    pub image: Option<DecorationImage>,
    /// Optional per-side solid, dashed, or dotted border.
    pub border: Option<BorderSides>,
    /// Optional per-corner border radii.
    pub border_radius: Option<BorderRadius>,
    /// Zero or more drop and/or inset shadows.
    pub shadows: Vec<BoxShadow>,
    /// Optional outer focus ring / CSS outline.
    pub outline: Option<Outline>,
    /// Optional frosted-glass backdrop blur radius in logical pixels.
    pub backdrop_blur: Option<f32>,
    /// Optional refracting [`crate::LiquidGlass`] material.
    pub liquid_glass: Option<crate::LiquidGlass>,
}

impl BoxDecoration {
    /// Creates an empty [`BoxDecoration`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the solid background fill colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets a GPU gradient fill.
    #[must_use]
    pub fn gradient(mut self, gradient: Gradient) -> Self {
        self.gradient = Some(gradient);
        self
    }

    /// Sets a GPU background image.
    #[must_use]
    pub fn image(mut self, image: DecorationImage) -> Self {
        self.image = Some(image);
        self
    }

    /// Sets the border configuration.
    #[must_use]
    pub fn border(mut self, border: BorderSides) -> Self {
        self.border = Some(border);
        self
    }

    /// Sets per-corner border radii.
    #[must_use]
    pub fn border_radius(mut self, radius: BorderRadius) -> Self {
        self.border_radius = Some(radius);
        self
    }

    /// Appends a single [`BoxShadow`].
    #[must_use]
    pub fn shadow(mut self, shadow: BoxShadow) -> Self {
        self.shadows.push(shadow);
        self
    }

    /// Appends multiple [`BoxShadow`] layers.
    #[must_use]
    pub fn shadows(mut self, shadows: impl IntoIterator<Item = BoxShadow>) -> Self {
        self.shadows.extend(shadows);
        self
    }

    /// Sets an outer focus ring / outline.
    #[must_use]
    pub fn outline(mut self, outline: Outline) -> Self {
        self.outline = Some(outline);
        self
    }

    /// Sets a frosted-glass backdrop blur radius in logical pixels.
    #[must_use]
    pub fn backdrop_blur(mut self, blur: f32) -> Self {
        self.backdrop_blur = Some(blur.max(0.0));
        self
    }

    /// Turns the surface into refracting [`crate::LiquidGlass`]. Unless this
    /// decoration also sets a `color` or `gradient`, the node's own fill is
    /// removed so the glass shows (e.g. on a `Button` or `Card`).
    #[must_use]
    pub fn liquid_glass(mut self, glass: crate::LiquidGlass) -> Self {
        self.liquid_glass = Some(glass);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_rgba8_should_roundtrip_png() {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
        let mut buf = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .expect("encode png");
        let (w, h, px) = decode_rgba8(&buf).expect("decode");
        assert_eq!((w, h), (2, 2));
        assert_eq!(&px[..4], &[10, 20, 30, 255]);
    }
}
