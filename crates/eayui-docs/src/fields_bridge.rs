//! Bridges the legacy [`FocusedField`] inputs onto built-in text fields: each gets a
//! stable `field_id`, edits replace its backing string through the existing per-field
//! text handlers (so filters and side effects still apply), and Enter / focus reuse
//! the existing key and focus handling.

use crate::{DocsApp, FocusedField};
use eayui_core::EayApp;
use winit::keyboard::{ModifiersState, NamedKey};

/// A hand-built (div) search box registered as a built-in single-line field.
pub(crate) struct CustomField {
    /// Arena key, for [`CustomField::bind`].
    key: u64,
    /// Whether the field is focused (app or arena).
    pub(crate) focused: bool,
    /// Click action for the box: places the caret and focuses the field.
    pub(crate) click: eayui_core::ActionId,
}

impl CustomField {
    /// Registers `field` (backed by `value`) for this frame. `focus_action` (the legacy
    /// focus action) runs when it gains focus; `app_focused` false blurs it.
    pub(crate) fn new(
        arena: &mut eayui_core::UiArena,
        field: FocusedField,
        value: &str,
        app_focused: bool,
        focus_action: eayui_core::Action,
    ) -> Self {
        let id = fid(field);
        let click = eayui_core::auto_field_action(id);
        let key = eayui_core::auto_field_of(click).unwrap_or(id);
        if !app_focused {
            arena.blur_auto_field(key);
        }
        let (_, has_focus) = arena.text_field(id, value, Some(|ch: char| ch != '\n'));
        arena.set_auto_field_focus_action(key, Some(focus_action.id()));
        Self {
            key,
            focused: app_focused || has_focus,
            click,
        }
    }

    /// Binds the shown text `node` for caret / selection painting (call only when it
    /// shows the raw value, not a placeholder).
    pub(crate) fn bind(
        &self,
        arena: &mut eayui_core::UiArena,
        theme: &eayui_core::EayTheme,
        node: eayui_core::NodeId,
    ) {
        let c = &theme.colors;
        arena.bind_auto_field_text(self.key, node, c.focus_ring, c.accent.with_alpha(0.32));
    }
}

/// First id of the bridged fields (`+ kind * 256 + slot`).
const FIELD_FF_BASE: u64 = 0x00E2_0000;

/// Built-in field id of a legacy focused field.
pub(crate) const fn fid(field: FocusedField) -> u64 {
    use FocusedField as F;
    let (kind, slot) = match field {
        F::TextInput => (1, 0),
        F::TextArea => (2, 0),
        F::DateInput => (3, 0),
        F::DateTimeInput => (4, 0),
        F::DateNaturalInput => (5, 0),
        F::HomeGoalName => (6, 0),
        F::HomeChatInput => (7, 0),
        F::ChartsGallerySearch => (8, 0),
        F::Combobox(s) => (9, s),
        F::LabelField(s) => (10, s),
        F::InputGroupField(s) => (11, s),
        F::QpnField(s) => (12, s),
        F::FtField(s) => (13, s),
        F::TagInput => (14, 0),
        F::MarkdownEditor => (15, 0),
        F::CodeEditor => (16, 0),
        F::AiPromptInput => (17, 0),
        F::TerminalInput => (18, 0),
        F::JsonSearch => (19, 0),
        F::IconsSearch => (20, 0),
        F::SpatialAuthoring(s) => (21, s),
        F::ComponentsSearch => (22, 0),
        F::ThemeAccentHex => (23, 0),
        F::ThemeImport => (24, 0),
    };
    FIELD_FF_BASE + kind * 256 + slot as u64
}

/// Legacy focused field behind built-in field `id`, if it is a bridged one.
fn focused_field_of(id: u64) -> Option<FocusedField> {
    use FocusedField as F;
    let rel = id.checked_sub(FIELD_FF_BASE)?;
    let slot = (rel % 256) as u8;
    let field = match rel / 256 {
        1 => F::TextInput,
        2 => F::TextArea,
        3 => F::DateInput,
        4 => F::DateTimeInput,
        5 => F::DateNaturalInput,
        6 => F::HomeGoalName,
        7 => F::HomeChatInput,
        8 => F::ChartsGallerySearch,
        9 => F::Combobox(slot),
        10 => F::LabelField(slot),
        11 => F::InputGroupField(slot),
        12 => F::QpnField(slot),
        13 => F::FtField(slot),
        14 => F::TagInput,
        15 => F::MarkdownEditor,
        16 => F::CodeEditor,
        17 => F::AiPromptInput,
        18 => F::TerminalInput,
        19 => F::JsonSearch,
        20 => F::IconsSearch,
        21 => F::SpatialAuthoring(slot),
        22 => F::ComponentsSearch,
        23 => F::ThemeAccentHex,
        24 => F::ThemeImport,
        _ => return None,
    };
    (fid(field) == id).then_some(field)
}

