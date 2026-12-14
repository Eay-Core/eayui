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
    pub(crate) fn handle_action(&mut self, action_id: ActionId) {
        self.kbd_focus_ring_active = false;
        if self.handle_ai_action(action_id)
            || self.handle_attachment_action(action_id)
            || self.handle_image_action(action_id)
            || self.handle_media_preview_action(action_id)
            || self.handle_spatial_authoring_action(action_id)
            || self.handle_code_editor_action(action_id)
            || self.handle_select_example_action(action_id)
            || self.handle_playground_actions(action_id)
            || self.handle_action_ranges(action_id)
            || self.handle_pack_action(action_id)
        {
            return;
        }
        match action_id {
            ACT_NAV_HOME => self.navigate_to(Route::Home),
            ACT_NAV_DOCS => self.navigate_to(Route::Docs),
            ACT_NAV_COMPONENTS => self.navigate_to(Route::ComponentsIndex),
            ACT_NAV_BLOCKS => self.navigate_to(Route::Blocks),
            ACT_NAV_AI => self.navigate_to(Route::Ai),
            ACT_NAV_CHARTS => self.navigate_to(Route::Charts),
            ACT_NAV_THEMES => self.navigate_to(Route::Themes),
            ACT_NAV_BENCHMARKS => self.navigate_to(Route::Benchmarks),
            ACT_DETAIL_TAB_PREVIEW => {
                self.detail_tab = DetailTab::Preview;
                self.code_copied = false;
            }
            ACT_DETAIL_TAB_CODE => {
                self.detail_tab = DetailTab::Code;
                self.code_copied = false;
            }
            ACT_DETAIL_TAB_PLAYGROUND => {
                self.detail_tab = DetailTab::Playground;
                self.playground.copied = false;
            }
            ACT_CODE_SYNTAX_UI => {
                self.code_syntax = crate::code_syntax::CodeSyntax::UiMacro;
                self.code_copied = false;
                self.playground.copied = false;
                self.blocks.copied_block = None;
            }
            ACT_CODE_SYNTAX_BUILDER => {
                self.code_syntax = crate::code_syntax::CodeSyntax::Builder;
                self.code_copied = false;
                self.playground.copied = false;
                self.blocks.copied_block = None;
            }
            ACT_COPY_CODE => {
                self.code_copied = true;
                if let Route::ComponentDetail(id) = self.route {
                    let snippet = self.component_code_snippet(id);
                    copy_to_clipboard(&snippet);
                }
            }
            ACT_COPY_AGENT_SKILL => {
                self.skill_copied = true;
                copy_to_clipboard("npx skills add eay-core/eayui --skill eayui");
            }
            ACT_OPEN_GITHUB => {
                crate::browser_interop::open_external_url("https://github.com/Eay-Core/eayui");
            }
            ACT_CYCLE_THEME => {
                self.theme_studio.mode = self.theme_studio.mode.toggle();
                self.preset = if self.theme_studio.mode.is_dark() {
                    ThemePreset::Dark
                } else {
                    ThemePreset::Light
                };
                self.rebuild_theme();
            }
            ACT_OPEN_PALETTE | ACT_PREVIEW_OPEN_PALETTE => {
                self.palette_open = true;
                self.palette_query.clear();
                self.palette_selected = 0;
                self.palette_scroll_sync.set(true);
            }
            ACT_CLOSE_PALETTE => {
                self.palette_open = false;
            }
            ACT_PREVIEW_OPEN_DRAWER => {
                self.preview.drawer_open = true;
            }
            ACT_CLOSE_DRAWER => {
                self.preview.drawer_open = false;
            }
            ACT_PREVIEW_OPEN_MODAL => {
                self.preview.modal_open = true;
            }
            ACT_CLOSE_MODAL => {
                self.preview.modal_open = false;
            }
            ACT_PREVIEW_OPEN_ALERT_DIALOG => {
                self.preview.alert_dialog_open = true;
            }
            ACT_CLOSE_ALERT_DIALOG => {
                self.preview.alert_dialog_open = false;
            }
            ACT_PREVIEW_OPEN_SHEET => {
                self.preview.sheet_open = true;
            }
            ACT_CLOSE_SHEET => {
                self.preview.sheet_open = false;
            }
            ACT_PREVIEW_MDIALOG_OPEN => {
                self.preview.mdialog_open = true;
            }
            ACT_CLOSE_MODAL_DIALOG => {
                self.preview.mdialog_open = false;
            }
            ACT_PREVIEW_MDIALOG_SCRIM_TOGGLE => {
                self.preview.mdialog_dismiss_scrim = !self.preview.mdialog_dismiss_scrim;
            }
            ACT_PREVIEW_ITABS_RESET => {
                self.preview.itabs_open = [true, true, true];
                self.preview.itabs_active = 0;
            }
            ACT_PREVIEW_CODE_COPY => {
                self.preview.code_block_copied = !self.preview.code_block_copied;
                if self.preview.code_block_copied {
                    copy_to_clipboard(
                        "use eayui_components::CodeBlock;\nlet block = CodeBlock::new(src).language(\"rust\").build(arena, &theme);",
                    );
                }
            }
            ACT_PREVIEW_STEPS_ORIENT => {
                self.preview.steps_vertical = !self.preview.steps_vertical;
            }
            ACT_PREVIEW_METER_STEP => {
                self.preview.meter_value = if self.preview.meter_value >= 96.0 {
                    24.0
                } else {
                    (self.preview.meter_value + 18.0).min(100.0)
                };
            }
            ACT_PREVIEW_METER_SEGMENTS => {
                self.preview.meter_segmented = !self.preview.meter_segmented;
            }
            ACT_PREVIEW_SONNER_RESET => {
                self.preview.sonner_dismissed = [false, false];
            }
            ACT_PREVIEW_CAL_PREV => {
                if self.preview.calendar_month <= 1 {
                    self.preview.calendar_month = 12;
                    self.preview.calendar_year -= 1;
                } else {
                    self.preview.calendar_month -= 1;
                }
            }
            ACT_PREVIEW_CAL_NEXT => {
                if self.preview.calendar_month >= 12 {
                    self.preview.calendar_month = 1;
                    self.preview.calendar_year += 1;
                } else {
                    self.preview.calendar_month += 1;
                }
            }
            ACT_PREVIEW_DATE_TOGGLE => {
                self.preview.date_picker_open = !self.preview.date_picker_open;
            }
            ACT_PREVIEW_COMBO_TOGGLE => {
                self.preview.combobox_open = !self.preview.combobox_open;
            }
            ACT_PREVIEW_DROPDOWN_TOGGLE => {
                self.preview.dropdown_open = !self.preview.dropdown_open;
            }
            ACT_PREVIEW_CONTEXT_TOGGLE => {
                self.preview.context_open = !self.preview.context_open;
            }
            ACT_PREVIEW_POPOVER_TOGGLE => {
                self.preview.popover_open = !self.preview.popover_open;
            }
            ACT_PREVIEW_HOVERCARD_TOGGLE => {
                self.preview.hover_card_open = !self.preview.hover_card_open;
            }
            ACT_PREVIEW_COLLAPSIBLE_TOGGLE => {
                self.preview.collapsible_open = !self.preview.collapsible_open;
            }
            ACT_PREVIEW_PAGE_PREV => {
                self.preview.current_page = self.preview.current_page.saturating_sub(1).max(1);
            }
            ACT_PREVIEW_PAGE_NEXT => {
                self.preview.current_page = (self.preview.current_page + 1).min(10);
            }
            ACT_PREVIEW_RESIZABLE_STEP => {
                self.preview.resizable_ratio = if self.preview.resizable_ratio > 0.65 {
                    0.3
                } else {
                    (self.preview.resizable_ratio + 0.15).min(0.75)
                };
            }
            ACT_PREVIEW_CAROUSEL_PREV => {
                self.preview.carousel_slide = step_slide_index(
                    self.preview.carousel_slide,
                    -1,
                    5,
                    self.preview.carousel_loop,
                );
            }
            ACT_PREVIEW_CAROUSEL_NEXT => {
                self.preview.carousel_slide = step_slide_index(
                    self.preview.carousel_slide,
                    1,
                    5,
                    self.preview.carousel_loop,
                );
            }
            ACT_PREVIEW_CAROUSEL_LOOP_TOGGLE => {
                self.preview.carousel_loop = !self.preview.carousel_loop;
            }
            id if (ACT_PREVIEW_CAROUSEL_DOT_BASE..ACT_PREVIEW_CAROUSEL_DOT_BASE + 5)
                .contains(&id) =>
            {
                self.preview.carousel_slide = (id - ACT_PREVIEW_CAROUSEL_DOT_BASE) as usize;
            }
            ACT_PREVIEW_CAROUSEL_SIZE_PREV => {
                self.preview.carousel_size_slide =
                    step_slide_index(self.preview.carousel_size_slide, -1, 3, false);
            }
            ACT_PREVIEW_CAROUSEL_SIZE_NEXT => {
                self.preview.carousel_size_slide =
                    step_slide_index(self.preview.carousel_size_slide, 1, 3, false);
            }
            ACT_PREVIEW_CAROUSEL_SPACE_PREV => {
                self.preview.carousel_space_slide =
                    step_slide_index(self.preview.carousel_space_slide, -1, 4, true);
            }
            ACT_PREVIEW_CAROUSEL_SPACE_NEXT => {
                self.preview.carousel_space_slide =
                    step_slide_index(self.preview.carousel_space_slide, 1, 4, true);
            }
            ACT_PREVIEW_CAROUSEL_VERT_PREV => {
                self.preview.carousel_vert_slide =
                    step_slide_index(self.preview.carousel_vert_slide, -1, 4, false);
            }
            ACT_PREVIEW_CAROUSEL_VERT_NEXT => {
                self.preview.carousel_vert_slide =
                    step_slide_index(self.preview.carousel_vert_slide, 1, 4, false);
            }
            ACT_PREVIEW_CAROUSEL_API_PREV => {
                self.preview.carousel_api_slide =
                    step_slide_index(self.preview.carousel_api_slide, -1, 5, false);
            }
            ACT_PREVIEW_CAROUSEL_API_NEXT => {
                self.preview.carousel_api_slide =
                    step_slide_index(self.preview.carousel_api_slide, 1, 5, false);
            }
            id if (ACT_PREVIEW_CAROUSEL_API_DOT_BASE..ACT_PREVIEW_CAROUSEL_API_DOT_BASE + 5)
                .contains(&id) =>
            {
                self.preview.carousel_api_slide = (id - ACT_PREVIEW_CAROUSEL_API_DOT_BASE) as usize;
            }
            ACT_PREVIEW_CAROUSEL_AUTO_PREV => {
                self.preview.carousel_auto_slide =
                    wrap_slide_index(self.preview.carousel_auto_slide, -1, 5);
            }
            ACT_PREVIEW_CAROUSEL_AUTO_NEXT => {
                self.preview.carousel_auto_slide =
                    wrap_slide_index(self.preview.carousel_auto_slide, 1, 5);
            }
            ACT_PREVIEW_CAROUSEL_AUTO_TOGGLE => {
                self.preview.carousel_auto_paused = !self.preview.carousel_auto_paused;
            }
            ACT_PREVIEW_CAROUSEL_RTL_PREV => {
                self.preview.carousel_rtl_slide =
                    step_slide_index(self.preview.carousel_rtl_slide, -1, 5, true);
            }
            ACT_PREVIEW_CAROUSEL_RTL_NEXT => {
                self.preview.carousel_rtl_slide =
                    step_slide_index(self.preview.carousel_rtl_slide, 1, 5, true);
            }
            id if (ACT_PREVIEW_AVATAR_OPEN_BASE..ACT_PREVIEW_AVATAR_OPEN_BASE + 4)
                .contains(&id) =>
            {
                if self.preview.avatar_popup_enabled && !self.preview.avatar_disabled {
                    self.preview.avatar_popup_user = (id - ACT_PREVIEW_AVATAR_OPEN_BASE) as usize;
                    self.preview.avatar_popup_open = true;
                }
            }
            ACT_PREVIEW_AVATAR_CLOSE_POPUP => {
                self.preview.avatar_popup_open = false;
            }
            ACT_PREVIEW_AVATAR_POPUP_TOGGLE => {
                self.preview.avatar_popup_enabled = !self.preview.avatar_popup_enabled;
                if !self.preview.avatar_popup_enabled {
                    self.preview.avatar_popup_open = false;
                }
            }
            ACT_PREVIEW_AVATAR_DISABLED_TOGGLE => {
                self.preview.avatar_disabled = !self.preview.avatar_disabled;
                if self.preview.avatar_disabled {
                    self.preview.avatar_popup_open = false;
                }
            }
            ACT_PREVIEW_AVATAR_IMAGE_TOGGLE => {
                self.preview.avatar_show_image = !self.preview.avatar_show_image;
            }
            ACT_PREVIEW_AVATAR_SHAPE_TOGGLE => {
                self.preview.avatar_shape = match self.preview.avatar_shape {
                    AvatarShape::Circle => AvatarShape::RoundedSquare,
                    AvatarShape::RoundedSquare => AvatarShape::Circle,
                };
            }
            id if (ACT_PREVIEW_AVATAR_SIZE_BASE..ACT_PREVIEW_AVATAR_SIZE_BASE + 3)
                .contains(&id) =>
            {
                self.preview.avatar_size = match id - ACT_PREVIEW_AVATAR_SIZE_BASE {
                    0 => AvatarSize::Sm,
                    2 => AvatarSize::Lg,
                    _ => AvatarSize::Default,
                };
            }
            ACT_PREVIEW_AVATAR_BADGE_CYCLE => {
                self.preview.avatar_badge_mode = (self.preview.avatar_badge_mode + 1) % 4;
            }
            ACT_PREVIEW_AVATAR_RING_TOGGLE => {
                self.preview.avatar_ring_enabled = !self.preview.avatar_ring_enabled;
            }
            ACT_PREVIEW_AVATAR_TINT_CYCLE => {
                self.preview.avatar_tint_idx = (self.preview.avatar_tint_idx + 1) % 5;
            }
            ACT_PREVIEW_AVATAR_DROPDOWN_TOGGLE => {
                self.preview.avatar_dropdown_open = !self.preview.avatar_dropdown_open;
            }
            id if (ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE
                ..ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE + 4)
                .contains(&id) =>
            {
                self.preview.avatar_dropdown_selected =
                    match id - ACT_PREVIEW_AVATAR_DROPDOWN_ITEM_BASE {
                        0 => "Profile",
                        1 => "Billing",
                        2 => "Settings",
                        _ => "Log out",
                    };
                self.preview.avatar_dropdown_open = false;
            }
            id if (ACT_PREVIEW_TOOLTIP_SIDE_BASE..ACT_PREVIEW_TOOLTIP_SIDE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.tooltip_side = match id - ACT_PREVIEW_TOOLTIP_SIDE_BASE {
                    1 => TooltipPlacement::Right,
                    2 => TooltipPlacement::Bottom,
                    3 => TooltipPlacement::Left,
                    _ => TooltipPlacement::Top,
                };
            }
            ACT_PREVIEW_TOOLTIP_ARROW_TOGGLE => {
                self.preview.tooltip_arrow = !self.preview.tooltip_arrow;
            }
            ACT_PREVIEW_TOOLTIP_PIN_TOGGLE => {
                self.preview.tooltip_pinned = !self.preview.tooltip_pinned;
            }
            ACT_PREVIEW_CHART_TOGGLE => {
                self.preview.chart_kind_idx = (self.preview.chart_kind_idx + 1) % 8;
            }
            ACT_THEME_MODE_DARK => {
                self.theme_studio
                    .set_manual_mode(eayui_core::ThemeMode::Dark);
                self.preset = ThemePreset::Dark;
                self.rebuild_theme();
            }
            ACT_THEME_MODE_LIGHT => {
                self.theme_studio
                    .set_manual_mode(eayui_core::ThemeMode::Light);
                self.preset = ThemePreset::Light;
                self.rebuild_theme();
            }
            ACT_COPY_THEME_CODE => {
                let snippet = self.theme_code_snippet();
                copy_to_clipboard(&snippet);
                self.theme_copied = true;
            }
            ACT_PREVIEW_ANIMATE_REPLAY => {
                self.preview.animate_replay_gen = self.preview.animate_replay_gen.wrapping_add(1);
            }
            ACT_PREVIEW_TABLE_TOGGLE_ALL => {
                let all_on = self.preview.table_selected.iter().all(|&s| s);
                self.preview.table_selected = [!all_on; 8];
            }
            ACT_PREVIEW_TABLE_PAGE_PREV => {
                self.preview.table_page = self.preview.table_page.saturating_sub(1).max(1);
            }
            ACT_PREVIEW_TABLE_PAGE_NEXT => {
                let page_sz = self.preview.table_page_size.max(1);
                let max_pages = 8_usize.div_ceil(page_sz);
                self.preview.table_page = (self.preview.table_page + 1).min(max_pages.max(1));
            }
            ACT_PREVIEW_TABLE_COMPACT => {
                self.preview.table_compact = !self.preview.table_compact;
            }
            ACT_PREVIEW_SIDEBAR_COLLAPSE => {
                self.preview.sidebar_collapsed = !self.preview.sidebar_collapsed;
            }
            ACT_PREVIEW_SIDEBAR_EXPAND_CHILD => {
                self.preview.sidebar_playground_open = !self.preview.sidebar_playground_open;
            }
            ACT_PREVIEW_PRIMARY => {
                self.preview.button_clicks += 1;
            }
            ACT_PREVIEW_SWITCH => {
                self.preview.switch_on = !self.preview.switch_on;
            }
            ACT_PREVIEW_CHECKBOX => {
                self.preview.checkbox_state = match self.preview.checkbox_state {
                    CheckboxState::Unchecked => CheckboxState::Checked,
                    CheckboxState::Checked => CheckboxState::Indeterminate,
                    CheckboxState::Indeterminate => CheckboxState::Unchecked,
                };
            }
            ACT_PREVIEW_SLIDER_STEP => {
                self.preview.slider_value = if self.preview.slider_value >= 100.0 {
                    0.0
                } else {
                    (self.preview.slider_value + 15.0).min(100.0)
                };
            }
            ACT_PREVIEW_STEPPER_DEC => {
                self.preview.stepper_value = (self.preview.stepper_value - 1).max(0);
            }
            ACT_PREVIEW_STEPPER_INC => {
                self.preview.stepper_value = (self.preview.stepper_value + 1).min(10);
            }
            ACT_PREVIEW_INPUT => {
                let next_focus = self.focused_field != Some(FocusedField::TextInput);
                self.focused_field = next_focus.then_some(FocusedField::TextInput);
                self.preview.control_state.focused = next_focus;
            }
            ACT_PREVIEW_TEXTAREA => {
                let next_focus = self.focused_field != Some(FocusedField::TextArea);
                self.focused_field = next_focus.then_some(FocusedField::TextArea);
                self.preview.control_state.focused = next_focus;
            }
            ACT_PREVIEW_SELECT_TOGGLE => {
                self.preview.select_open = !self.preview.select_open;
                self.preview.select_ex_open = None;
            }
            ACT_PREVIEW_SELECT_DISMISS => {
                self.preview.select_open = false;
                self.preview.select_ex_open = None;
            }
            ACT_PREVIEW_TOAST_TOGGLE => {
                self.preview.toast_visible = !self.preview.toast_visible;
            }
            ACT_PREVIEW_TOOLTIP_TOGGLE => {
                self.preview.tooltip_visible = !self.preview.tooltip_visible;
            }
            _ => {}
        }
    }

    pub(crate) fn handle_drag(&mut self, action_id: ActionId, ratio_x: f32, ratio_y: f32) {
        if self.handle_home_drag(action_id, ratio_x)
            || self.handle_table_drag(action_id, ratio_x, ratio_y)
            || self.handle_resizable_drag(action_id, ratio_x, ratio_y)
            || self.handle_ft_drag(action_id, ratio_x)
            || self.handle_scroll_gestures_drag(action_id, ratio_x, ratio_y)
            || self.handle_pack_drag(action_id, ratio_x)
        {
            return;
        }
        if self.handle_media_preview_drag(action_id, ratio_x, ratio_y)
            || self.handle_spatial_authoring_drag(action_id, ratio_x, ratio_y)
            || self.handle_color_field_drag(action_id, ratio_x, ratio_y)
        {
            return;
        }
        match action_id {
            ACT_PREVIEW_SLIDER_STEP => {
                self.preview.slider_value = slider_value_from_ratio(ratio_x, 0.0, 100.0, Some(5.0));
            }
            ACT_PREVIEW_SLIDER_OPACITY => {
                self.preview.slider_opacity =
                    slider_value_from_ratio(ratio_x, 0.0, 1.0, Some(0.05));
            }
            ACT_TYPESET_SLIDER_SIZE => {
                self.typeset_config = self.typeset_config.with_size(slider_value_from_ratio(
                    ratio_x,
                    12.0,
                    22.0,
                    Some(0.5),
                ));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_SLIDER_LEADING => {
                self.typeset_config = self.typeset_config.with_leading(slider_value_from_ratio(
                    ratio_x,
                    1.3,
                    2.1,
                    Some(0.05),
                ));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_SLIDER_FLOW => {
                self.typeset_config = self.typeset_config.with_flow(slider_value_from_ratio(
                    ratio_x,
                    0.75,
                    2.2,
                    Some(0.05),
                ));
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_PREVIEW_CAROUSEL_SCRUB => {
                let idx = (ratio_x.clamp(0.0, 1.0) * 4.0).round() as usize;
                self.preview.carousel_slide = idx.min(4);
            }
            _ => {}
        }
    }

    pub(crate) fn handle_text_input(&mut self, text_str: &str) {
        if self.palette_open {
            self.palette_query.push_str(text_str);
            self.palette_selected = 0;
            self.palette_scroll_sync.set(true);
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
                FocusedField::MarkdownEditor => {
                    self.preview.pro.md_source.push_str(text_str);
                }
                FocusedField::AiPromptInput => {
                    self.ai_demo.prompt_text.push_str(text_str);
                }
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
                FocusedField::SpatialAuthoring(slot) => {
                    self.handle_spatial_authoring_text(slot, text_str);
                }
                FocusedField::ComponentsSearch => {
                    if self.components_query.len() < 64 {
                        self.components_query.push_str(text_str);
                    }
                }
                FocusedField::ThemeAccentHex | FocusedField::ThemeImport => {}
            }
        } else {
            self.handle_qpn_shortcut_key(text_str);
        }
    }
}
