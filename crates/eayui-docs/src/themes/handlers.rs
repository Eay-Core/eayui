//! Action handlers for the `/themes` Visual Studio & interactive preview widgets.

use super::state::*;
use crate::{DocsApp, ThemePreset, copy_to_clipboard};
use eayui_core::{ActionId, BaseColor, NamedTheme, ThemeMode};

impl DocsApp {
    /// Handles all `/themes` page actions (`8400..8500`). Returns `true` if handled.
    pub(crate) fn handle_theme_studio_actions(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_TH_MODE_DARK => {
                self.theme_studio.adv.follow_system = false;
                self.theme_studio.adv.imported = None;
                self.theme_studio.mode = ThemeMode::Dark;
                self.preset = ThemePreset::Dark;
                self.rebuild_theme();
            }
            ACT_TH_MODE_LIGHT => {
                self.theme_studio.adv.follow_system = false;
                self.theme_studio.adv.imported = None;
                self.theme_studio.mode = ThemeMode::Light;
                self.preset = ThemePreset::Light;
                self.rebuild_theme();
            }
            ACT_TH_RESET => {
                let keep_open = self.theme_studio.scaffold_open;
                self.theme_studio = ThemeStudioState {
                    scaffold_open: keep_open,
                    ..ThemeStudioState::default()
                };
                self.preset = ThemePreset::Dark;
                self.accent_idx = 0;
                self.radius_idx = 3;
                self.rebuild_theme();
            }
            id if (ACT_TH_NAMED_BASE..ACT_TH_NAMED_BASE + 6).contains(&id) => {
                let n = NamedTheme::ALL[(id - ACT_TH_NAMED_BASE) as usize];
                let ts = &mut self.theme_studio;
                ts.adv.imported = None;
                ts.base_color = n.base();
                ts.adv.custom_accent = Some(n.accent());
                // Snap to the closest studio radius chip.
                ts.radius_idx = (0..RADIUS_PRESETS.len())
                    .min_by(|&a, &b| {
                        let d = |i: usize| (RADIUS_PRESETS[i].base_px - n.radius_px()).abs();
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap_or(3);
                self.radius_idx = ts.radius_idx;
                self.rebuild_theme();
            }
            id if (ACT_TH_BASE_COLOR_BASE..ACT_TH_BASE_COLOR_BASE + 7).contains(&id) => {
                let idx = (id - ACT_TH_BASE_COLOR_BASE) as usize;
                if let Some(&bc) = BaseColor::ALL.get(idx) {
                    self.theme_studio.adv.imported = None;
                    self.theme_studio.base_color = bc;
                    self.rebuild_theme();
                }
            }
            id if (ACT_TH_ACCENT_BASE..ACT_TH_ACCENT_BASE + 8).contains(&id) => {
                let idx = (id - ACT_TH_ACCENT_BASE) as usize;
                self.theme_studio.adv.custom_accent = None;
                self.theme_studio.accent_idx = idx.min(ACCENT_PRESETS.len() - 1);
                self.accent_idx = self.theme_studio.accent_idx;
                self.rebuild_theme();
            }
            id if (ACT_TH_RADIUS_BASE..ACT_TH_RADIUS_BASE + 6).contains(&id) => {
                let idx = (id - ACT_TH_RADIUS_BASE) as usize;
                self.theme_studio.radius_idx = idx.min(RADIUS_PRESETS.len() - 1);
                self.radius_idx = self.theme_studio.radius_idx;
                self.rebuild_theme();
            }
            id if (ACT_TH_TRANSITION_BASE..ACT_TH_TRANSITION_BASE + 5).contains(&id) => {
                let style = (id - ACT_TH_TRANSITION_BASE) as u8;
                self.theme_studio.transition_style = style;
                if style != 4 {
                    self.theme_pulse_gen = self.theme_pulse_gen.wrapping_add(1);
                }
            }
            id if (ACT_TH_EXPORT_TAB_BASE..ACT_TH_EXPORT_TAB_BASE + 3).contains(&id) => {
                self.theme_studio.export_tab = (id - ACT_TH_EXPORT_TAB_BASE) as usize;
                self.theme_studio.copied_export = false;
            }
            ACT_TH_COPY_EXPORT => {
                let snippet = self.theme_export_snippet(self.theme_studio.export_tab);
                copy_to_clipboard(&snippet);
                self.theme_studio.copied_export = true;
            }
            ACT_TH_SCAFFOLD_TOGGLE => {
                self.theme_studio.scaffold_open = !self.theme_studio.scaffold_open;
            }
            id if (ACT_TH_SCAFFOLD_TAB_BASE..ACT_TH_SCAFFOLD_TAB_BASE + 3).contains(&id) => {
                self.theme_studio.scaffold_tab = (id - ACT_TH_SCAFFOLD_TAB_BASE) as usize;
                self.theme_studio.copied_scaffold = false;
            }
            ACT_TH_COPY_SCAFFOLD => {
                let snippet = self.theme_scaffold_snippet(self.theme_studio.scaffold_tab);
                copy_to_clipboard(&snippet);
                self.theme_studio.copied_scaffold = true;
            }
            ACT_TH_PREVIEW_SWITCH => {
                self.theme_studio.preview_switch_on = !self.theme_studio.preview_switch_on;
            }
            ACT_TH_PREVIEW_CHECK => {
                self.theme_studio.preview_checked = !self.theme_studio.preview_checked;
            }
            id if (ACT_TH_PREVIEW_TAB_BASE..ACT_TH_PREVIEW_TAB_BASE + 3).contains(&id) => {
                self.theme_studio.preview_tab = (id - ACT_TH_PREVIEW_TAB_BASE) as usize;
            }
            ACT_TH_PREVIEW_BTN_CLICK => {
                self.theme_studio.preview_clicks += 1;
            }
            id if (ACT_TH_PREVIEW_SIDEBAR_BASE..ACT_TH_PREVIEW_SIDEBAR_BASE + 4).contains(&id) => {
                self.theme_studio.preview_sidebar_idx = (id - ACT_TH_PREVIEW_SIDEBAR_BASE) as usize;
            }
            id if (ACT_TH_WCAG_FG_BASE..ACT_TH_WCAG_FG_BASE + 6).contains(&id) => {
                self.theme_studio.wcag_fg_idx = (id - ACT_TH_WCAG_FG_BASE) as usize;
            }
            id if (ACT_TH_WCAG_BG_BASE..ACT_TH_WCAG_BG_BASE + 5).contains(&id) => {
                self.theme_studio.wcag_bg_idx = (id - ACT_TH_WCAG_BG_BASE) as usize;
            }
            _ => return self.handle_theme_advanced_actions(action_id),
        }
        true
    }
}
