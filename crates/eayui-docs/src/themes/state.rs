//! State, presets, and action IDs for the `/themes` Visual Studio & Theming docs.

use eayui_core::{ActionId, BaseColor, Rgba, ThemeMode};

/// Switches the active theme polarity to Dark mode.
pub(crate) const ACT_TH_MODE_DARK: ActionId = 5400;
/// Switches the active theme polarity to Light mode.
pub(crate) const ACT_TH_MODE_LIGHT: ActionId = 5401;
/// Resets Base Color, Accent, and Radius back to defaults.
pub(crate) const ACT_TH_RESET: ActionId = 5402;
/// Base action for the 7 shadcn base colours (`5410..5417`).
pub(crate) const ACT_TH_BASE_COLOR_BASE: ActionId = 5410;
/// Base action for the 8 brand accent swatches (`5420..5428`).
pub(crate) const ACT_TH_ACCENT_BASE: ActionId = 5420;
/// Base action for the 6 `--radius` presets (`5430..5436`).
pub(crate) const ACT_TH_RADIUS_BASE: ActionId = 5430;
/// Base action for the customizer export tabs (`Rust | TOML | CSS`).
pub(crate) const ACT_TH_EXPORT_TAB_BASE: ActionId = 5440;
/// Copies the currently selected export snippet.
pub(crate) const ACT_TH_COPY_EXPORT: ActionId = 5445;
/// Expands/collapses the Default Theme Scaffold collapsible wrapper.
pub(crate) const ACT_TH_SCAFFOLD_TOGGLE: ActionId = 5446;
/// Base action for the scaffold format tabs (`Rust | TOML | CSS`).
pub(crate) const ACT_TH_SCAFFOLD_TAB_BASE: ActionId = 5447;
/// Copies the full Default Theme Scaffold.
pub(crate) const ACT_TH_COPY_SCAFFOLD: ActionId = 5451;
/// Toggles the interactive preview switch.
pub(crate) const ACT_TH_PREVIEW_SWITCH: ActionId = 5460;
/// Toggles the interactive preview checkbox.
pub(crate) const ACT_TH_PREVIEW_CHECK: ActionId = 5461;
/// Base action for the live preview chart/card tabs.
pub(crate) const ACT_TH_PREVIEW_TAB_BASE: ActionId = 5462;
/// Increments the interactive button click counter in the preview card.
pub(crate) const ACT_TH_PREVIEW_BTN_CLICK: ActionId = 5466;
/// Base action for the mini sidebar token preview items (`5470..5474`).
pub(crate) const ACT_TH_PREVIEW_SIDEBAR_BASE: ActionId = 5470;
/// Base action for WCAG contrast inspector foreground token picker (`5475..5481`).
pub(crate) const ACT_TH_WCAG_FG_BASE: ActionId = 5475;
/// Base action for WCAG contrast inspector background token picker (`5482..5487`).
pub(crate) const ACT_TH_WCAG_BG_BASE: ActionId = 5482;

/// Metadata for an accent preset selectable in the Theme Studio.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AccentPreset {
    pub(crate) name: &'static str,
    pub(crate) swatch: Rgba,
    /// `(accent_hex, on_accent_hex)` or `None` to inherit the base colour's monochrome primary.
    pub(crate) override_hex: Option<(&'static str, &'static str)>,
}

/// Curated accent colour presets (0 = Base Monochrome Default).
pub(crate) const ACCENT_PRESETS: [AccentPreset; 8] = [
    AccentPreset {
        name: "Default",
        swatch: Rgba::hex(0xFAFAFA),
        override_hex: None,
    },
    AccentPreset {
        name: "Blue",
        swatch: Rgba::hex(0x3B82F6),
        override_hex: Some(("#3B82F6", "#FFFFFF")),
    },
    AccentPreset {
        name: "Violet",
        swatch: Rgba::hex(0x8B5CF6),
        override_hex: Some(("#8B5CF6", "#FFFFFF")),
    },
    AccentPreset {
        name: "Emerald",
        swatch: Rgba::hex(0x10B981),
        override_hex: Some(("#10B981", "#09090B")),
    },
    AccentPreset {
        name: "Rose",
        swatch: Rgba::hex(0xF43F5E),
        override_hex: Some(("#F43F5E", "#FFFFFF")),
    },
    AccentPreset {
        name: "Amber",
        swatch: Rgba::hex(0xF59E0B),
        override_hex: Some(("#F59E0B", "#09090B")),
    },
    AccentPreset {
        name: "Orange",
        swatch: Rgba::hex(0xF97316),
        override_hex: Some(("#F97316", "#FFFFFF")),
    },
    AccentPreset {
        name: "Cyan",
        swatch: Rgba::hex(0x06B6D4),
        override_hex: Some(("#06B6D4", "#09090B")),
    },
];

/// Metadata for a `--radius` base scale preset.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RadiusPreset {
    pub(crate) label: &'static str,
    pub(crate) css_rem: &'static str,
    pub(crate) base_px: f32,
}

/// Six proportional `--radius` presets matching shadcn's single-source radius scale.
pub(crate) const RADIUS_PRESETS: [RadiusPreset; 6] = [
    RadiusPreset {
        label: "0",
        css_rem: "0rem",
        base_px: 0.0,
    },
    RadiusPreset {
        label: "0.3",
        css_rem: "0.3rem",
        base_px: 5.0,
    },
    RadiusPreset {
        label: "0.5",
        css_rem: "0.5rem",
        base_px: 8.0,
    },
    RadiusPreset {
        label: "0.625",
        css_rem: "0.625rem",
        base_px: 10.0,
    },
    RadiusPreset {
        label: "0.75",
        css_rem: "0.75rem",
        base_px: 12.0,
    },
    RadiusPreset {
        label: "1.0",
        css_rem: "1.0rem",
        base_px: 16.0,
    },
];

/// Interactive state for the `/themes` Visual Theme Studio & Documentation page.
#[derive(Debug, Clone)]
pub(crate) struct ThemeStudioState {
    pub(crate) mode: ThemeMode,
    pub(crate) base_color: BaseColor,
    pub(crate) accent_idx: usize,
    pub(crate) radius_idx: usize,
    pub(crate) export_tab: usize,
    pub(crate) copied_export: bool,
    pub(crate) scaffold_open: bool,
    pub(crate) scaffold_tab: usize,
    pub(crate) copied_scaffold: bool,
    pub(crate) preview_switch_on: bool,
    pub(crate) preview_checked: bool,
    pub(crate) preview_tab: usize,
    pub(crate) preview_clicks: usize,
    pub(crate) preview_sidebar_idx: usize,
    pub(crate) wcag_fg_idx: usize,
    pub(crate) wcag_bg_idx: usize,
}

impl Default for ThemeStudioState {
    fn default() -> Self {
        Self {
            mode: ThemeMode::Dark,
            base_color: BaseColor::Zinc,
            accent_idx: 0,
            radius_idx: 3, // 0.625rem (10px) default
            export_tab: 0,
            copied_export: false,
            scaffold_open: false,
            scaffold_tab: 0,
            copied_scaffold: false,
            preview_switch_on: true,
            preview_checked: true,
            preview_tab: 0,
            preview_clicks: 0,
            preview_sidebar_idx: 0,
            wcag_fg_idx: 0,
            wcag_bg_idx: 1,
        }
    }
}
