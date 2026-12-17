//! Real clipboard (`Cmd/Ctrl + C / X / V`) and `Cmd/Ctrl + A` selection shortcuts for `DocsApp`.

use crate::previews::{
    SLOT_CURRENCY, SLOT_EMOJI_SEARCH, SLOT_MENTION, SLOT_PASSWORD, SLOT_PHONE, SLOT_RICH_TEXT,
    SLOT_SPREADSHEET,
};
use crate::{DocsApp, FocusedField};

impl DocsApp {
    /// Handles `Cmd/Ctrl + A` for the active text field or code editor.
    pub(crate) fn handle_select_all(&mut self) {
        if self.focused_field == Some(FocusedField::CodeEditor) {
            self.preview.code_editor.active_buffer_mut().select_all();
        }
    }

    /// Handles `Cmd/Ctrl + Z` (undo) and `Cmd/Ctrl + Shift + Z` / `Ctrl + Y` (redo).
    pub(crate) fn handle_undo(&mut self, redo: bool) {
        if self.focused_field == Some(FocusedField::CodeEditor) {
            let buf = self.preview.code_editor.active_buffer_mut();
            if redo {
                buf.redo();
            } else {
                buf.undo();
            }
            self.preview.code_editor.copied = false;
        }
    }

    /// Handles `Cmd/Ctrl + C` returning the focused input's current text for the clipboard.
    pub(crate) fn handle_copy(&mut self) -> Option<String> {
        if self.palette_open {
            return (!self.palette_query.is_empty()).then(|| self.palette_query.clone());
        }
        let field = self.focused_field?;
        let text = match field {
            FocusedField::TextInput => self.preview.input_value.clone(),
            FocusedField::TextArea => self.preview.textarea_value.clone(),
            FocusedField::DateInput => self.preview.dp_input_text.clone(),
            FocusedField::DateTimeInput => self.preview.dp_time_text.clone(),
            FocusedField::DateNaturalInput => self.preview.dp_nat_text.clone(),
            FocusedField::HomeGoalName => self.home.goal_name.clone(),
            FocusedField::HomeChatInput => self.home.chat_input.clone(),
            FocusedField::ChartsGallerySearch => self.preview.charts.gallery_query.clone(),
            FocusedField::TagInput => self.preview.app_chrome.tag_draft.clone(),
            FocusedField::MarkdownEditor => self.preview.pro.md_source.clone(),
            FocusedField::CodeEditor => {
                self.preview.code_editor.copied = true;
                self.preview.code_editor.active_buffer().copy_text()
            }
            FocusedField::AiPromptInput => self.ai_demo.prompt_text.clone(),
            FocusedField::TerminalInput => self.preview.media_preview.term_input.clone(),
            FocusedField::JsonSearch => self.preview.media_preview.json_filter.clone(),
            FocusedField::IconsSearch => self.icons.query.clone(),
            FocusedField::SpatialAuthoring(slot) => self.copy_spatial_authoring_slot(slot),
            FocusedField::ComponentsSearch => self.components_query.clone(),
            _ => return None,
        };
        (!text.is_empty()).then_some(text)
    }

