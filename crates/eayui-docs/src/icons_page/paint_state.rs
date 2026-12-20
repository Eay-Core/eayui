//! Interactive custom paint state (Solid HSV, Two-Tone primary/secondary + opacity,
//! and 2-to-5-stop custom Linear/Radial/Conic GPU Gradient + direction/radius) for `/icons`.

use eayui_components::{COLOR_FIELD_ACTIONS, ColorFieldState, ColorFormat, HsvColor};
use eayui_core::{ActionId, EayTheme, Gradient, Rgba};

use super::presets::{ICON_COLOR_PRESETS, ICON_DUOTONE_PRESETS, ICON_GRADIENT_PRESETS};

/// Active paint mode tab in the `/icons` Customizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum IconPaintMode {
    /// Single solid colour (theme preset or custom HSV colour).
    #[default]
    Solid,
    /// Two-tone colour pair (custom primary + secondary HSV + fill opacity).
    TwoTone,
    /// Custom 2-to-5-stop GPU Linear, Radial, or Conic gradient.
    Gradient,
}

/// Which colour slot is currently edited by the live HSV picker in Two-Tone mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DuotoneSlot {
    /// Primary outline / foreground colour.
    #[default]
    Primary,
    /// Secondary fill tint & interior accent colour.
    Secondary,
}

/// Gradient geometry selected in the `/icons` Gradient Customizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum IconGradientKind {
    /// Directional linear gradient controlled by angle / 8-way compass.
    #[default]
    Linear,
    /// Centered radial gradient controlled by spread radius.
    Radial,
    /// Sweep / conic gradient controlled by start angle.
    Conic,
}

impl IconGradientKind {
    /// All supported gradient geometries in UI tab order.
    pub(crate) const ALL: [Self; 3] = [Self::Linear, Self::Radial, Self::Conic];

    /// Short UI tab label.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Radial => "Radial",
            Self::Conic => "Conic",
        }
    }
}

/// Default 5 vibrant complementary stop seeds so increasing color count (`2 -> 5`) immediately pops.
const DEFAULT_STOP_HEXES: [u32; 5] = [0xF97316, 0xF43F5E, 0xA855F7, 0x3B82F6, 0x10B981];

/// Complete live paint configuration for `/icons`.
#[derive(Debug, Clone)]
pub(crate) struct IconPaintState {
    pub mode: IconPaintMode,
    /// Selected preset index when using a Solid swatch (`None` when customized via picker).
    pub solid_preset_idx: Option<usize>,
    pub solid_hsv: HsvColor,
    /// Two-Tone primary + secondary HSV + opacity (`0.08..=0.80`).
    pub duo_preset_idx: Option<usize>,
    pub duo_slot: DuotoneSlot,
    pub duo_primary: HsvColor,
    pub duo_secondary: HsvColor,
    pub duo_opacity: f32,
    /// Custom Gradient kind, 2–5 stops, direction angle (`0..=360°`), and radial spread (`0.35..=1.20`).
    pub grad_preset_idx: Option<usize>,
    pub grad_kind: IconGradientKind,
    pub grad_stops: [HsvColor; 5],
    pub grad_count: usize,
    pub grad_active_stop: usize,
    pub grad_angle_deg: f32,
    pub grad_radius: f32,
    /// Shared readout format (`HEX` / `RGB` / `HSL`) for the HSV picker.
    pub format: ColorFormat,
}

impl Default for IconPaintState {
    fn default() -> Self {
        Self {
            mode: IconPaintMode::Solid,
            solid_preset_idx: Some(0),
            solid_hsv: HsvColor::from_rgba(Rgba::hex(0x6366F1)),
            duo_preset_idx: Some(0),
            duo_slot: DuotoneSlot::Primary,
            duo_primary: HsvColor::from_rgba(Rgba::hex(0x6366F1)),
            duo_secondary: HsvColor::from_rgba(Rgba::hex(0x06B6D4)),
            duo_opacity: 0.28,
            grad_preset_idx: Some(0),
            grad_kind: IconGradientKind::Linear,
            grad_stops: DEFAULT_STOP_HEXES.map(|hex| HsvColor::from_rgba(Rgba::hex(hex))),
            grad_count: 2,
            grad_active_stop: 0,
            grad_angle_deg: 135.0,
            grad_radius: 0.72,
            format: ColorFormat::Hex,
        }
    }
}

