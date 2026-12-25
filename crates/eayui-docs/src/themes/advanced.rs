//! Extended Theme Studio tokens: follow-system mode, custom accent hex,
//! `theme.toml` import, and spacing / type / status / shadow / motion / font /
//! chart scales layered on top of the base palette.

use super::state::{ACCENT_PRESETS, RADIUS_PRESETS, ThemeStudioState};
use crate::{DocsApp, FocusedField, ThemePreset};
use eayui_core::theme::contrast::mix;
use eayui_core::{
    ActionId, ColorRole, Easing, EayTheme, FontFamily, FontRegistry, FontWeight, MotionScale,
    NamedTheme, RadiusScale, Result, Rgba, ThemeMode,
};
use winit::keyboard::NamedKey;

/// Appearance → "System": follow the OS / browser colour scheme.
pub(crate) const ACT_TH_MODE_SYSTEM: ActionId = 8500;
/// Focus the custom accent hex field.
pub(crate) const ACT_TH_HEX_FOCUS: ActionId = 8501;
/// Apply the custom accent hex draft.
pub(crate) const ACT_TH_HEX_APPLY: ActionId = 8502;
/// Focus the `theme.toml` import textarea.
pub(crate) const ACT_TH_IMPORT_FOCUS: ActionId = 8503;
/// Parse and apply the `theme.toml` import draft.
pub(crate) const ACT_TH_IMPORT_APPLY: ActionId = 8504;
/// Fill the import draft with the full TOML of the active theme.
pub(crate) const ACT_TH_IMPORT_FILL: ActionId = 8505;
/// Drop the imported theme and return to the studio palette.
pub(crate) const ACT_TH_IMPORT_CLEAR: ActionId = 8506;
/// Replay the motion-token demo.
pub(crate) const ACT_TH_MOTION_REPLAY: ActionId = 8507;
/// Option chips: `ACT_TH_OPT_BASE + row * 16 + option`.
pub(crate) const ACT_TH_OPT_BASE: ActionId = 8520;

pub(crate) const ROW_SPACE: usize = 0;
pub(crate) const ROW_TYPE: usize = 1;
pub(crate) const ROW_SUCCESS: usize = 2;
pub(crate) const ROW_INFO: usize = 5;
pub(crate) const ROW_SHADOW: usize = 6;
pub(crate) const ROW_MOTION: usize = 7;
pub(crate) const ROW_FAMILY: usize = 8;
pub(crate) const ROW_LINE: usize = 9;
pub(crate) const ROW_WEIGHT: usize = 10;
pub(crate) const ROW_CHART: usize = 11;
pub(crate) const ROWS: usize = 12;

/// Chip labels per row. Index `DEFAULT_OPTS[row]` always means "keep the base value".
pub(crate) const ROW_OPTIONS: [&[&str]; ROWS] = [
    &["Compact", "Default", "Comfortable"],
    &["Small", "Default", "Large"],
    &["Theme", "Emerald", "Green", "Teal", "Lime"],
    &["Theme", "Amber", "Yellow", "Orange", "Peach"],
    &["Theme", "Red", "Rose", "Crimson", "Ruby"],
    &["Theme", "Blue", "Sky", "Indigo", "Cyan"],
    &["None", "Soft", "Default", "Deep"],
    &["Instant", "Snappy", "Default", "Relaxed", "Playful"],
    &["Manrope", "JetBrains Mono", "Geist (sans)"],
    &["1.25", "1.35", "1.5", "1.65"],
    &["Medium", "Semibold", "Bold"],
    &["Theme", "Accent", "Ocean", "Sunset", "Mono"],
];

/// Row titles shown in the studio.
pub(crate) const ROW_TITLES: [&str; ROWS] = [
    "Spacing (space.*)",
    "Type size (type_scale.*)",
    "Success",
    "Warning",
    "Danger",
    "Info",
    "Shadows (shadow.sm/md/lg)",
    "Motion (motion.*)",
    "UI font (font.ui_family)",
    "Line height (font.line_height)",
    "Heading weight (font.heading_weight)",
    "Chart palette (colors.chart)",
];