    /// Handles `Cmd/Ctrl + X` returning and clearing the focused input's text.
    pub(crate) fn handle_cut(&mut self) -> Option<String> {
        if self.palette_open {
            if self.palette_query.is_empty() {
                return None;
            }
            let out = std::mem::take(&mut self.palette_query);
            self.palette_selected = 0;
            return Some(out);
        }
        let field = self.focused_field?;
        let out = match field {
            FocusedField::TextInput => std::mem::take(&mut self.preview.input_value),
            FocusedField::TextArea => std::mem::take(&mut self.preview.textarea_value),
            FocusedField::DateInput => std::mem::take(&mut self.preview.dp_input_text),
            FocusedField::DateTimeInput => std::mem::take(&mut self.preview.dp_time_text),
            FocusedField::DateNaturalInput => std::mem::take(&mut self.preview.dp_nat_text),
            FocusedField::HomeGoalName => std::mem::take(&mut self.home.goal_name),
            FocusedField::HomeChatInput => std::mem::take(&mut self.home.chat_input),
            FocusedField::ChartsGallerySearch => {
                std::mem::take(&mut self.preview.charts.gallery_query)
            }
            FocusedField::TagInput => std::mem::take(&mut self.preview.app_chrome.tag_draft),
            FocusedField::MarkdownEditor => std::mem::take(&mut self.preview.pro.md_source),
            FocusedField::CodeEditor => {
                self.preview.code_editor.copied = false;
                return self.preview.code_editor.active_buffer_mut().cut_text();
            }
            FocusedField::AiPromptInput => std::mem::take(&mut self.ai_demo.prompt_text),
            FocusedField::TerminalInput => {
                std::mem::take(&mut self.preview.media_preview.term_input)
            }
            FocusedField::JsonSearch => std::mem::take(&mut self.preview.media_preview.json_filter),
            FocusedField::IconsSearch => std::mem::take(&mut self.icons.query),
            FocusedField::SpatialAuthoring(slot) => self.cut_spatial_authoring_slot(slot),
            FocusedField::ComponentsSearch => std::mem::take(&mut self.components_query),
            _ => return None,
        };
        (!out.is_empty()).then_some(out)
    }

    /// Handles `Cmd/Ctrl + V` or browser `paste` event by inserting sanitized text into the active field.
    pub(crate) fn handle_paste(&mut self, pasted: &str) {
        if pasted.is_empty() {
            return;
        }
        let clean = pasted.replace("\r\n", "\n").replace('\r', "\n");
        let single_line = clean.replace('\n', " ");
        if self.palette_open {
            self.palette_query.push_str(&single_line);
            self.palette_selected = 0;
            self.palette_scroll_sync.set(true);
            return;
        }
        let Some(field) = self.focused_field else {
            return;
        };
        match field {
            FocusedField::TextArea => self.preview.textarea_value.push_str(&clean),
            FocusedField::MarkdownEditor => self.preview.pro.md_source.push_str(&clean),
            FocusedField::CodeEditor => {
                self.preview.code_editor.active_buffer_mut().paste(&clean);
                self.preview.code_editor.copied = false;
            }
            FocusedField::AiPromptInput => self.ai_demo.prompt_text.push_str(&clean),
            _ => self.handle_text_input(&single_line),
        }
    }

