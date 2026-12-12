//! Replays one slice of a [`FrameDrawList`] into a render pass.

use super::*;

impl GpuContext {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn replay_slice(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        load_op: wgpu::LoadOp<wgpu::Color>,
        draw_list: &FrameDrawList,
        cmds: &[DrawCmd],
        instance_buffer: Option<&wgpu::Buffer>,
        glyph_buffer: Option<&wgpu::Buffer>,
        image_buffer: Option<&wgpu::Buffer>,
        fb_width: u32,
        fb_height: u32,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("eayui_main_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: load_op,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        #[derive(PartialEq, Eq)]
        enum Bound {
            None,
            Rects,
            Glyphs,
            Image,
        }
        let mut bound = Bound::None;

        for cmd in cmds {
            match cmd {
                DrawCmd::Rects(batch) => {
                    if let Some(buf) = instance_buffer {
                        let [sx, sy, sw, sh] = match batch.clip_rect {
                            Some(r) => {
                                r.to_physical_scissor(self.scale_factor, fb_width, fb_height)
                            }
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Rects {
                                pass.set_pipeline(&self.pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_vertex_buffer(0, buf.slice(..));
                                bound = Bound::Rects;
                            }
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, batch.range.clone());
                        }
                    }
                }
                DrawCmd::Image(idx) => {
                    let item = &draw_list.images[*idx as usize];
                    if let (Some(ibuf), Some(cached)) =
                        (image_buffer, self.effects.images.get(&item.image_id))
                    {
                        let [sx, sy, sw, sh] = match item.clip_rect {
                            Some(r) => {
                                r.to_physical_scissor(self.scale_factor, fb_width, fb_height)
                            }
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Image {
                                pass.set_pipeline(&self.effects.image_pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_vertex_buffer(0, ibuf.slice(..));
                                bound = Bound::Image;
                            }
                            pass.set_bind_group(1, &cached.bind_group, &[]);
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, *idx..(*idx + 1));
                        }
                    }
                }
                DrawCmd::Glyphs(batch) => {
                    if let Some(gbuf) = glyph_buffer {
                        let [sx, sy, sw, sh] = match batch.clip_rect {
                            Some(r) => {
                                r.to_physical_scissor(self.scale_factor, fb_width, fb_height)
                            }
                            None => [0, 0, fb_width, fb_height],
                        };
                        if sw > 0 && sh > 0 {
                            if bound != Bound::Glyphs {
                                pass.set_pipeline(&self.text_pipeline);
                                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                                pass.set_bind_group(1, &self.atlas_bind_group, &[]);
                                pass.set_vertex_buffer(0, gbuf.slice(..));
                                bound = Bound::Glyphs;
                            }
                            pass.set_scissor_rect(sx, sy, sw, sh);
                            pass.draw(0..6, batch.range.clone());
                        }
                    }
                }
                DrawCmd::BackdropBlur(_) => {}
            }
        }
    }
}
