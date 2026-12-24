//! Named-key (F-keys, arrows, Enter, Escape, ...) handling for the docs app.

#![allow(unused_imports)]
use crate::anchors::*;
use crate::catalog::{COMPONENTS, ComponentId, index_of};
use crate::previews::*;
use crate::{DetailTab, DocsApp, FocusedField, Route};
use eayui_components::{add_unique_tag, filter_commands, step_slide_index};
use winit::keyboard::{ModifiersState, NamedKey};

impl DocsApp {
    pub(crate) fn handle_key_named(&mut self, key: NamedKey, modifiers: ModifiersState) {
        match key {
            NamedKey::F1 => {
                self.palette_open = !self.palette_open;
                self.palette_query.clear();
                self.palette_selected = 0;
                self.palette_scroll_sync.set(true);
            }
            NamedKey::F9 => {
                if let Some(hash) = crate::browser_interop::take_external_hash() {
                    self.navigate_from_external_hash(DocsApp::parse_hash(&hash));
                    self.apply_url_state(&hash);
                }
            }
            NamedKey::Tab => {
                if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .insert_tab(modifiers.shift_key());
                } else if !self.palette_open
                    && self.focused_field.is_none()
                    && matches!(self.route, Route::ComponentDetail(_))
                {
                    self.kbd_focus_ring_active = true;
                    self.detail_tab = if modifiers.shift_key() {
                        match self.detail_tab {
                            DetailTab::Preview => DetailTab::Playground,
                            DetailTab::Code => DetailTab::Preview,
                            DetailTab::Playground => DetailTab::Code,
                        }
                    } else {
                        match self.detail_tab {
                            DetailTab::Preview => DetailTab::Code,
                            DetailTab::Code => DetailTab::Playground,
                            DetailTab::Playground => DetailTab::Preview,
                        }
                    };
                }
            }
            NamedKey::Escape => {
                self.palette_open = false;
                self.blocks.fullscreen_preview = false;
                self.blocks.switcher_open = false;
                self.nav.menu_open = false;
                self.mega_close();
                self.nav.glass_popover_open = false;
                self.kbd_focus_ring_active = false;
                self.preview.drawer_open = false;
                self.preview.modal_open = false;
                self.preview.alert_dialog_open = false;
                self.preview.sheet_open = false;
                self.preview.mdialog_open = false;
                self.preview.select_open = false;
                self.preview.select_ex_open = None;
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
                self.preview.ig_item.ig_focused_slot = None;
                self.preview.ig_item.ig_mode_open = false;
                self.preview.ig_item.ig_dropdown_open = false;
                self.preview.ig_item.item_dropdown_open = false;
                self.preview.app_chrome.tag_focused = false;
                self.preview.md_editor_focused = false;
                self.preview.code_editor.focused = false;
                self.preview.media_preview.term_focused = false;
                self.preview.spatial_authoring.active_slot = None;
                self.preview.spatial_authoring.phone_dropdown = false;
                self.preview.spatial_authoring.rich_slash_open = false;
                self.preview.rich_widgets.shortcut_recording = false;
                self.preview.image_demo.lightbox_open = false;
                self.close_qpn_overlays();
                self.close_ft_overlays();
                self.focused_field = None;
                self.preview.control_state.focused = false;
            }
            NamedKey::Backspace => {
                if self.palette_open {
                    self.palette_query.pop();
                    self.palette_selected = 0;
                    self.palette_scroll_sync.set(true);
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
                        FocusedField::HomeGoalName => {
                            self.home.goal_name.pop();
                        }
                        FocusedField::HomeChatInput => {
                            self.home.chat_input.pop();
                        }
                        FocusedField::ChartsGallerySearch => {
                            self.preview.charts.gallery_query.pop();
                            self.preview.charts.gallery_page = 0;
                        }
                        FocusedField::Combobox(slot) => {
                            self.handle_combo_backspace(slot);
                        }
                        FocusedField::LabelField(slot) => {
                            self.handle_label_backspace(slot);
                        }
                        FocusedField::InputGroupField(slot) => {
                            self.handle_ig_backspace(slot);
                        }
                        FocusedField::QpnField(slot) => {
                            self.handle_qpn_backspace(slot);
                        }
                        FocusedField::FtField(slot) => {
                            self.handle_ft_backspace(slot);
                        }
                        FocusedField::TagInput => {
                            let ac = &mut self.preview.app_chrome;
                            if ac.tag_draft.is_empty() {
                                ac.tag_items.pop();
                            } else {
                                ac.tag_draft.pop();
                            }
                        }
                        FocusedField::MarkdownEditor => {
                            self.preview.pro.md_source.pop();
                        }
                        FocusedField::CodeEditor => {
                            self.preview.code_editor.active_buffer_mut().backspace();
                        }
                        FocusedField::AiPromptInput => {
                            self.ai_demo.prompt_text.pop();
                        }
                        FocusedField::TerminalInput => {
                            self.preview.media_preview.term_input.pop();
                        }
                        FocusedField::JsonSearch => {
                            self.preview.media_preview.json_filter.pop();
                        }
                        FocusedField::IconsSearch => {
                            self.icons.query.pop();
                            self.icons.pending_scroll_reset.set(true);
                        }
                        FocusedField::SpatialAuthoring(slot) => {
                            self.handle_spatial_authoring_backspace(slot);
                        }
                        FocusedField::ComponentsSearch => {
                            self.components_query.pop();
                        }
                        FocusedField::ThemeAccentHex | FocusedField::ThemeImport => {}
                    }
                }
            }
            NamedKey::Delete => {
                if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .delete_forward();
                }
            }
            NamedKey::Home => {
                if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .move_home_ex(modifiers.shift_key());
                }
            }
            NamedKey::End => {
                if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .move_end_ex(modifiers.shift_key());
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
                } else if self.focused_field == Some(FocusedField::MarkdownEditor) {
                    self.preview.pro.md_source.push('\n');
                } else if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .insert_newline();
                } else if self.focused_field == Some(FocusedField::HomeChatInput) {
                    self.submit_home_chat_message();
                } else if self.focused_field == Some(FocusedField::HomeGoalName) {
                    self.handle_home_actions(crate::home::ACT_HOME_GOAL_CREATE);
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_enter(slot);
                } else if self.focused_field == Some(FocusedField::TagInput) {
                    let ac = &mut self.preview.app_chrome;
                    let candidate = std::mem::take(&mut ac.tag_draft);
                    let _ = add_unique_tag(&mut ac.tag_items, &candidate, 8);
                } else if self.focused_field == Some(FocusedField::AiPromptInput) {
                    if modifiers.shift_key() {
                        self.ai_demo.prompt_text.push('\n');
                    } else {
                        self.ai_demo.submit_prompt();
                    }
                } else if self.focused_field == Some(FocusedField::TerminalInput) {
                    let cmd = std::mem::take(&mut self.preview.media_preview.term_input);
                    self.preview.media_preview.run_terminal_command(&cmd);
                } else if let Some(FocusedField::SpatialAuthoring(slot)) = self.focused_field {
                    self.handle_spatial_authoring_enter(slot);
                } else if self.focused_field == Some(FocusedField::ComponentsSearch)
                    && let Some(idx) = self.first_filtered_component()
                    && let Some(doc) = COMPONENTS.get(idx)
                {
                    self.focused_field = None;
                    self.navigate_to(Route::ComponentDetail(doc.id));
                }
            }
            NamedKey::ArrowLeft | NamedKey::ArrowRight => {
                if self.focused_field == Some(FocusedField::CodeEditor) {
                    let shift = modifiers.shift_key();
                    let word = modifiers.alt_key() || modifiers.control_key();
                    let buf = self.preview.code_editor.active_buffer_mut();
                    match (key == NamedKey::ArrowLeft, word) {
                        (true, true) => buf.move_word_left(shift),
                        (true, false) => buf.move_left_ex(shift),
                        (false, true) => buf.move_word_right(shift),
                        (false, false) => buf.move_right_ex(shift),
                    }
                } else if !self.palette_open
                    && self.focused_field.is_none()
                    && self.route == Route::Blocks
                    && self.blocks.selected_block.is_some()
                {
                    let act = if key == NamedKey::ArrowRight {
                        crate::blocks::state::ACT_BLOCKS_NEXT
                    } else {
                        crate::blocks::state::ACT_BLOCKS_PREV
                    };
                    self.handle_blocks_actions(act);
                } else if !self.palette_open
                    && self.focused_field.is_none()
                    && let Route::ComponentDetail(id) = self.route
                {
                    let delta: isize = if key == NamedKey::ArrowRight { 1 } else { -1 };
                    if modifiers.alt_key() {
                        let cur = index_of(id);
                        let target = (cur as isize + delta)
                            .clamp(0, (COMPONENTS.len() - 1) as isize)
                            as usize;
                        if target != cur {
                            self.navigate_to(Route::ComponentDetail(COMPONENTS[target].id));
                            self.kbd_focus_ring_active = true;
                        }
                    } else {
                        self.step_detail_horizontal(id, delta);
                    }
                }
            }
            NamedKey::ArrowDown => {
                if self.palette_open {
                    let items = self.palette_items();
                    let count = filter_commands(&items, &self.palette_query).len();
                    if count > 0 {
                        self.palette_selected = (self.palette_selected + 1) % count;
                        self.palette_scroll_sync.set(true);
                    }
                } else if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .move_down_ex(modifiers.shift_key());
                } else if self.focused_field == Some(FocusedField::TerminalInput) {
                    self.preview.media_preview.terminal_hist_next();
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_arrow(slot, 1);
                } else if let Route::ComponentDetail(ComponentId::NavigationRail) = self.route {
                    self.preview.app_chrome.rail_selected =
                        (self.preview.app_chrome.rail_selected + 1) % 4;
                }
            }
            NamedKey::ArrowUp => {
                if self.palette_open {
                    let items = self.palette_items();
                    let count = filter_commands(&items, &self.palette_query).len();
                    if count > 0 {
                        self.palette_selected = (self.palette_selected + count - 1) % count;
                        self.palette_scroll_sync.set(true);
                    }
                } else if self.focused_field == Some(FocusedField::CodeEditor) {
                    self.preview
                        .code_editor
                        .active_buffer_mut()
                        .move_up_ex(modifiers.shift_key());
                } else if self.focused_field == Some(FocusedField::TerminalInput) {
                    self.preview.media_preview.terminal_hist_prev();
                } else if let Some(FocusedField::Combobox(slot)) = self.focused_field {
                    self.handle_combo_arrow(slot, -1);
                } else if let Route::ComponentDetail(ComponentId::NavigationRail) = self.route {
                    self.preview.app_chrome.rail_selected =
                        (self.preview.app_chrome.rail_selected + 3) % 4;
                }
            }
            _ => {}
        }
    }

    fn step_detail_horizontal(&mut self, id: ComponentId, delta: isize) {
        match id {
            ComponentId::PageView => {
                self.preview.layout_views.page_current =
                    (self.preview.layout_views.page_current as isize + delta).clamp(0, 3) as usize;
            }
            ComponentId::Carousel => {
                self.preview.carousel_slide = step_slide_index(
                    self.preview.carousel_slide,
                    delta,
                    5,
                    self.preview.carousel_loop,
                );
            }
            ComponentId::BottomNavigationBar => {
                self.preview.app_chrome.bnav_active =
                    ((self.preview.app_chrome.bnav_active as isize + delta + 4) % 4) as usize;
            }
            ComponentId::Steps => {
                self.preview.steps_current =
                    (self.preview.steps_current as isize + delta).clamp(0, 3) as usize;
            }
            ComponentId::Tabs => {
                self.preview.active_tab =
                    ((self.preview.active_tab as isize + delta + 3) % 3) as usize;
            }
            ComponentId::Pagination => {
                self.preview.pagination.current =
                    (self.preview.pagination.current as isize + delta).clamp(1, 10) as usize;
            }
            ComponentId::SegmentedControl => {
                self.preview.pro.seg_active =
                    ((self.preview.pro.seg_active as isize + delta + 4) % 4) as usize;
            }
            ComponentId::SpotlightTour => {
                self.preview.rich_widgets.tour_completed = false;
                self.preview.rich_widgets.tour_step =
                    (self.preview.rich_widgets.tour_step as isize + delta).clamp(0, 3) as usize;
            }
            _ => {}
        }
    }
}
