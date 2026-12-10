//! Named-key (F-keys, arrows, Enter, Escape, ...) handling for the docs app.

#![allow(unused_imports)]
use crate::anchors::*;
use crate::catalog::{COMPONENTS, find_by_id};
use crate::previews::*;
use crate::{DetailTab, DocsApp, FocusedField, Route, ThemePreset, copy_to_clipboard};
use eayui_components::{
    AvatarShape, AvatarSize, CheckboxState, DialogSize, DialogTone, SheetSide, SortDirection,
    TabVariant, TooltipPlacement, filter_commands, slider_value_from_ratio, step_slide_index,
    wrap_slide_index,
};
use eayui_core::ActionId;
use winit::keyboard::{ModifiersState, NamedKey};

impl DocsApp {
    pub(crate) fn handle_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        match key {
            NamedKey::F1 => {
                self.palette_open = !self.palette_open;
                self.palette_query.clear();
                self.palette_selected = 0;
            }
            NamedKey::Escape => {
                self.palette_open = false;
                self.preview.drawer_open = false;
                self.preview.modal_open = false;
                self.preview.alert_dialog_open = false;
                self.preview.sheet_open = false;
                self.preview.mdialog_open = false;
                self.preview.select_open = false;
                self.close_all_date_pickers();
                self.close_all_comboboxes();
                self.close_all_context_menus();
                self.preview.dropdown_open = false;
                self.preview.context_open = false;
                self.preview.popover_open = false;
                self.preview.avatar_popup_open = false;
                self.preview.avatar_dropdown_open = false;
                self.preview.table_cols_menu_open = false;
                self.preview.dialog_demo_open = false;
                self.preview.shadcn_drawer_nested_open = false;
                self.preview.shadcn_drawer_open = false;
                self.home.payout_curr_open = false;
                self.focused_field = None;
                self.preview.control_state.focused = false;
            }
            NamedKey::Backspace => {
                if self.palette_open {
                    self.palette_query.pop();
                    self.palette_selected = 0;
                } else if let Some(field) = self.focused_field {
                    match field {
                        FocusedField::TextInput => {
                            self.preview.input_value.pop();
                        }
                        FocusedField::TextArea => {
                            self.preview.textarea_value.pop();
                        }
                        FocusedField::DateInput => {
                            self.preview.dp_input_text.pop();
                            self.sync_date_picker_text_field(field);
                        }
                        FocusedField::DateTimeInput => {
                            self.preview.dp_time_text.pop();
                            self.sync_date_picker_text_field(field);
                        }
                        FocusedField::DateNaturalInput => {
                            self.preview.dp_nat_text.pop();
                            self.sync_date_picker_text_field(field);
                        }
                        FocusedField::HomeCtrlName => {
                            self.home.ctrl_name.pop();
                        }
                        FocusedField::HomeCtrlMsg => {
                            self.home.ctrl_message.pop();
                        }
                        FocusedField::HomeGoalName => {
                            self.home.goal_name.pop();
                            self.home.goal_created_msg = None;
                        }
                        FocusedField::HomePayoutNotes => {
                            self.home.payout_notes.pop();
                            self.home.payout_saved = false;
                        }
                        FocusedField::HomeChatInput => {
                            self.home.chat_input.pop();
                        }
                        FocusedField::Combobox(slot) => {
                            self.handle_combo_backspace(slot);
                        }
                        FocusedField::LabelField(slot) => {
                            self.handle_label_backspace(slot);
                        }
                    }
                }
            }
            NamedKey::Enter => {
                if self.palette_open {
                    let items = self.palette_items();
                    let filtered = filter_commands(&items, &self.palette_query);
                    if let Some(item) = filtered.get(self.palette_selected) {
                        self.handle_action(item.action_id);
                    }
                } else if self.focused_field == Some(FocusedField::TextArea) {
                    self.preview.textarea_value.push('\n');
                } else if self.focused_field == Some(FocusedField::HomeChatInput) {
                    self.submit_home_chat_message();
                } else if self.focused_field == Some(FocusedField::HomeGoalName) {
                    self.handle_home_actions(crate::home::ACT_HOME_GOAL_CREATE);
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_enter(slot);
                }
            }
            NamedKey::ArrowDown => {
                if self.palette_open {
                    let items = self.palette_items();
                    let count = filter_commands(&items, &self.palette_query).len();
                    if count > 0 {
                        self.palette_selected = (self.palette_selected + 1) % count;
                    }
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_arrow(slot, 1);
                }
            }
            NamedKey::ArrowUp => {
                if self.palette_open {
                    let items = self.palette_items();
                    let count = filter_commands(&items, &self.palette_query).len();
                    if count > 0 {
                        self.palette_selected = (self.palette_selected + count - 1) % count;
                    }
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_arrow(slot, -1);
                }
            }
            _ => {}
        }
    }
}
