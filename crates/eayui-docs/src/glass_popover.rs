//! Floating Navbar Liquid Glass Studio popover, live `BoxDecoration` + `LiquidGlass`
//! Rust code exporter, and the overlay glass pass (page surfaces: `glass_surfaces`).

use crate::blocks::{GLASS_PRESETS, KNOBS, RESET, SLIDER, Tune};
use crate::navbar::GLASS_PREF_KEY;
use crate::view_host::{GLASS_BACKDROP_PREF_KEY, GLASS_BACKDROPS};
use crate::{DocsApp, copy_to_clipboard};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Icon, IconKind, LiquidGlass, Slider,
    Switch,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, auto_drag_action, auto_toggle_action, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};
use std::ops::Range;

/// Opens or closes the floating Liquid Glass Studio popover from the Navbar droplet button.
pub(crate) const ACT_TOGGLE_GLASS_POPOVER: ActionId = 56;
/// Dismisses the floating Liquid Glass Studio popover.
pub(crate) const ACT_CLOSE_GLASS_POPOVER: ActionId = 57;
/// Selects one of the 4 optical presets (`Regular`, `Clear`, `Thick`, `Lens`).
pub(crate) const ACT_GLASS_PRESET_BASE: ActionId = 18_940;
/// Copies the live `BoxDecoration::new().liquid_glass(...)` Rust snippet.
pub(crate) const ACT_GLASS_COPY_CODE: ActionId = 18_945;
/// Copies a shareable URL encoding active theme, density, and Liquid Glass tuning.
pub(crate) const ACT_GLASS_COPY_SHARE: ActionId = 18_946;
/// Selects one of the glass-mode page backdrops (`GLASS_BACKDROPS`).
pub(crate) const ACT_GLASS_BACKDROP_BASE: ActionId = 18_950;

/// Generates a copy-ready Rust `BoxDecoration` + `LiquidGlass` snippet reflecting `tune`.
#[must_use]
pub(crate) fn generate_glass_rust_code(preset_idx: usize, tune: Tune, dark: bool) -> String {
    let (_, base, _) = GLASS_PRESETS[preset_idx % GLASS_PRESETS.len()];
    let g = tune.tuned(base.dark(dark), false);
    format!(
        "use eayui_components::{{BoxDecoration, LiquidGlass}};\n\n\
         let dec = BoxDecoration::new()\n\
         \x20   .rounded(18.0)\n\
         \x20   .liquid_glass(LiquidGlass {{\n\
         \x20       refraction: {:.2},\n\
         \x20       depth: {:.2},\n\
         \x20       dispersion: {:.2},\n\
         \x20       blur: {:.2},\n\
         \x20       rim: {:.2},\n\
         \x20       saturation: {:.2},\n\
         \x20       dark: {},\n\
         \x20       ..LiquidGlass::REGULAR\n\
         \x20   }});",
        g.refraction, g.depth, g.dispersion, g.blur, g.rim, g.saturation, g.dark
    )
}

/// Upgrades overlay dialog/drawer/palette cards in `range` into thick tuned Liquid Glass,
/// leaving backdrop scrims intact.
pub(crate) fn glassify_overlay_surfaces(
    arena: &mut UiArena,
    range: Range<usize>,
    theme: &EayTheme,
    tune: Tune,
) {
    let c = &theme.colors;
    let thick = tune.tuned(LiquidGlass::THICK.dark(theme.is_dark()), false);
    for node in &mut arena.nodes[range] {
        if node.style.liquid_glass.is_some() {
            node.style.liquid_glass = Some(tune.tuned(node.style.liquid_glass.unwrap(), false));
            continue;
        }
        let Some(bg) = node.style.bg else {
            continue;
        };
        if bg.a < 0.88 {
            continue;
        }
        if rgba_close(bg, c.surface) || rgba_close(bg, c.elevated) || rgba_close(bg, c.canvas) {
            let has_frame = node.style.border_width > 0.0
                || node.style.shadow_blur > 0.0
                || !node.style.shadows.is_empty();
            if has_frame {
                node.style.liquid_glass = Some(thick);
                node.style.bg = Some(bg.with_alpha(if theme.is_dark() { 0.32 } else { 0.48 }));
            }
        }
    }
}

fn rgba_close(a: eayui_core::Rgba, b: eayui_core::Rgba) -> bool {
    (a.r - b.r).abs() < 0.03 && (a.g - b.g).abs() < 0.03 && (a.b - b.b).abs() < 0.03
}