impl DocsApp {
    /// Backing string of a bridged text field (`None` for fields with their own engine).
    fn field_string_mut(&mut self, field: FocusedField) -> Option<&mut String> {
        use FocusedField as F;
        if let F::FtField(s) = field {
            return self.ft_slot_mut(s);
        }
        let p = &mut self.preview;
        Some(match field {
            F::TextInput => &mut p.input_value,
            F::TextArea => &mut p.textarea_value,
            F::DateInput => &mut p.dp_input_text,
            F::DateTimeInput => &mut p.dp_time_text,
            F::DateNaturalInput => &mut p.dp_nat_text,
            F::HomeGoalName => &mut self.home.goal_name,
            F::HomeChatInput => &mut self.home.chat_input,
            F::ChartsGallerySearch => &mut p.charts.gallery_query,
            F::Combobox(s) => &mut p.forms_demo.combos.get_mut(s as usize)?.query,
            F::LabelField(s) => p.forms_demo.label_inputs.get_mut(s as usize)?,
            F::QpnField(s) => {
                let q = &mut p.qpn;
                match s {
                    0..=3 => &mut q.pop_dim_values[s as usize],
                    4..=7 => &mut q.pop_form_values[(s - 4) as usize],
                    8 => &mut q.q_hero.freeform_answers[1],
                    9 => &mut q.q_free.freeform_answers[0],
                    10 => &mut q.q_free.freeform_answers[1],
                    11 => &mut q.q_val.freeform_answers[0],
                    _ => return None,
                }
            }
            F::TagInput => &mut p.app_chrome.tag_draft,
            F::MarkdownEditor => &mut p.pro.md_source,
            F::AiPromptInput => &mut self.ai_demo.prompt_text,
            F::TerminalInput => &mut p.media_preview.term_input,
            F::JsonSearch => &mut p.media_preview.json_filter,
            F::IconsSearch => &mut self.icons.query,
            F::SpatialAuthoring(s) => {
                use crate::previews::{
                    SLOT_CURRENCY, SLOT_EMOJI_SEARCH, SLOT_MENTION, SLOT_PASSWORD, SLOT_PHONE,
                };
                let sa = &mut p.spatial_authoring;
                match s {
                    SLOT_PASSWORD => &mut sa.pw_value,
                    SLOT_PHONE => &mut sa.phone_digits,
                    SLOT_CURRENCY => &mut sa.curr_amount,
                    SLOT_MENTION => &mut sa.mention_value,
                    SLOT_EMOJI_SEARCH => &mut sa.emoji_query,
                    _ => return None,
                }
            }
            F::ComponentsSearch => &mut self.components_query,
            F::ThemeAccentHex => &mut self.theme_studio.adv.hex_draft,
            F::ThemeImport => &mut self.theme_studio.adv.import_draft,
            F::FtField(_) | F::InputGroupField(_) | F::CodeEditor => {
                return None;
            }
        })
    }

    /// Replaces a bridged field's text via its legacy handler; `false` if not bridged.
    pub(crate) fn bridge_field_change(&mut self, id: u64, text: &str) -> bool {
        let Some(field) = focused_field_of(id) else {
            return false;
        };
        if field == FocusedField::CodeEditor {
            // One built-in field per tab: the id's low byte is the tab.
            if let Some(b) = self
                .preview
                .code_editor
                .buffers
                .get_mut((id & 0xFF) as usize)
            {
                text.clone_into(&mut b.source);
                b.dirty = true;
                b.clamp_cursor();
            }
            return true;
        }
        let Some(s) = self.field_string_mut(field) else {
            return false;
        };
        s.clear();
        let prev = self.focused_field.replace(field);
        let palette = std::mem::take(&mut self.palette_open);
        self.handle_text_input(text);
        self.palette_open = palette;
        self.focused_field = prev;
        true
    }

    /// The palette search focuses itself while open; once closed it must not keep
    /// (invisible) focus and swallow typing.
    pub(crate) fn release_fields_for_palette(&self, arena: &mut eayui_core::UiArena) {
        if !self.palette_open {
            arena.blur_auto_field(crate::fields::FIELD_PALETTE);
        }
    }

    /// Enter on a bridged field runs the legacy Enter handling for it.
    pub(crate) fn bridge_field_submit(&mut self, id: u64) {
        if let Some(field) = focused_field_of(id) {
            self.focused_field = Some(field);
            self.on_key_named(NamedKey::Enter, ModifiersState::empty());
        }
    }

    /// Keeps `focused_field` in step with the built-in field focus.
    pub(crate) fn bridge_field_focus(&mut self, id: u64, focused: bool) {
        if let Some(field) = focused_field_of(id) {
            // Legacy per-widget focus flags that the views read.
            match field {
                FocusedField::TagInput => self.preview.app_chrome.tag_focused = focused,
                FocusedField::CodeEditor => self.preview.code_editor.focused = focused,
                FocusedField::JsonSearch => {
                    self.preview.media_preview.json_search_focused = focused;
                }
                FocusedField::TerminalInput => self.preview.media_preview.term_focused = focused,
                _ => {}
            }
            if focused {
                self.focused_field = Some(field);
            } else if self.focused_field == Some(field) {
                self.focused_field = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_ids_round_trip() {
        for f in [
            FocusedField::TextInput,
            FocusedField::Combobox(3),
            FocusedField::SpatialAuthoring(7),
            FocusedField::ThemeImport,
        ] {
            assert_eq!(focused_field_of(fid(f)), Some(f));
        }
        assert_eq!(focused_field_of(FIELD_FF_BASE + 99 * 256), None);
        assert_eq!(focused_field_of(crate::fields::FIELD_AI_PROMPT), None);
    }
}
