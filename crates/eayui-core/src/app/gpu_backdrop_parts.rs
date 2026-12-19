//! Building blocks of [`super::gpu_backdrop`]: box arithmetic for the
//! downscale levels, render targets, and the per-frame uniform pool.

/// Deepest downscale (`1 / 32`), enough for the largest radius at 3x density.
pub(super) const MAX_LEVEL: u32 = 5;
/// Texels `fs_gauss` reads on each side of a pixel.
pub(super) const KERNEL_REACH: u32 = 13;

/// Downscale level and sigma (in texels of that level) for a blur of `sigma`
/// physical pixels. The level keeps sigma between 2 and 4 texels, which the
/// fixed kernel covers; the box filter of scaling down and the bilinear filter
/// of scaling back up already blur a little, so that part is taken off.
pub(super) fn blur_level(sigma: f32) -> (u32, f32) {
    let level = ((sigma / 2.0).max(1.0).log2().floor() as u32).min(MAX_LEVEL);
    let d = (1u32 << level) as f32;
    let own = if level == 0 { 0.0 } else { d * d / 4.0 };
    let s = (sigma * sigma - own).max(0.01).sqrt() / d;
    (level, s.min(5.0))
}

/// Physical `[x0, y0, x1, y1]` of a logical box grown by `pad` physical pixels.
pub(super) fn physical(region: [f32; 4], scale: f32, pad: u32, w: u32, h: u32) -> [u32; 4] {
    let lo = |v: f32, max: u32| {
        ((v * scale).floor().max(0.0) as u32)
            .saturating_sub(pad)
            .min(max)
    };
    let hi = |v: f32, max: u32| ((v * scale).ceil().max(0.0) as u32 + pad).min(max);
    [
        lo(region[0], w),
        lo(region[1], h),
        hi(region[2], w),
        hi(region[3], h),
    ]
}

pub(super) fn grow(r: [u32; 4], by: u32, w: u32, h: u32) -> [u32; 4] {
    [
        r[0].saturating_sub(by),
        r[1].saturating_sub(by),
        (r[2] + by).min(w),
        (r[3] + by).min(h),
    ]
}

/// The texels of level `level` (size `w` x `h`) that cover full-size box `r`.
pub(super) fn at_level(r: [u32; 4], level: u32, w: u32, h: u32) -> [u32; 4] {
    let up = |v: u32| v.div_ceil(1 << level);
    [
        r[0] >> level,
        r[1] >> level,
        up(r[2]).min(w),
        up(r[3]).min(h),
    ]
}

/// `[x, y, w, h]` scissor of an `[x0, y0, x1, y1]` box.
pub(super) fn scissor(r: [u32; 4]) -> [u32; 4] {
    [
        r[0],
        r[1],
        r[2].saturating_sub(r[0]),
        r[3].saturating_sub(r[1]),
    ]
}

pub(super) struct Target {
    _texture: wgpu::Texture,
    pub(super) view: wgpu::TextureView,
    pub(super) bind_group: wgpu::BindGroup,
}

impl Target {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        tex_bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        width: u32,
        height: u32,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eayui_backdrop_target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eayui_backdrop_target_bg"),
            layout: tex_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            _texture: texture,
            view,
            bind_group,
        }
    }
}

/// Uniform buffers and their bind groups, kept across frames. Every draw of a
/// frame takes its own slot, because all of a frame's writes land before any
/// of its passes run.
pub(super) struct UniformPool {
    size: u64,
    slots: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    pub(super) used: usize,
}

impl UniformPool {
    pub(super) const fn new(size: u64) -> Self {
        Self {
            size,
            slots: Vec::new(),
            used: 0,
        }
    }

    /// Bind group of slot `index` (as returned by [`Self::push`]).
    pub(super) fn bind_group(&self, index: usize) -> &wgpu::BindGroup {
        &self.slots[index].1
    }

    pub(super) fn push(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        bytes: &[u8],
    ) -> usize {
        if self.used == self.slots.len() {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("eayui_backdrop_uniform"),
                size: self.size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("eayui_backdrop_uniform_bg"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.slots.push((buffer, bind_group));
        }
        queue.write_buffer(&self.slots[self.used].0, 0, bytes);
        self.used += 1;
        self.used - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_level_should_keep_sigma_within_the_kernel_at_every_radius() {
        for step in 1..=400 {
            let sigma = step as f32 * 0.25;
            let (level, texels) = blur_level(sigma);
            assert!(level <= MAX_LEVEL);
            // 13 texels of reach cover at least 2.5 sigma.
            assert!(
                texels * 2.5 <= KERNEL_REACH as f32,
                "sigma {sigma}: {texels}"
            );
            if level > 0 && level < MAX_LEVEL {
                assert!(texels >= 1.9, "sigma {sigma}: {texels} at level {level}");
            }
        }
        assert_eq!(blur_level(1.0), (0, 1.0));
    }

    #[test]
    fn level_boxes_should_cover_the_full_size_box_and_stay_inside_the_level() {
        let full = [37, 11, 803, 599];
        for level in 1..=MAX_LEVEL {
            let (w, h) = (1280u32.div_ceil(1 << level), 720u32.div_ceil(1 << level));
            let b = at_level(full, level, w, h);
            assert!(b[0] << level <= full[0] && b[1] << level <= full[1]);
            assert!(b[2] << level >= full[2] && b[3] << level >= full[3]);
            assert!(b[2] <= w && b[3] <= h);
        }
        assert_eq!(scissor([4, 6, 10, 7]), [4, 6, 6, 1]);
        assert_eq!(grow([2, 2, 98, 98], 5, 100, 100), [0, 0, 100, 100]);
    }
}