    fn copy_spatial_authoring_slot(&self, slot: u8) -> String {
        let sa = &self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => sa
                .sheet_rows
                .get(sa.sheet_row)
                .and_then(|r| r.get(sa.sheet_col))
                .cloned()
                .unwrap_or_default(),
            SLOT_RICH_TEXT => sa
                .rich_blocks
                .get(sa.rich_active)
                .map(|b| b.text.clone())
                .unwrap_or_default(),
            SLOT_PASSWORD => sa.pw_value.clone(),
            SLOT_PHONE => sa.phone_digits.clone(),
            SLOT_CURRENCY => sa.curr_amount.clone(),
            SLOT_MENTION => sa.mention_value.clone(),
            SLOT_EMOJI_SEARCH => sa.emoji_query.clone(),
            _ => String::new(),
        }
    }

    fn cut_spatial_authoring_slot(&mut self, slot: u8) -> String {
        let sa = &mut self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => sa
                .sheet_rows
                .get_mut(sa.sheet_row)
                .and_then(|r| r.get_mut(sa.sheet_col))
                .map(std::mem::take)
                .unwrap_or_default(),
            SLOT_RICH_TEXT => sa
                .rich_blocks
                .get_mut(sa.rich_active)
                .map(|b| std::mem::take(&mut b.text))
                .unwrap_or_default(),
            SLOT_PASSWORD => std::mem::take(&mut sa.pw_value),
            SLOT_PHONE => std::mem::take(&mut sa.phone_digits),
            SLOT_CURRENCY => std::mem::take(&mut sa.curr_amount),
            SLOT_MENTION => std::mem::take(&mut sa.mention_value),
            SLOT_EMOJI_SEARCH => std::mem::take(&mut sa.emoji_query),
            _ => String::new(),
        }
    }

    pub(crate) fn handle_text_input(&mut self, text_str: &str) {
        if self.palette_open {
            self.palette_query.push_str(text_str);
            self.palette_selected = 0;
            self.palette_scroll_sync.set(true);
        } else if self.handle_rich_widgets_text_input(text_str) {
            // consumed by a rich widget
        } else if let Some(field) = self.focused_field {
            match field {
                FocusedField::TextInput => self.preview.input_value.push_str(text_str),
                FocusedField::TextArea => self.preview.textarea_value.push_str(text_str),
                FocusedField::DateInput => {
                    self.preview.dp_input_text.push_str(text_str);
                    self.sync_date_picker_text_field(field);
                }
                FocusedField::DateTimeInput => {
                    self.preview.dp_time_text.push_str(text_str);
                    self.sync_date_picker_text_field(field);
                }
                FocusedField::DateNaturalInput => {
                    self.preview.dp_nat_text.push_str(text_str);
                    self.sync_date_picker_text_field(field);
                }
                FocusedField::HomeGoalName => self.home.goal_name.push_str(text_str),
                FocusedField::HomeChatInput => self.home.chat_input.push_str(text_str),
                FocusedField::ChartsGallerySearch => {
                    self.preview.charts.gallery_query.push_str(text_str);
                    self.preview.charts.gallery_page = 0;
                }
                FocusedField::Combobox(slot) => self.handle_combo_text_input(slot, text_str),
                FocusedField::LabelField(slot) => self.handle_label_text_input(slot, text_str),
                FocusedField::InputGroupField(slot) => self.handle_ig_text_input(slot, text_str),
                FocusedField::QpnField(slot) => self.handle_qpn_text_input(slot, text_str),
                FocusedField::FtField(slot) => self.handle_ft_text_input(slot, text_str),
                FocusedField::TagInput => {
                    if text_str.contains(',') {
                        let ac = &mut self.preview.app_chrome;
                        let candidate = std::mem::take(&mut ac.tag_draft);
                        let _ = eayui_components::add_unique_tag(&mut ac.tag_items, &candidate, 8);
                    } else if self.preview.app_chrome.tag_draft.len() < 24 {
                        self.preview.app_chrome.tag_draft.push_str(text_str);
                    }
                }
                FocusedField::MarkdownEditor => self.preview.pro.md_source.push_str(text_str),
                FocusedField::AiPromptInput => self.ai_demo.prompt_text.push_str(text_str),
                FocusedField::CodeEditor => {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .insert_str(text_str);
                    self.preview.code_editor.copied = false;
                }
                FocusedField::TerminalInput => {
                    self.preview.media_preview.term_input.push_str(text_str);
                }
                FocusedField::JsonSearch if self.preview.media_preview.json_filter.len() < 48 => {
                    self.preview.media_preview.json_filter.push_str(text_str);
                }
                FocusedField::IconsSearch if self.icons.query.len() < 48 => {
                    self.icons.query.push_str(text_str);
                    self.icons.pending_scroll_reset.set(true);
                }
                FocusedField::JsonSearch | FocusedField::IconsSearch => {}
                FocusedField::SpatialAuthoring(slot) => {
                    self.handle_spatial_authoring_text(slot, text_str);
                }
                FocusedField::ComponentsSearch if self.components_query.len() < 64 => {
                    self.components_query.push_str(text_str);
                }
                FocusedField::ComponentsSearch
                | FocusedField::ThemeAccentHex
                | FocusedField::ThemeImport => {}
            }
        } else {
            self.handle_qpn_shortcut_key(text_str);
        }
    }
}