/// Converts an [`Rgba`] colour into a `0xRRGGBB` 24-bit integer.
#[inline]
pub(crate) fn rgba_to_hex_u32(c: Rgba) -> u32 {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u32;
    (r << 16) | (g << 8) | b
}

/// Formats an [`HsvColor`] as `#RRGGBB`.
pub(crate) fn hsv_hex_label(hsv: HsvColor) -> String {
    format!("#{:06X}", rgba_to_hex_u32(hsv.to_rgba()))
}

impl IconPaintState {
    /// Returns whether any non-default paint customization is active.
    pub(crate) fn is_custom(&self) -> bool {
        self.mode != IconPaintMode::Solid || self.solid_preset_idx != Some(0)
    }

    /// Selects a Solid swatch preset and syncs the HSV picker to it.
    pub(crate) fn select_solid_preset(&mut self, idx: usize, theme: &EayTheme) {
        let idx = idx % ICON_COLOR_PRESETS.len();
        self.mode = IconPaintMode::Solid;
        self.solid_preset_idx = Some(idx);
        let p = &ICON_COLOR_PRESETS[idx];
        let rgba = if let Some(hex) = p.hex_u32 {
            Rgba::hex(hex)
        } else if p.use_accent {
            theme.colors.accent
        } else {
            theme.colors.text
        };
        self.solid_hsv = HsvColor::from_rgba(rgba);
    }

    /// Loads a Two-Tone preset into the editable primary/secondary HSV slots.
    pub(crate) fn select_duotone_preset(&mut self, idx: usize) {
        let idx = idx % ICON_DUOTONE_PRESETS.len();
        let p = &ICON_DUOTONE_PRESETS[idx];
        self.mode = IconPaintMode::TwoTone;
        self.duo_preset_idx = Some(idx);
        self.duo_primary = HsvColor::from_rgba(Rgba::hex(p.primary));
        self.duo_secondary = HsvColor::from_rgba(Rgba::hex(p.secondary));
    }

    /// Loads a 2-to-5-stop Gradient preset into the editable stop + angle fields.
    pub(crate) fn select_gradient_preset(&mut self, idx: usize) {
        let idx = idx % ICON_GRADIENT_PRESETS.len();
        let p = &ICON_GRADIENT_PRESETS[idx];
        self.mode = IconPaintMode::Gradient;
        self.grad_preset_idx = Some(idx);
        let n = p.stops.len().clamp(2, 5);
        for (i, &hex) in p.stops.iter().take(n).enumerate() {
            self.grad_stops[i] = HsvColor::from_rgba(Rgba::hex(hex));
        }
        self.grad_count = n;
        if self.grad_active_stop >= n {
            self.grad_active_stop = 0;
        }
        self.grad_angle_deg = p.angle_deg;
    }

    /// Sets the active number of gradient colour stops (`2..=5`).
    pub(crate) fn set_grad_count(&mut self, count: usize) {
        let prev = self.grad_count;
        let next = count.clamp(2, 5);
        self.grad_count = next;
        if next > prev || self.grad_active_stop >= next {
            self.grad_active_stop = next - 1;
        }
        self.grad_preset_idx = None;
    }

    /// Selects which gradient stop index (`0..grad_count`) is loaded in the HSV picker.
    pub(crate) fn select_grad_stop(&mut self, idx: usize) {
        self.grad_active_stop = idx.min(self.grad_count.saturating_sub(1));
    }

    /// Reverses the active gradient stops (`0..grad_count`).
    pub(crate) fn reverse_gradient(&mut self) {
        let n = self.grad_count.clamp(2, 5);
        self.grad_stops[..n].reverse();
        self.grad_preset_idx = None;
    }

