//! GPU textures and bind group for the monochrome and colour glyph atlases (#171, #182).

use crate::text::{
    ATLAS_INITIAL_SIZE, AtlasDirtyRect, AtlasSyncState, AtlasUpload, COLOUR_ATLAS_INITIAL_SIZE,
    GlyphAtlas,
};

/// Monochrome (R8) and colour (RGBA8) glyph textures, sampled together by the text shader.
///
/// Each window owns its own [`GlyphTextures`] and tracks the last atlas epoch, revision,
/// and size it uploaded, so sharing one CPU [`GlyphAtlas`] across windows never drops text
/// in other windows (#171) and incremental edits only upload modified regions (#182).
pub(super) struct GlyphTextures {
    mono: wgpu::Texture,
    colour: wgpu::Texture,
    sampler: wgpu::Sampler,
    layout: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
    mono_sync: AtlasSyncState,
    colour_sync: AtlasSyncState,
    scratch: Vec<u8>,
}

impl GlyphTextures {
    /// Creates both atlas textures, a shared sampler, and the bind group that exposes them
    /// at group 1 (bindings 0 = mono, 1 = sampler, 2 = colour).
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let mono = atlas_texture(
            device,
            "eayui_glyph_atlas",
            ATLAS_INITIAL_SIZE,
            wgpu::TextureFormat::R8Unorm,
        );
        let colour = atlas_texture(
            device,
            "eayui_glyph_colour_atlas",
            COLOUR_ATLAS_INITIAL_SIZE,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("eayui_glyph_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eayui_atlas_bgl"),
            entries: &[
                texture_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                texture_entry(2),
            ],
        });

        let bind_group = build_bind_group(device, &layout, &mono, &sampler, &colour);

        Self {
            mono,
            colour,
            sampler,
            layout,
            bind_group,
            mono_sync: AtlasSyncState {
                epoch: 0,
                revision: 0,
                size: ATLAS_INITIAL_SIZE,
            },
            colour_sync: AtlasSyncState {
                epoch: 0,
                revision: 0,
                size: COLOUR_ATLAS_INITIAL_SIZE,
            },
            scratch: Vec::new(),
        }
    }

    /// Bind group layout for the text pipeline's group 1.
    pub(super) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// Bind group for the text pipeline's group 1.
    pub(super) fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    /// Uploads only the regions (or full/resized texture) that this consumer has not yet seen.
    pub(super) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mono: &GlyphAtlas,
        colour: &GlyphAtlas,
    ) {
        let mut rebuilt = false;
        let (mono_plan, mono_next) = mono.plan_upload(self.mono_sync);
        if matches!(mono_plan, AtlasUpload::Full { resize: true }) {
            self.mono = atlas_texture(
                device,
                "eayui_glyph_atlas",
                mono.size,
                wgpu::TextureFormat::R8Unorm,
            );
            rebuilt = true;
        }
        apply_upload(queue, &self.mono, mono, &mono_plan, &mut self.scratch);
        self.mono_sync = mono_next;

        let (colour_plan, colour_next) = colour.plan_upload(self.colour_sync);
        if matches!(colour_plan, AtlasUpload::Full { resize: true }) {
            self.colour = atlas_texture(
                device,
                "eayui_glyph_colour_atlas",
                colour.size,
                wgpu::TextureFormat::Rgba8Unorm,
            );
            rebuilt = true;
        }
        apply_upload(queue, &self.colour, colour, &colour_plan, &mut self.scratch);
        self.colour_sync = colour_next;

        if rebuilt {
            self.bind_group = build_bind_group(
                device,
                &self.layout,
                &self.mono,
                &self.sampler,
                &self.colour,
            );
        }
    }
}

fn build_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    mono: &wgpu::Texture,
    sampler: &wgpu::Sampler,
    colour: &wgpu::Texture,
) -> wgpu::BindGroup {
    let mono_view = mono.create_view(&wgpu::TextureViewDescriptor::default());
    let colour_view = colour.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("eayui_atlas_bg"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&mono_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&colour_view),
            },
        ],
    })
}

fn atlas_texture(
    device: &wgpu::Device,
    label: &str,
    size: u32,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn apply_upload(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    atlas: &GlyphAtlas,
    plan: &AtlasUpload,
    scratch: &mut Vec<u8>,
) {
    match plan {
        AtlasUpload::UpToDate => {}
        AtlasUpload::Full { .. } => {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &atlas.data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(atlas.size * atlas.channels),
                    rows_per_image: Some(atlas.size),
                },
                wgpu::Extent3d {
                    width: atlas.size,
                    height: atlas.size,
                    depth_or_array_layers: 1,
                },
            );
        }
        AtlasUpload::Regions(rects) => {
            for &r in rects {
                write_region(queue, texture, atlas, r, scratch);
            }
        }
    }
}

fn write_region(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    atlas: &GlyphAtlas,
    r: AtlasDirtyRect,
    scratch: &mut Vec<u8>,
) {
    if r.width == 0 || r.height == 0 {
        return;
    }
    let channels = atlas.channels as usize;
    let row_bytes = r.width as usize * channels;
    let stride = atlas.size as usize * channels;
    scratch.clear();
    scratch.reserve(row_bytes * r.height as usize);
    for row in 0..r.height as usize {
        let src = (r.y as usize + row) * stride + r.x as usize * channels;
        scratch.extend_from_slice(&atlas.data[src..src + row_bytes]);
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: r.x,
                y: r.y,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        scratch,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row_bytes as u32),
            rows_per_image: Some(r.height),
        },
        wgpu::Extent3d {
            width: r.width,
            height: r.height,
            depth_or_array_layers: 1,
        },
    );
}