impl DocsApp {
    /// Handles clicks originating from the Navbar droplet button and floating Glass Studio popover.
    pub(crate) fn handle_glass_popover_action(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_TOGGLE_GLASS_POPOVER => {
                self.nav.glass_popover_open = !self.nav.glass_popover_open;
                self.nav.glass_code_copied = false;
                self.nav.share_url_copied = false;
                true
            }
            ACT_CLOSE_GLASS_POPOVER => {
                self.nav.glass_popover_open = false;
                true
            }
            id if (ACT_GLASS_PRESET_BASE..ACT_GLASS_PRESET_BASE + 4).contains(&id) => {
                let idx = (id - ACT_GLASS_PRESET_BASE) as usize;
                let (_, _, mults) = GLASS_PRESETS[idx];
                self.nav.glass = true;
                self.nav.glass_preset = idx;
                self.pending_glass_tune_cell.set(Some(mults));
                self.nav.glass_code_copied = false;
                self.nav.share_url_copied = false;
                crate::browser_interop::save_pref(GLASS_PREF_KEY, "1");
                true
            }
            id if (ACT_GLASS_BACKDROP_BASE
                ..ACT_GLASS_BACKDROP_BASE + GLASS_BACKDROPS.len() as u64)
                .contains(&id) =>
            {
                let idx = (id - ACT_GLASS_BACKDROP_BASE) as usize;
                self.nav.glass = true;
                self.nav.glass_backdrop = idx;
                self.nav.share_url_copied = false;
                crate::browser_interop::save_pref(GLASS_PREF_KEY, "1");
                crate::browser_interop::save_pref(GLASS_BACKDROP_PREF_KEY, &idx.to_string());
                true
            }
            ACT_GLASS_COPY_CODE => {
                let code = generate_glass_rust_code(
                    self.nav.glass_preset,
                    self.last_tune_cell.get(),
                    self.theme.is_dark(),
                );
                copy_to_clipboard(&code);
                self.nav.glass_code_copied = true;
                true
            }
            ACT_GLASS_COPY_SHARE => {
                let url = self.build_share_url();
                copy_to_clipboard(&url);
                self.nav.share_url_copied = true;
                true
            }
            _ => false,
        }
    }

    /// Renders the floating Liquid Glass Studio popover anchored below the Navbar droplet button.
    pub(crate) fn render_glass_popover(&self, arena: &mut UiArena, tune: Tune) -> Option<NodeId> {
        if !self.nav.glass_popover_open {
            return None;
        }
        let t = &self.theme;
        let c = &t.colors;
        let pop_w = (arena.viewport_width - 24.0).clamp(290.0, 360.0);
        let slider_w = (pop_w - 32.0).max(200.0);

        // Header row: title + status badge + close button
        let drop_ic = Icon::new(IconKind::Droplet)
            .size(15.0)
            .color(c.accent)
            .build(arena, t);
        let title_grp = div()
            .row()
            .items_center()
            .gap(7.0)
            .children([
                drop_ic,
                text_semibold(arena, "Liquid Glass Studio", c.text, 14.0),
                Badge::new(if self.nav.glass { "ON" } else { "OFF" })
                    .tone(if self.nav.glass {
                        BadgeTone::Accent
                    } else {
                        BadgeTone::Neutral
                    })
                    .build(arena, t),
            ])
            .build(arena);
        let close_btn = div()
            .row()
            .w(26.0)
            .h(26.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(
                crate::page_msg::MiscPageMsg::CloseGlassPopover,
            ))
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([title_grp, close_btn])
            .build(arena);

        // Mode toggle + Reset
        let mode_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                Switch::new("App-Wide Liquid Glass", self.nav.glass)
                    .size(eayui_components::ControlSize::Sm)
                    .on_click(crate::Msg::ToggleGlass)
                    .build(arena, t),
                Button::new("Reset")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(eayui_core::Action::from_id(auto_toggle_action(RESET)))
                    .build(arena, t),
            ])
            .build(arena);

        // 4 optical presets
        let preset_btns: Vec<NodeId> = GLASS_PRESETS
            .iter()
            .enumerate()
            .map(|(i, &(name, _, _))| {
                let active = self.nav.glass && self.nav.glass_preset == i;
                let lbl = if active {
                    text_medium(arena, name, c.on_accent, 11.5)
                } else {
                    text(arena, name, c.text_secondary, 11.5)
                };
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .justify_center()
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.accent
                    } else {
                        c.elevated.with_alpha(0.65)
                    })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.hover })
                    .on_click(crate::Msg::from(
                        crate::page_msg::GlassPageMsg::GlassPresetBase((i as u64) as usize),
                    ))
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();
        let presets = div()
            .row()
            .w_full()
            .gap(5.0)
            .children(preset_btns)
            .build(arena);

        // Page backdrop behind the glass
        let backdrop_btns: Vec<NodeId> = GLASS_BACKDROPS
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let active = self.nav.glass && self.nav.glass_backdrop == i;
                // Swatch: the option's two strongest lights.
                let lights = crate::view_host::glass_backdrop_lights(i, t);
                let (a, b) = (lights[0].2, lights[1 % lights.len()].2);
                let swatch = div()
                    .w_full()
                    .h(22.0)
                    .rounded(t.radius.sm)
                    .bg_linear(120.0, c.canvas.lerp(a, 0.75), c.canvas.lerp(b, 0.75))
                    .build(arena);
                let lbl = text(
                    arena,
                    name,
                    if active { c.text } else { c.text_muted },
                    10.0,
                );
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .items_center()
                    .gap(3.0)
                    .p(3.0)
                    .rounded(t.radius.md)
                    .border(
                        1.0,
                        if active {
                            c.accent
                        } else {
                            c.border.with_alpha(0.0)
                        },
                    )
                    .hover_bg(c.hover.with_alpha(0.5))
                    .on_click(crate::Msg::from(
                        crate::page_msg::GlassPageMsg::GlassBackdropBase((i as u64) as usize),
                    ))
                    .children([swatch, text_no_wrap(arena, lbl)])
                    .build(arena)
            })
            .collect();
        let backdrop_row = div()
            .col()
            .w_full()
            .gap(5.0)
            .children([
                text_medium(arena, "Backdrop", c.text_secondary, 11.0),
                div()
                    .row()
                    .w_full()
                    .gap(4.0)
                    .children(backdrop_btns)
                    .build(arena),
            ])
            .build(arena);

        // 6 live tuning sliders
        let mults = tune.multipliers();
        let sliders: Vec<NodeId> = KNOBS
            .iter()
            .enumerate()
            .map(|(i, &(name, min, max, _))| {
                Slider::new(mults[i], min, max)
                    .label(name)
                    .width(slider_w)
                    .on_change(eayui_core::Action::from_id(auto_drag_action(
                        SLIDER + i as u64,
                    )))
                    .build(arena, t)
            })
            .collect();
        let slider_col = div().col().w_full().gap(6.0).children(sliders).build(arena);

        // Live Rust exporter preview
        let rust_code = generate_glass_rust_code(self.nav.glass_preset, tune, t.is_dark());
        let code_lines: Vec<NodeId> = rust_code
            .lines()
            .take(10)
            .map(|line| text_mono(arena, line, c.text_secondary, 10.5))
            .collect();
        let code_box = div()
            .col()
            .w_full()
            .gap(1.5)
            .p(9.0)
            .bg(c
                .canvas
                .with_alpha(if self.nav.glass { 0.65 } else { 0.92 }))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .clip()
            .children(code_lines)
            .build(arena);

        // Copy Rust + Share URL buttons
        let actions = div()
            .row()
            .w_full()
            .gap(6.0)
            .children([
                div()
                    .row()
                    .grow(1.0)
                    .child(
                        Button::new(if self.nav.glass_code_copied {
                            "Copied Rust!"
                        } else {
                            "Copy Rust"
                        })
                        .leading_icon(if self.nav.glass_code_copied {
                            IconKind::Check
                        } else {
                            IconKind::Copy
                        })
                        .variant(ButtonVariant::Primary)
                        .size(ButtonSize::Sm)
                        .on_click(crate::Msg::from(
                            crate::page_msg::GlassPageMsg::GlassCopyCode,
                        ))
                        .build(arena, t),
                    )
                    .build(arena),
                div()
                    .row()
                    .grow(1.0)
                    .child(
                        Button::new(if self.nav.share_url_copied {
                            "Link Copied!"
                        } else {
                            "Share URL"
                        })
                        .leading_icon(if self.nav.share_url_copied {
                            IconKind::Check
                        } else {
                            IconKind::Share
                        })
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(crate::Msg::from(
                            crate::page_msg::GlassPageMsg::GlassCopyShare,
                        ))
                        .build(arena, t),
                    )
                    .build(arena),
            ])
            .build(arena);

        let mut panel = div()
            .col()
            .w(pop_w)
            .p(16.0)
            .gap(11.0)
            .rounded(t.radius.lg)
            .border(1.0, c.border_strong.with_alpha(0.75))
            .box_shadow(t.shadow.lg)
            .blocks_pointer()
            .children([
                header,
                mode_row,
                presets,
                backdrop_row,
                slider_col,
                code_box,
                actions,
            ]);

        panel = if self.nav.glass {
            let g = tune.tuned(LiquidGlass::THICK.dark(t.is_dark()), false);
            panel
                .bg(c.surface.with_alpha(if t.is_dark() { 0.28 } else { 0.45 }))
                .liquid_glass(g)
        } else {
            panel.bg(c.surface)
        };
        let panel = panel.build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .on_click(crate::Msg::from(
                crate::page_msg::MiscPageMsg::CloseGlassPopover,
            ))
            .build(arena);

        let positioned = div()
            .absolute()
            .inset(Some(self.overlay_h() + 8.0), Some(16.0), None, None)
            .child(panel)
            .build(arena);

        Some(
            div()
                .absolute()
                .inset_all(0.0)
                .z_index(190)
                .children([scrim, positioned])
                .build(arena),
        )
    }
}
