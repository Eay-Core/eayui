#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn with_alpha(mut self, a: f32) -> Self {
        self.a = a;
        self
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn to_wgpu_color(self) -> wgpu::Color {
        wgpu::Color {
            r: self.r as f64,
            g: self.g as f64,
            b: self.b as f64,
            a: self.a as f64,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EayTheme {
    pub bg_canvas: Rgba,
    pub bg_surface: Rgba,
    pub bg_elevated: Rgba,
    pub bg_hover: Rgba,
    pub border_hairline: Rgba,
    pub border_focus: Rgba,

    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,

    pub accent_cyan: Rgba,
    pub accent_cyan_hover: Rgba,
    pub accent_cyan_dim: Rgba,
    pub status_success: Rgba,
    pub status_warning: Rgba,
    pub status_danger: Rgba,

    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
}

impl Default for EayTheme {
    fn default() -> Self {
        Self {
            bg_canvas: Rgba::hex(0x09090B),
            bg_surface: Rgba::hex(0x111114),
            bg_elevated: Rgba::hex(0x18181B),
            bg_hover: Rgba::hex(0x222226),
            border_hairline: Rgba::hex(0x27272A),
            border_focus: Rgba::hex(0x3F3F46),

            text_primary: Rgba::hex(0xFAFAFA),
            text_secondary: Rgba::hex(0xA1A1AA),
            text_muted: Rgba::hex(0x71717A),

            accent_cyan: Rgba::hex(0x06B6D4),
            accent_cyan_hover: Rgba::hex(0x22D3EE),
            accent_cyan_dim: Rgba::hex(0x06B6D4).with_alpha(0.14),
            status_success: Rgba::hex(0x10B981),
            status_warning: Rgba::hex(0xF59E0B),
            status_danger: Rgba::hex(0xEF4444),

            radius_sm: 4.0,
            radius_md: 8.0,
            radius_lg: 12.0,
        }
    }
}