    /// Returns the HSV colour currently controlled by the interactive `ColorField`.
    pub(crate) fn active_hsv(&self) -> HsvColor {
        match self.mode {
            IconPaintMode::Solid => self.solid_hsv,
            IconPaintMode::TwoTone => match self.duo_slot {
                DuotoneSlot::Primary => self.duo_primary,
                DuotoneSlot::Secondary => self.duo_secondary,
            },
            IconPaintMode::Gradient => self.grad_stops[self.grad_active_stop.min(4)],
        }
    }

    /// Writes a newly picked HSV colour into the active slot and marks it as custom.
    fn set_active_hsv(&mut self, hsv: HsvColor) {
        let opaque = HsvColor::new(hsv.h, hsv.s, hsv.v, 1.0);
        match self.mode {
            IconPaintMode::Solid => {
                self.solid_hsv = opaque;
                self.solid_preset_idx = None;
            }
            IconPaintMode::TwoTone => {
                match self.duo_slot {
                    DuotoneSlot::Primary => self.duo_primary = opaque,
                    DuotoneSlot::Secondary => self.duo_secondary = opaque,
                }
                self.duo_preset_idx = None;
            }
            IconPaintMode::Gradient => {
                let idx = self.grad_active_stop.min(4);
                self.grad_stops[idx] = opaque;
                self.grad_preset_idx = None;
            }
        }
    }

    /// Applies a `ColorField` drag (`SV` square or `Hue` track) to the currently active slot.
    pub(crate) fn handle_cf_drag(
        &mut self,
        base: ActionId,
        action: ActionId,
        rx: f32,
        ry: f32,
    ) -> bool {
        if !(base..base + COLOR_FIELD_ACTIONS).contains(&action) {
            return false;
        }
        let mut st = ColorFieldState {
            color: self.active_hsv(),
            format: self.format,
            open: true,
        };
        if !st.handle_drag(base, eayui_core::Action::from_id(action), rx, ry) {
            return false;
        }
        self.set_active_hsv(st.color);
        true
    }

    /// Applies a `ColorField` click (readout format toggle) if inside `base..base + 48`.
    pub(crate) fn handle_cf_click(&mut self, base: ActionId, action: ActionId) -> bool {
        if !(base..base + COLOR_FIELD_ACTIONS).contains(&action) {
            return false;
        }
        let mut st = ColorFieldState {
            color: self.active_hsv(),
            format: self.format,
            open: true,
        };
        if !st.handle_click(base, eayui_core::Action::from_id(action), &[]) {
            return false;
        }
        self.format = st.format;
        true
    }

    /// Swaps primary and secondary Two-Tone colours.
    pub(crate) fn swap_duotone(&mut self) {
        std::mem::swap(&mut self.duo_primary, &mut self.duo_secondary);
        self.duo_preset_idx = None;
    }

    /// Builds the live [`Gradient`] when `mode == IconPaintMode::Gradient`.
    pub(crate) fn active_gradient(&self) -> Option<Gradient> {
        if self.mode != IconPaintMode::Gradient {
            return None;
        }
        Some(self.gradient_value())
    }

    /// Builds the current custom [`Gradient`] regardless of active mode (for preview bars).
    pub(crate) fn gradient_value(&self) -> Gradient {
        let n = self.grad_count.clamp(2, 5);
        let mut colors = [Rgba::rgba8(0, 0, 0, 0); 5];
        for (c, s) in colors.iter_mut().zip(&self.grad_stops).take(n) {
            *c = s.to_rgba();
        }
        match self.grad_kind {
            IconGradientKind::Linear => Gradient::linear_stops(self.grad_angle_deg, &colors[..n]),
            IconGradientKind::Radial => {
                Gradient::radial_stops([0.5, 0.5], self.grad_radius, &colors[..n])
            }
            IconGradientKind::Conic => Gradient::conic_stops(self.grad_angle_deg, &colors[..n]),
        }
    }

    /// Resolves the primary foreground [`Rgba`] for the active paint mode.
    pub(crate) fn resolve_primary(&self, theme: &EayTheme) -> Rgba {
        match self.mode {
            IconPaintMode::Solid => match self.solid_preset_idx {
                Some(i) => {
                    let p = &ICON_COLOR_PRESETS[i % ICON_COLOR_PRESETS.len()];
                    if let Some(hex) = p.hex_u32 {
                        Rgba::hex(hex)
                    } else if p.use_accent {
                        theme.colors.accent
                    } else {
                        theme.colors.text
                    }
                }
                None => self.solid_hsv.to_rgba(),
            },
            IconPaintMode::TwoTone => self.duo_primary.to_rgba(),
            IconPaintMode::Gradient => self.grad_stops[0].to_rgba(),
        }
    }

