//! Shareable URL state encoding & decoding for theme, density, and Liquid Glass tuning.
//!
//! Example: `#/themes?mode=dark&base=slate&accent=3&radius=3&density=compact&glass=1&preset=3&tune=2.10,1.80,3.00,0.65,1.65,1.35`

use crate::blocks::Tune;
use crate::browser_interop::{current_page_base_url, save_pref};
use crate::navbar::GLASS_PREF_KEY;
use crate::themes::advanced::ROW_SPACE;
use crate::themes::{ACCENT_PRESETS, RADIUS_PRESETS};
use crate::{DocsApp, ThemePreset};
use eayui_core::{BaseColor, NamedTheme, ThemeMode};

/// Strips any `?query` parameters from a URL hash fragment before route parsing.
#[must_use]
pub(crate) fn strip_query(hash: &str) -> &str {
    hash.split('?').next().unwrap_or(hash)
}

/// Extracts the query substring after `?` inside a URL hash fragment, if any.
#[must_use]
pub(crate) fn extract_query(hash: &str) -> Option<&str> {
    hash.split_once('?').map(|(_, q)| q)
}

fn parse_base(s: &str) -> Option<BaseColor> {
    BaseColor::ALL
        .iter()
        .copied()
        .find(|b| b.slug().eq_ignore_ascii_case(s))
        .or_else(|| {
            s.parse::<usize>()
                .ok()
                .and_then(|i| BaseColor::ALL.get(i).copied())
        })
}

fn parse_named_theme(s: &str) -> Option<NamedTheme> {
    match s.to_ascii_lowercase().as_str() {
        "ocean" => Some(NamedTheme::Ocean),
        "forest" => Some(NamedTheme::Forest),
        "sunset" => Some(NamedTheme::Sunset),
        "grape" => Some(NamedTheme::Grape),
        "rose" => Some(NamedTheme::Rose),
        "graphite" => Some(NamedTheme::Graphite),
        _ => None,
    }
}

fn density_slug(opt: usize) -> &'static str {
    match opt {
        0 => "compact",
        2 => "comfortable",
        _ => "default",
    }
}

fn parse_density(s: &str) -> Option<usize> {
    match s.to_ascii_lowercase().as_str() {
        "compact" | "0" => Some(0),
        "default" | "1" => Some(1),
        "comfortable" | "2" => Some(2),
        _ => None,
    }
}