/// Identity option per row (keeps the base theme's value).
pub(crate) const DEFAULT_OPTS: [usize; ROWS] = [1, 1, 0, 0, 0, 0, 2, 2, 0, 1, 1, 0];

/// Swatches for the Success / Warning / Danger / Info rows (option `i` → index `i - 1`).
pub(crate) const STATUS_SWATCHES: [[u32; 4]; 4] = [
    [0x10B981, 0x22C55E, 0x14B8A6, 0x84CC16],
    [0xF59E0B, 0xEAB308, 0xF97316, 0xFB923C],
    [0xEF4444, 0xF43F5E, 0xDC2626, 0xE11D48],
    [0x3B82F6, 0x0EA5E9, 0x6366F1, 0x06B6D4],
];
const STATUS_ROLES: [ColorRole; 4] = [
    ColorRole::Success,
    ColorRole::Warning,
    ColorRole::Danger,
    ColorRole::Info,
];
const SPACE_K: [f32; 3] = [0.75, 1.0, 1.25];
const TYPE_K: [f32; 3] = [0.92, 1.0, 1.1];
const SHADOW_K: [f32; 4] = [0.0, 0.5, 1.0, 1.6];
const LINE_H: [f32; 4] = [1.25, 1.35, 1.5, 1.65];

/// The font of the docs, see `assets/fonts`. Apps start with Geist.
const DOCS_FONT: FontFamily = FontFamily::Named("Manrope");

/// Adds the files of [`DOCS_FONT`], one for each weight.
pub(crate) fn register_docs_font(fonts: &mut FontRegistry<'_>) -> Result<()> {
    let files: [&[u8]; 4] = [
        include_bytes!("../../assets/fonts/Manrope-Regular.ttf"),
        include_bytes!("../../assets/fonts/Manrope-Medium.ttf"),
        include_bytes!("../../assets/fonts/Manrope-SemiBold.ttf"),
        include_bytes!("../../assets/fonts/Manrope-Bold.ttf"),
    ];
    files
        .into_iter()
        .try_for_each(|file| fonts.register("Manrope", file))
}

/// Extended studio state, persisted alongside the base studio prefs.
#[derive(Debug, Clone)]
pub(crate) struct AdvancedTheme {
    pub(crate) follow_system: bool,
    pub(crate) system_dark: Option<bool>,
    pub(crate) custom_accent: Option<Rgba>,
    pub(crate) hex_draft: String,
    pub(crate) hex_error: bool,
    pub(crate) import_draft: String,
    pub(crate) import_error: Option<String>,
    /// shortcut: imported themes live for the session only, persist the TOML if users ask.
    pub(crate) imported: Option<EayTheme>,
    pub(crate) opts: [usize; ROWS],
    pub(crate) motion_replay: u64,
}

impl Default for AdvancedTheme {
    fn default() -> Self {
        Self {
            follow_system: false,
            system_dark: None,
            custom_accent: None,
            hex_draft: String::new(),
            hex_error: false,
            import_draft: String::new(),
            import_error: None,
            imported: None,
            opts: DEFAULT_OPTS,
            motion_replay: 0,
        }
    }
}

/// Encodes `follow:opt.opt…:hex` for `localStorage`.
pub(crate) fn encode_adv(a: &AdvancedTheme) -> String {
    let opts: Vec<String> = a.opts.iter().map(usize::to_string).collect();
    let hex = a.custom_accent.map_or("-".to_owned(), Rgba::to_hex_string);
    format!("{}:{}:{hex}", u8::from(a.follow_system), opts.join("."))
}

/// Restores fields written by [`encode_adv`]; unknown / missing parts keep defaults.
pub(crate) fn decode_adv(raw: &str, a: &mut AdvancedTheme) {
    let mut parts = raw.split(':');
    a.follow_system = parts.next() == Some("1");
    if let Some(opts) = parts.next() {
        for (row, v) in opts.split('.').enumerate().take(ROWS) {
            if let Ok(v) = v.parse::<usize>()
                && v < ROW_OPTIONS[row].len()
            {
                a.opts[row] = v;
            }
        }
    }
    a.custom_accent = parts.next().and_then(|h| Rgba::parse_hex(h).ok());
}

