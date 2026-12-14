//! Real clipboard (`Cmd/Ctrl + C / X / V`) and `Cmd/Ctrl + A` selection shortcuts for `DocsApp`.

use crate::previews::{
    SLOT_CURRENCY, SLOT_EMOJI_SEARCH, SLOT_MENTION, SLOT_PASSWORD, SLOT_PHONE, SLOT_RICH_TEXT,
    SLOT_SPREADSHEET,
};
use crate::{DocsApp, FocusedField};

impl DocsApp {
    /// Handles `Cmd/Ctrl + A` for the active text field or code editor.
    pub(crate) fn handle_select_all(&mut self) {
        // For CodeEditor, jump caret to end of buffer so user sees full-buffer awareness;
        // single-line inputs retain focus ready for Copy / Cut / Paste replacement.
        if self.focused_field == Some(FocusedField::CodeEditor) {
            self.preview.code_editor.active_buffer_mut().move_end();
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
                self.preview.code_editor.active_buffer().source.clone()
            }
            FocusedField::AiPromptInput => self.ai_demo.prompt_text.clone(),
            FocusedField::TerminalInput => self.preview.media_preview.term_input.clone(),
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
            FocusedField::AiPromptInput => std::mem::take(&mut self.ai_demo.prompt_text),
            FocusedField::TerminalInput => {
                std::mem::take(&mut self.preview.media_preview.term_input)
            }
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
                let buf = self.preview.code_editor.active_buffer_mut();
                for (idx, part) in clean.split('\n').enumerate() {
                    if idx > 0 {
                        buf.insert_newline();
                    }
                    buf.insert_str(part);
                }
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
}
