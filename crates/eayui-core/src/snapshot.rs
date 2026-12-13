//! CPU-side visual regression fingerprints for [`crate::renderer::FrameDrawList`].
//!
//! These hashes catch layout/paint regressions without a GPU screenshot pipeline.
//! Compare against committed golden values in unit tests.

use crate::renderer::{DrawCmd, FrameDrawList};
use std::hash::{Hash, Hasher};

/// Stable FNV-1a hash of draw-list geometry (rects, images, glyphs, command kinds).
///
/// Intentional exclusions: GPU texture pixels, font atlas contents, and wall-clock motion.
#[must_use]
pub fn draw_list_fingerprint(list: &FrameDrawList) -> u64 {
    let mut h = FnvHasher(0xcbf2_9ce4_8422_2325);
    list.rects.len().hash(&mut h);
    for r in &list.rects {
        hash_f32s(&mut h, &r.rect);
        hash_colors(&mut h, &r.fill_color);
        hash_f32s(&mut h, &r.radii);
        hash_f32(&mut h, r.params[3]); // SDF mode
    }
    list.images.len().hash(&mut h);
    for img in &list.images {
        img.image_id.0.hash(&mut h);
        hash_f32s(&mut h, &img.instance.rect);
    }
    list.glyphs.len().hash(&mut h);
    for g in &list.glyphs {
        hash_f32s(&mut h, &g.rect);
        hash_colors(&mut h, &g.color);
    }
    list.commands.len().hash(&mut h);
    for cmd in &list.commands {
        match cmd {
            DrawCmd::Rects(scissor) => {
                1u8.hash(&mut h);
                scissor.range.start.hash(&mut h);
                scissor.range.end.hash(&mut h);
            }
            DrawCmd::Image(idx) => {
                2u8.hash(&mut h);
                idx.hash(&mut h);
            }
            DrawCmd::BackdropBlur(_) => {
                3u8.hash(&mut h);
            }
            DrawCmd::Glyphs(scissor) => {
                4u8.hash(&mut h);
                scissor.range.start.hash(&mut h);
                scissor.range.end.hash(&mut h);
            }
        }
    }
    h.0
}

fn hash_f32s(h: &mut FnvHasher, vals: &[f32]) {
    for &v in vals {
        hash_f32(h, v);
    }
}

fn hash_colors(h: &mut FnvHasher, vals: &[f32]) {
    for &v in vals {
        // 8-bit channel precision (geometry uses coarser quantize).
        let q = (v * 255.0).round() as i32;
        q.hash(h);
    }
}

fn hash_f32(h: &mut FnvHasher, v: f32) {
    // Quantize to 0.25px so subpixel float noise does not flake CI.
    let q = (v * 4.0).round() as i32;
    q.hash(h);
}

/// Minimal FNV-1a 64-bit hasher (no extra deps).
struct FnvHasher(u64);

impl Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x1000_0000_01b3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{UiArena, div};
    use crate::layout::compute_layout;
    use crate::renderer::{FrameDrawList, collect_instances};
    use crate::text::TextEngine;
    use crate::theme::Rgba;

    #[test]
    fn fingerprint_should_be_stable_for_identical_trees() {
        let fp = |seed: u8| {
            let mut arena = UiArena::default();
            let mut text = TextEngine::new();
            let mut draw = FrameDrawList::default();
            let root = div()
                .w(120.0)
                .h(40.0)
                .bg(Rgba::rgba8(seed, 20, 30, 255))
                .rounded(8.0)
                .build(&mut arena);
            compute_layout(&mut arena, root, 200.0, 100.0, &mut text).expect("layout");
            collect_instances(&arena, root, 1.0, &mut text, &mut draw);
            draw_list_fingerprint(&draw)
        };
        assert_eq!(fp(40), fp(40));
        assert_ne!(fp(40), fp(80));
    }
}