/// Builds the live docs theme from every studio control.
pub(crate) fn studio_theme(ts: &ThemeStudioState) -> EayTheme {
    let a = &ts.adv;
    let base = a
        .imported
        .unwrap_or_else(|| EayTheme::from_base_color(ts.base_color, ts.mode));
    let mut b = base.to_builder();
    if a.imported.is_none() {
        let radius = RADIUS_PRESETS[ts.radius_idx.min(RADIUS_PRESETS.len() - 1)];
        b = b.radius(RadiusScale::from_base(radius.base_px));
    }
    let accent = ACCENT_PRESETS[ts.accent_idx.min(ACCENT_PRESETS.len() - 1)];
    if let Some(acc) = a.custom_accent {
        b = b.accent(acc).color(ColorRole::FocusRing, acc);
    } else if let Some((acc, on_acc)) = accent.override_hex {
        b = b
            .accent_hex(acc)
            .color_hex(ColorRole::OnAccent, on_acc)
            .color_hex(ColorRole::FocusRing, acc);
    }
    let mut t = b.build().unwrap_or(base);
    // A named-theme chip sets base + accent; also carry its chart palette.
    if a.imported.is_none()
        && let Some(&n) = NamedTheme::ALL
            .iter()
            .find(|n| n.base() == ts.base_color && a.custom_accent == Some(n.accent()))
    {
        t.colors.chart = EayTheme::named(n, ts.mode).colors.chart;
    }
    apply_scales(&mut t, &a.opts);
    t
}

fn apply_scales(t: &mut EayTheme, o: &[usize; ROWS]) {
    let k = SPACE_K[o[ROW_SPACE].min(2)];
    let s = &mut t.space;
    for v in [
        &mut s.xs, &mut s.sm, &mut s.md, &mut s.lg, &mut s.xl, &mut s.xxl,
    ] {
        *v = (*v * k).round();
    }
    let k = TYPE_K[o[ROW_TYPE].min(2)];
    let ty = &mut t.type_scale;
    for v in [
        &mut ty.caption,
        &mut ty.small,
        &mut ty.body,
        &mut ty.label,
        &mut ty.heading,
        &mut ty.title,
    ] {
        *v = (*v * k * 2.0).round() / 2.0;
    }
    for (i, role) in STATUS_ROLES.iter().enumerate() {
        let opt = o[ROW_SUCCESS + i];
        if opt > 0 {
            *t.colors.get_mut(*role) = Rgba::hex(STATUS_SWATCHES[i][opt - 1]);
        }
    }
    let k = SHADOW_K[o[ROW_SHADOW].min(3)];
    for sh in [&mut t.shadow.sm, &mut t.shadow.md, &mut t.shadow.lg] {
        sh.color = sh.color.with_alpha((sh.color.a * k).min(1.0));
    }
    t.motion = match o[ROW_MOTION] {
        0 => motion(0, 0, 0, Easing::Linear),
        1 => motion(100, 180, 280, Easing::EaseOut),
        3 => motion(220, 380, 600, Easing::EaseInOut),
        4 => motion(160, 320, 480, Easing::EaseOutBack),
        _ => t.motion,
    };
    match o[ROW_FAMILY] {
        // An imported theme brings its own font.
        0 if t.font.ui_family == FontFamily::Sans => t.font.ui_family = DOCS_FONT,
        1 => t.font.ui_family = FontFamily::Mono,
        2 => t.font.ui_family = FontFamily::Sans,
        _ => {}
    }
    if o[ROW_LINE] != DEFAULT_OPTS[ROW_LINE] {
        t.font.line_height = LINE_H[o[ROW_LINE].min(3)];
    }
    match o[ROW_WEIGHT] {
        0 => t.font.heading_weight = FontWeight::Medium,
        2 => t.font.heading_weight = FontWeight::Bold,
        _ => {}
    }
    let c = t.colors;
    let hexes = |h: [u32; 5]| h.map(Rgba::hex);
    match o[ROW_CHART] {
        1 => {
            t.colors.chart = [
                c.accent,
                mix(c.accent, c.canvas, 0.3),
                mix(c.accent, c.text, 0.35),
                mix(c.accent, c.canvas, 0.55),
                mix(c.accent, c.text, 0.65),
            ];
        }
        2 => t.colors.chart = hexes([0x0EA5E9, 0x06B6D4, 0x3B82F6, 0x6366F1, 0x14B8A6]),
        3 => t.colors.chart = hexes([0xF97316, 0xEF4444, 0xF59E0B, 0xEC4899, 0xA855F7]),
        4 => {
            t.colors.chart = [
                c.text,
                c.text_secondary,
                c.text_muted,
                c.border_strong,
                c.border,
            ];
        }
        _ => {}
    }
}

