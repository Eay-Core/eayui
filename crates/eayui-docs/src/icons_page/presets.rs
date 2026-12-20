//! Curated solid, two-tone pair, and GPU gradient presets for `/icons`.

use crate::DocsApp;
use eayui_core::{CursorStyle, Gradient, NodeId, Rgba, UiArena, div, text};

/// Curated live tint swatch for the `/icons` customizer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct IconColorPreset {
    pub name: &'static str,
    pub hex_label: &'static str,
    pub hex_u32: Option<u32>,
    pub use_accent: bool,
}

/// Curated two-tone primary + secondary accent colour pair for [`eayui_components::IconStyle::Duotone`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct IconDuotonePreset {
    pub name: &'static str,
    pub primary: u32,
    pub secondary: u32,
}

/// Curated 2-to-5-stop GPU gradient preset for `/icons`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct IconGradientPreset {
    pub name: &'static str,
    pub angle_deg: f32,
    pub stops: &'static [u32],
}

impl IconGradientPreset {
    /// Builds the corresponding [`Gradient`] value.
    pub(crate) fn to_gradient(self) -> Gradient {
        let mut colors = [Rgba::rgba8(0, 0, 0, 0); 5];
        let n = self.stops.len().min(5);
        for (c, &hex) in colors.iter_mut().zip(self.stops).take(n) {
            *c = Rgba::hex(hex);
        }
        Gradient::linear_stops(self.angle_deg, &colors[..n])
    }
}

pub(crate) const ICON_COLOR_PRESETS: [IconColorPreset; 12] = [
    IconColorPreset {
        name: "Default",
        hex_label: "Theme",
        hex_u32: None,
        use_accent: false,
    },
    IconColorPreset {
        name: "Accent",
        hex_label: "Accent",
        hex_u32: None,
        use_accent: true,
    },
    IconColorPreset {
        name: "Coral",
        hex_label: "#F56565",
        hex_u32: Some(0xF56565),
        use_accent: false,
    },
    IconColorPreset {
        name: "Rose",
        hex_label: "#F43F5E",
        hex_u32: Some(0xF43F5E),
        use_accent: false,
    },
    IconColorPreset {
        name: "Orange",
        hex_label: "#F97316",
        hex_u32: Some(0xF97316),
        use_accent: false,
    },
    IconColorPreset {
        name: "Amber",
        hex_label: "#F59E0B",
        hex_u32: Some(0xF59E0B),
        use_accent: false,
    },
    IconColorPreset {
        name: "Emerald",
        hex_label: "#10B981",
        hex_u32: Some(0x10B981),
        use_accent: false,
    },
    IconColorPreset {
        name: "Teal",
        hex_label: "#14B8A6",
        hex_u32: Some(0x14B8A6),
        use_accent: false,
    },
    IconColorPreset {
        name: "Cyan",
        hex_label: "#06B6D4",
        hex_u32: Some(0x06B6D4),
        use_accent: false,
    },
    IconColorPreset {
        name: "Sky",
        hex_label: "#38BDF8",
        hex_u32: Some(0x38BDF8),
        use_accent: false,
    },
    IconColorPreset {
        name: "Indigo",
        hex_label: "#6366F1",
        hex_u32: Some(0x6366F1),
        use_accent: false,
    },
    IconColorPreset {
        name: "Violet",
        hex_label: "#A855F7",
        hex_u32: Some(0xA855F7),
        use_accent: false,
    },
];

pub(crate) const ICON_DUOTONE_PRESETS: [IconDuotonePreset; 6] = [
    IconDuotonePreset {
        name: "Indigo · Cyan",
        primary: 0x6366F1,
        secondary: 0x06B6D4,
    },
    IconDuotonePreset {
        name: "Violet · Rose",
        primary: 0xA855F7,
        secondary: 0xF43F5E,
    },
    IconDuotonePreset {
        name: "Emerald · Amber",
        primary: 0x10B981,
        secondary: 0xF59E0B,
    },
    IconDuotonePreset {
        name: "Sky · Indigo",
        primary: 0x38BDF8,
        secondary: 0x818CF8,
    },
    IconDuotonePreset {
        name: "Orange · Gold",
        primary: 0xF97316,
        secondary: 0xFACC15,
    },
    IconDuotonePreset {
        name: "Rose · Sky",
        primary: 0xF43F5E,
        secondary: 0x38BDF8,
    },
];