impl DocsApp {
    /// Applies one of the 6 curated [`NamedTheme`] recipes to the Theme Studio state.
    pub(crate) fn apply_named_theme(&mut self, named: NamedTheme) {
        let ts = &mut self.theme_studio;
        ts.adv.imported = None;
        ts.base_color = named.base();
        ts.adv.custom_accent = Some(named.accent());
        ts.radius_idx = (0..RADIUS_PRESETS.len())
            .min_by(|&a, &b| {
                let d = |i: usize| (RADIUS_PRESETS[i].base_px - named.radius_px()).abs();
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(3);
        self.radius_idx = ts.radius_idx;
        self.rebuild_theme();
    }

    /// Parses `?mode=...&base=...&accent=...&radius=...&density=...&glass=...&theme=...&tune=...`
    /// from `hash` and applies any recognized overrides cleanly.
    pub(crate) fn apply_url_state(&mut self, hash: &str) {
        let path = strip_query(hash).trim_start_matches('#').trim_matches('/');
        if let Some(slug) = path.strip_prefix("blocks/")
            && let Some(entry) = crate::blocks::catalog::find_block_by_slug(slug)
        {
            self.blocks.selected_block = Some(entry.index);
            self.blocks.cats_open[entry.category.index()] = true;
        } else if path == "blocks" {
            self.blocks.selected_block = None;
        }
        let Some(query) = extract_query(hash) else {
            return;
        };
        let mut theme_changed = false;
        for pair in query.split('&') {
            let Some((k, v)) = pair.split_once('=') else {
                continue;
            };
            match k {
                "mode" => match v {
                    "dark" => {
                        self.theme_studio.set_manual_mode(ThemeMode::Dark);
                        self.preset = ThemePreset::Dark;
                        theme_changed = true;
                    }
                    "light" => {
                        self.theme_studio.set_manual_mode(ThemeMode::Light);
                        self.preset = ThemePreset::Light;
                        theme_changed = true;
                    }
                    _ => {}
                },
                "theme" => {
                    if let Some(named) = parse_named_theme(v) {
                        self.apply_named_theme(named);
                        theme_changed = false;
                    }
                }
                "base" => {
                    if let Some(bc) = parse_base(v) {
                        self.theme_studio.adv.imported = None;
                        self.theme_studio.base_color = bc;
                        theme_changed = true;
                    }
                }
                "accent" => {
                    if let Ok(idx) = v.parse::<usize>() {
                        self.theme_studio.adv.custom_accent = None;
                        self.theme_studio.accent_idx = idx.min(ACCENT_PRESETS.len() - 1);
                        self.accent_idx = self.theme_studio.accent_idx;
                        theme_changed = true;
                    }
                }
                "radius" => {
                    if let Ok(idx) = v.parse::<usize>() {
                        self.theme_studio.radius_idx = idx.min(RADIUS_PRESETS.len() - 1);
                        self.radius_idx = self.theme_studio.radius_idx;
                        theme_changed = true;
                    }
                }
                "density" => {
                    if let Some(d) = parse_density(v) {
                        self.theme_studio.adv.opts[ROW_SPACE] = d;
                        theme_changed = true;
                    }
                }
                "glass" => {
                    let on = matches!(v, "1" | "true" | "on");
                    self.nav.glass = on;
                    save_pref(GLASS_PREF_KEY, if on { "1" } else { "0" });
                }
                "bg" => {
                    if let Ok(i) = v.parse::<usize>() {
                        self.nav.glass_backdrop =
                            i.min(crate::view_host::GLASS_BACKDROPS.len() - 1);
                    }
                }
                "preset" => {
                    if let Ok(p) = v.parse::<usize>() {
                        self.nav.glass_preset = p.min(3);
                    }
                }
                "tune" => {
                    if let Some(mults) = Tune::decode_compact(v) {
                        self.pending_glass_tune_cell.set(Some(mults));
                    }
                }
                _ => {}
            }
        }
        if theme_changed {
            self.apply_theme_from_studio(false);
        }
    }

    /// Builds a full shareable URL capturing route, theme, density, and Liquid Glass tuning.
    #[must_use]
    pub(crate) fn build_share_url(&self) -> String {
        let base_url = current_page_base_url();
        let route = self.route_hash();
        let mode = if self.theme_studio.mode.is_dark() {
            "dark"
        } else {
            "light"
        };
        let base = self.theme_studio.base_color.slug();
        let accent = self.theme_studio.accent_idx;
        let radius = self.theme_studio.radius_idx;
        let density = density_slug(self.theme_studio.adv.opts[ROW_SPACE]);
        let glass = if self.nav.glass { 1 } else { 0 };
        let preset = self.nav.glass_preset;
        let bg = self.nav.glass_backdrop;
        let tune = self.last_tune_cell.get().encode_compact();
        format!(
            "{base_url}{route}?mode={mode}&base={base}&accent={accent}&radius={radius}&density={density}&glass={glass}&bg={bg}&preset={preset}&tune={tune}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Route;

    #[test]
    fn share_url_round_trips_theme_density_and_glass() {
        let mut app = DocsApp::new(Route::Themes);
        app.theme_studio.set_manual_mode(ThemeMode::Light);
        app.theme_studio.base_color = BaseColor::Mist;
        app.theme_studio.accent_idx = 3;
        app.theme_studio.radius_idx = 4;
        app.theme_studio.adv.opts[ROW_SPACE] = 0;
        app.nav.glass = true;
        app.nav.glass_preset = 3;
        app.nav.glass_backdrop = 2;
        let url = app.build_share_url();
        let hash = url.split_once('#').map(|(_, h)| format!("#{h}")).unwrap();

        assert_eq!(DocsApp::parse_hash(&hash), Route::Themes);
        let mut restored = DocsApp::new(Route::Home);
        restored.apply_url_state(&hash);
        assert!(!restored.theme_studio.mode.is_dark());
        assert_eq!(restored.theme_studio.base_color, BaseColor::Mist);
        assert_eq!(restored.theme_studio.accent_idx, 3);
        assert_eq!(restored.theme_studio.radius_idx, 4);
        assert_eq!(restored.theme_studio.adv.opts[ROW_SPACE], 0);
        assert!(restored.nav.glass);
        assert_eq!(restored.nav.glass_preset, 3);
        assert_eq!(restored.nav.glass_backdrop, 2);
    }
}
