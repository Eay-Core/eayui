//! State, presets, and action IDs for the `/themes` Visual Studio & Theming docs.

use eayui_core::{ActionId, BaseColor, Rgba, ThemeMode};

/// Switches the active theme polarity to Dark mode.
pub(crate) const ACT_TH_MODE_DARK: ActionId = 8400;
/// Switches the active theme polarity to Light mode.
pub(crate) const ACT_TH_MODE_LIGHT: ActionId = 8401;
/// Resets Base Color, Accent, and Radius back to defaults.
pub(crate) const ACT_TH_RESET: ActionId = 8402;
/// Base action for the 7 base colours (`8410..8417`).
pub(crate) const ACT_TH_BASE_COLOR_BASE: ActionId = 8410;
/// Base action for the 8 brand accent swatches (`8420..8428`).
pub(crate) const ACT_TH_ACCENT_BASE: ActionId = 8420;
/// Base action for the 6 `--radius` presets (`8430..8436`).
pub(crate) const ACT_TH_RADIUS_BASE: ActionId = 8430;
/// Base action for the customizer export tabs (`Rust | TOML | CSS`).
pub(crate) const ACT_TH_EXPORT_TAB_BASE: ActionId = 8440;
/// Copies the currently selected export snippet.
pub(crate) const ACT_TH_COPY_EXPORT: ActionId = 8445;
/// Expands/collapses the Default Theme Scaffold collapsible wrapper.
pub(crate) const ACT_TH_SCAFFOLD_TOGGLE: ActionId = 8446;
/// Base action for the scaffold format tabs (`Rust | TOML | CSS`).
pub(crate) const ACT_TH_SCAFFOLD_TAB_BASE: ActionId = 8447;
/// Copies the full Default Theme Scaffold.
pub(crate) const ACT_TH_COPY_SCAFFOLD: ActionId = 8451;
/// Selects the theme switch transition effect (`0=Fade, 1=Radial, 2=Curtain, 3=Iris, 4=Instant`, `8452..8457`).
pub(crate) const ACT_TH_TRANSITION_BASE: ActionId = 8452;
/// Toggles the interactive preview switch.
pub(crate) const ACT_TH_PREVIEW_SWITCH: ActionId = 8460;
/// Toggles the interactive preview checkbox.
pub(crate) const ACT_TH_PREVIEW_CHECK: ActionId = 8461;
/// Base action for the live preview chart/card tabs.
pub(crate) const ACT_TH_PREVIEW_TAB_BASE: ActionId = 8462;
/// Increments the interactive button click counter in the preview card.
pub(crate) const ACT_TH_PREVIEW_BTN_CLICK: ActionId = 8466;
/// Base action for the mini sidebar token preview items (`8470..8474`).
pub(crate) const ACT_TH_PREVIEW_SIDEBAR_BASE: ActionId = 8470;
/// Base action for WCAG contrast inspector foreground token picker (`8475..8481`).
pub(crate) const ACT_TH_WCAG_FG_BASE: ActionId = 8475;
/// Base action for WCAG contrast inspector background token picker (`8482..8487`).
pub(crate) const ACT_TH_WCAG_BG_BASE: ActionId = 8482;
/// Apply one of the six core `NamedTheme` recipes (`8490..8496`).
pub(crate) const ACT_TH_NAMED_BASE: ActionId = 8490;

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
    /// Theme switch animation style (`0=Fade, 1=Radial, 2=Curtain, 3=Iris, 4=Instant`).
    pub(crate) transition_style: u8,
    /// Extended token controls (system mode, custom accent, import, scales).
    pub(crate) adv: super::advanced::AdvancedTheme,
}

impl ThemeStudioState {
    /// Sets an explicit Dark / Light mode, leaving "System" and any imported theme.
    pub(crate) fn set_manual_mode(&mut self, mode: ThemeMode) {
        self.adv.follow_system = false;
        self.adv.imported = None;
        self.mode = mode;
    }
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
            transition_style: 1, // Radial wave default
            adv: super::advanced::AdvancedTheme::default(),
        }
    }
}