    /// Short human-readable summary label shown in the customizer and header.
    pub(crate) fn summary_label(&self) -> String {
        match self.mode {
            IconPaintMode::Solid => match self.solid_preset_idx {
                Some(i) => {
                    let p = &ICON_COLOR_PRESETS[i % ICON_COLOR_PRESETS.len()];
                    if p.hex_u32.is_some() {
                        format!("{} · {}", p.name, p.hex_label)
                    } else {
                        p.name.to_string()
                    }
                }
                None => format!("Custom · {}", hsv_hex_label(self.solid_hsv)),
            },
            IconPaintMode::TwoTone => {
                if let Some(i) = self.duo_preset_idx {
                    format!(
                        "Two-Tone · {}",
                        ICON_DUOTONE_PRESETS[i % ICON_DUOTONE_PRESETS.len()].name
                    )
                } else {
                    format!(
                        "{} / {}",
                        hsv_hex_label(self.duo_primary),
                        hsv_hex_label(self.duo_secondary)
                    )
                }
            }
            IconPaintMode::Gradient => {
                let kind_lbl = self.grad_kind.label();
                let meta = match self.grad_kind {
                    IconGradientKind::Radial => {
                        format!("{}c · {:.0}%", self.grad_count, self.grad_radius * 100.0)
                    }
                    IconGradientKind::Linear | IconGradientKind::Conic => {
                        format!("{}c · {:.0}°", self.grad_count, self.grad_angle_deg)
                    }
                };
                if let Some(i) = self.grad_preset_idx {
                    format!(
                        "{kind_lbl} · {} ({meta})",
                        ICON_GRADIENT_PRESETS[i % ICON_GRADIENT_PRESETS.len()].name
                    )
                } else {
                    format!("{kind_lbl} ({meta})")
                }
            }
        }
    }

    /// Formats the active Gradient as a copyable Rust `Gradient::*` expression.
    pub(crate) fn gradient_rust_expr(&self) -> String {
        let n = self.grad_count.clamp(2, 5);
        let hex_args: Vec<String> = self.grad_stops[..n]
            .iter()
            .map(|hsv| format!("Rgba::hex(0x{:06X})", rgba_to_hex_u32(hsv.to_rgba())))
            .collect();
        let joined = hex_args.join(", ");
        match (self.grad_kind, n) {
            (IconGradientKind::Linear, 2) => {
                format!("Gradient::linear({:.0}.0, {joined})", self.grad_angle_deg)
            }
            (IconGradientKind::Linear, 3) => {
                format!("Gradient::linear_3({:.0}.0, {joined})", self.grad_angle_deg)
            }
            (IconGradientKind::Linear, _) => format!(
                "Gradient::linear_stops({:.0}.0, &[{joined}])",
                self.grad_angle_deg
            ),
            (IconGradientKind::Radial, 2) => {
                format!(
                    "Gradient::radial_at([0.5, 0.5], {:.2}, {joined})",
                    self.grad_radius
                )
            }
            (IconGradientKind::Radial, 3) => {
                format!(
                    "Gradient::radial_3([0.5, 0.5], {:.2}, {joined})",
                    self.grad_radius
                )
            }
            (IconGradientKind::Radial, _) => format!(
                "Gradient::radial_stops([0.5, 0.5], {:.2}, &[{joined}])",
                self.grad_radius
            ),
            (IconGradientKind::Conic, 2) => {
                format!("Gradient::conic({:.0}.0, {joined})", self.grad_angle_deg)
            }
            (IconGradientKind::Conic, 3) => {
                format!("Gradient::conic_3({:.0}.0, {joined})", self.grad_angle_deg)
            }
            (IconGradientKind::Conic, _) => format!(
                "Gradient::conic_stops({:.0}.0, &[{joined}])",
                self.grad_angle_deg
            ),
        }
    }
}