const fn motion(fast_ms: u32, normal_ms: u32, slow_ms: u32, easing: Easing) -> MotionScale {
    MotionScale {
        fast_ms,
        normal_ms,
        slow_ms,
        easing,
    }
}

impl DocsApp {
    /// Handles the extended studio actions (`8500..8712`).
    pub(crate) fn handle_theme_advanced_actions(&mut self, id: ActionId) -> bool {
        let opt_end = ACT_TH_OPT_BASE + (ROWS * 16) as ActionId;
        match id {
            ACT_TH_MODE_SYSTEM => {
                self.theme_studio.adv.follow_system = true;
                self.theme_studio.adv.imported = None;
                if let Some(dark) = self.theme_studio.adv.system_dark {
                    self.set_studio_mode(dark);
                }
                self.rebuild_theme();
            }
            ACT_TH_HEX_FOCUS => {
                self.focused_field = Some(FocusedField::ThemeAccentHex);
                if self.theme_studio.adv.hex_draft.is_empty() {
                    self.theme_studio.adv.hex_draft = "#".into();
                }
            }
            ACT_TH_HEX_APPLY => self.apply_accent_hex(),
            ACT_TH_IMPORT_FOCUS => self.focused_field = Some(FocusedField::ThemeImport),
            ACT_TH_IMPORT_APPLY => self.apply_theme_import(),
            ACT_TH_IMPORT_FILL => {
                self.theme_studio.adv.import_draft = self.theme_export_snippet(1);
                self.theme_studio.adv.import_error = None;
            }
            ACT_TH_IMPORT_CLEAR => {
                self.theme_studio.adv.imported = None;
                self.theme_studio.adv.import_error = None;
                self.rebuild_theme();
            }
            ACT_TH_MOTION_REPLAY => self.theme_studio.adv.motion_replay += 1,
            id if (ACT_TH_OPT_BASE..opt_end).contains(&id) => {
                let off = (id - ACT_TH_OPT_BASE) as usize;
                let (row, opt) = (off / 16, off % 16);
                if opt < ROW_OPTIONS[row].len() {
                    self.theme_studio.adv.opts[row] = opt;
                    self.rebuild_theme();
                }
            }
            _ => return false,
        }
        true
    }

    /// Receives the OS / browser colour scheme; re-themes when "System" is active.
    pub(crate) fn handle_system_theme(&mut self, dark: bool) {
        self.theme_studio.adv.system_dark = Some(dark);
        if self.theme_studio.adv.follow_system && self.theme_studio.mode.is_dark() != dark {
            self.set_studio_mode(dark);
            self.rebuild_theme();
        }
    }

    fn set_studio_mode(&mut self, dark: bool) {
        self.theme_studio.mode = if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        self.preset = if dark {
            ThemePreset::Dark
        } else {
            ThemePreset::Light
        };
    }

    fn apply_accent_hex(&mut self) {
        let adv = &mut self.theme_studio.adv;
        match Rgba::parse_hex(adv.hex_draft.trim()) {
            Ok(c) => {
                adv.custom_accent = Some(c.with_alpha(1.0));
                adv.hex_error = false;
                self.focused_field = None;
                self.rebuild_theme();
            }
            Err(_) => adv.hex_error = true,
        }
    }