pub(crate) const ICON_GRADIENT_PRESETS: [IconGradientPreset; 8] = [
    IconGradientPreset {
        name: "Sunset",
        angle_deg: 135.0,
        stops: &[0xF97316, 0xF43F5E],
    },
    IconGradientPreset {
        name: "Ocean",
        angle_deg: 135.0,
        stops: &[0x06B6D4, 0x3B82F6],
    },
    IconGradientPreset {
        name: "Aurora",
        angle_deg: 135.0,
        stops: &[0x10B981, 0x06B6D4, 0x6366F1],
    },
    IconGradientPreset {
        name: "Amber Fire",
        angle_deg: 135.0,
        stops: &[0xFACC15, 0xF97316, 0xEF4444],
    },
    IconGradientPreset {
        name: "Prism",
        angle_deg: 135.0,
        stops: &[0x38BDF8, 0xA855F7, 0xF43F5E],
    },
    IconGradientPreset {
        name: "Cyber",
        angle_deg: 90.0,
        stops: &[0x22D3EE, 0x3B82F6, 0xA855F7, 0xEC4899],
    },
    IconGradientPreset {
        name: "Tropical",
        angle_deg: 45.0,
        stops: &[0xFDE047, 0x4ADE80, 0x06B6D4, 0x6366F1],
    },
    IconGradientPreset {
        name: "Rainbow",
        angle_deg: 90.0,
        stops: &[0xEF4444, 0xF59E0B, 0x10B981, 0x3B82F6, 0xA855F7],
    },
];

impl DocsApp {
    fn swatch_ring(
        &self,
        arena: &mut UiArena,
        inner: NodeId,
        selected: bool,
        act: impl Into<eayui_core::Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        div()
            .w(26.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.full)
            .bg(if selected { c.accent_subtle } else { c.surface })
            .border(
                if selected { 1.5 } else { 1.0 },
                if selected { c.accent } else { c.border },
            )
            .hover_bg(c.elevated)
            .press_scale(0.93)
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .child(inner)
            .build(arena)
    }

    pub(super) fn render_solid_presets(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons.paint;
        let swatches: Vec<NodeId> = ICON_COLOR_PRESETS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let sw_color = if let Some(hex) = p.hex_u32 {
                    Rgba::hex(hex)
                } else if p.use_accent {
                    c.accent
                } else {
                    c.text
                };
                let selected = st.solid_preset_idx == Some(i);
                let inner = div()
                    .w(16.0)
                    .h(16.0)
                    .rounded(t.radius.full)
                    .bg(sw_color)
                    .border(1.0, c.border_strong)
                    .build(arena);
                self.swatch_ring(
                    arena,
                    inner,
                    selected,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsColorBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                text(arena, "Presets", c.text_muted, 11.0),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(swatches)
                    .build(arena),
            ])
            .build(arena)
    }

    pub(super) fn render_duotone_presets(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons.paint;
        let swatches: Vec<NodeId> = ICON_DUOTONE_PRESETS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let selected = st.duo_preset_idx == Some(i);
                let inner = div()
                    .w(16.0)
                    .h(16.0)
                    .rounded(t.radius.full)
                    .bg_gradient(Gradient::linear(
                        135.0,
                        Rgba::hex(p.primary),
                        Rgba::hex(p.secondary),
                    ))
                    .border(1.0, c.border_strong)
                    .build(arena);
                self.swatch_ring(
                    arena,
                    inner,
                    selected,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsDuotoneBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                text(arena, "Quick pairs", c.text_muted, 11.0),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(swatches)
                    .build(arena),
            ])
            .build(arena)
    }

    pub(super) fn render_gradient_presets(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons.paint;
        let swatches: Vec<NodeId> = ICON_GRADIENT_PRESETS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let selected = st.grad_preset_idx == Some(i);
                let inner = div()
                    .w(16.0)
                    .h(16.0)
                    .rounded(t.radius.full)
                    .bg_gradient(p.to_gradient())
                    .border(1.0, c.border_strong)
                    .build(arena);
                self.swatch_ring(
                    arena,
                    inner,
                    selected,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsGradientBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                text(arena, "Quick gradients", c.text_muted, 11.0),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .gap(6.0)
                    .children(swatches)
                    .build(arena),
            ])
            .build(arena)
    }
}
