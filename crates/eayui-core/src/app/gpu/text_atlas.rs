//! GPU textures and bind group for the monochrome and colour glyph atlases.

use crate::text::{ATLAS_INITIAL_SIZE, COLOUR_ATLAS_INITIAL_SIZE, GlyphAtlas};

/// Monochrome (R8) and colour (RGBA8) glyph textures, sampled together by the text shader.
pub(super) struct GlyphTextures {
    mono: wgpu::Texture,
    colour: wgpu::Texture,
    layout: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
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
        let mono_view = mono.create_view(&wgpu::TextureViewDescriptor::default());
        let colour_view = colour.create_view(&wgpu::TextureViewDescriptor::default());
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

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eayui_atlas_bg"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&mono_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&colour_view),
                },
            ],
        });

        Self {
            mono,
            colour,
            layout,
            bind_group,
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

    /// Uploads whichever CPU atlases changed since the last frame.
    pub(super) fn upload(
        &self,
        queue: &wgpu::Queue,
        mono: &mut GlyphAtlas,
        colour: &mut GlyphAtlas,
    ) {
        write_atlas(queue, &self.mono, mono);
        write_atlas(queue, &self.colour, colour);
    }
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

fn write_atlas(queue: &wgpu::Queue, texture: &wgpu::Texture, atlas: &mut GlyphAtlas) {
    if !atlas.dirty {
        return;
    }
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
    atlas.dirty = false;
}