    fn apply_theme_import(&mut self) {
        match EayTheme::from_toml_str(&self.theme_studio.adv.import_draft) {
            Ok(theme) => {
                let ts = &mut self.theme_studio;
                ts.adv.imported = Some(theme);
                ts.adv.import_error = None;
                ts.adv.custom_accent = None;
                ts.adv.follow_system = false;
                ts.adv.opts = DEFAULT_OPTS;
                ts.accent_idx = 0;
                self.accent_idx = 0;
                self.focused_field = None;
                let dark = theme.is_dark();
                self.set_studio_mode(dark);
                self.rebuild_theme();
            }
            Err(e) => self.theme_studio.adv.import_error = Some(e.to_string()),
        }
    }

    /// Typed text for the studio fields. Returns `true` when consumed.
    pub(crate) fn theme_text_input(&mut self, s: &str) -> bool {
        let adv = &mut self.theme_studio.adv;
        match self.focused_field {
            Some(FocusedField::ThemeAccentHex) => {
                for ch in s.chars().filter(|c| c.is_ascii_hexdigit() || *c == '#') {
                    if adv.hex_draft.len() < 9 {
                        adv.hex_draft.push(ch);
                    }
                }
                adv.hex_error = false;
                true
            }
            Some(FocusedField::ThemeImport) => {
                adv.import_draft
                    .push_str(&s.replace("\r\n", "\n").replace('\r', "\n"));
                true
            }
            _ => false,
        }
    }

    /// Named keys for the studio fields. Returns `true` when consumed.
    pub(crate) fn theme_key_named(&mut self, key: NamedKey) -> bool {
        let field = self.focused_field;
        let adv = &mut self.theme_studio.adv;
        match (field, key) {
            (Some(FocusedField::ThemeAccentHex), NamedKey::Backspace) => {
                adv.hex_draft.pop();
            }
            (Some(FocusedField::ThemeAccentHex), NamedKey::Enter) => self.apply_accent_hex(),
            (Some(FocusedField::ThemeImport), NamedKey::Backspace) => {
                adv.import_draft.pop();
            }
            (Some(FocusedField::ThemeImport), NamedKey::Enter) => adv.import_draft.push('\n'),
            (Some(FocusedField::ThemeAccentHex | FocusedField::ThemeImport), NamedKey::Escape) => {
                self.focused_field = None;
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_opts_should_keep_base_theme() {
        let ts = ThemeStudioState::default();
        let mut plain = EayTheme::from_base_color(ts.base_color, ts.mode);
        plain.radius = studio_theme(&ts).radius;
        plain.font.ui_family = DOCS_FONT;
        assert_eq!(studio_theme(&ts), plain);
    }

    #[test]
    fn options_should_change_tokens() {
        let mut ts = ThemeStudioState::default();
        ts.adv.opts[ROW_INFO] = 3;
        ts.adv.opts[ROW_SHADOW] = 0;
        ts.adv.opts[ROW_FAMILY] = 1;
        ts.adv.opts[ROW_CHART] = 2;
        ts.adv.custom_accent = Some(Rgba::hex(0x3E63DD));
        let t = studio_theme(&ts);
        assert_eq!(t.colors.info, Rgba::hex(0x6366F1));
        assert_eq!(t.shadow.md.color.a, 0.0);
        assert_eq!(t.font.ui_family, FontFamily::Mono);
        assert_eq!(t.colors.chart[0], Rgba::hex(0x0EA5E9));
        assert_eq!(t.colors.accent, Rgba::hex(0x3E63DD));
    }

    #[test]
    fn adv_prefs_should_roundtrip() {
        let mut a = AdvancedTheme {
            follow_system: true,
            custom_accent: Some(Rgba::hex(0x3E63DD)),
            ..AdvancedTheme::default()
        };
        a.opts[ROW_MOTION] = 4;
        let mut back = AdvancedTheme::default();
        decode_adv(&encode_adv(&a), &mut back);
        assert!(back.follow_system);
        assert_eq!(back.opts, a.opts);
        assert_eq!(back.custom_accent, a.custom_accent);
    }
}
