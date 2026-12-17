#![allow(unused_imports)]
use crate::anchors::*;
use crate::catalog::{COMPONENTS, Category};
use crate::previews::*;
use crate::{DocsApp, FocusedField, Route, copy_to_clipboard};
use eayui_components::{
    ControlSize, ControlState, DialogSize, DialogTone, SheetSide, SortDirection, TabVariant,
    TreemapPattern, TypesetConfig, TypesetPreset, filter_commands,
};
use eayui_core::{ActionId, FontFamily};

impl DocsApp {
    pub(crate) fn handle_action_ranges(&mut self, action_id: ActionId) -> bool {
        if self.handle_home_actions(action_id)
            || self.handle_blocks_actions(action_id)
            || self.handle_theme_studio_actions(action_id)
            || self.handle_color_field_click(action_id)
            || self.handle_pagination_demo(action_id)
            || self.handle_dialog_drawer_actions(action_id)
            || self.handle_date_picker_actions(action_id)
            || self.handle_calendar_ar_actions(action_id)
            || self.handle_charts_actions(action_id)
            || self.handle_forms_demo_actions(action_id)
            || self.handle_context_menu_actions(action_id)
            || self.handle_ig_item_actions(action_id)
            || self.handle_qpn_actions(action_id)
            || self.handle_ft_actions(action_id)
            || self.handle_layout_views_actions(action_id)
            || self.handle_scroll_gestures_actions(action_id)
            || self.handle_app_chrome_actions(action_id)
            || self.handle_pro_widgets_actions(action_id)
            || self.handle_benchmarks_actions(action_id)
            || self.handle_motion_actions(action_id)
        {
            return true;
        }
        let comp_count = COMPONENTS.len() as ActionId;
        match action_id {
            ACT_MATRIX_SIZE_SM => self.preview.size = ControlSize::Sm,
            ACT_MATRIX_SIZE_MD => self.preview.size = ControlSize::Md,
            ACT_MATRIX_SIZE_LG => self.preview.size = ControlSize::Lg,
            ACT_MATRIX_STATE_DEFAULT => {
                self.preview.control_state = ControlState::default();
                self.preview.input_invalid = false;
                self.focused_field = None;
            }
            ACT_MATRIX_STATE_FOCUSED => {
                self.preview.control_state = ControlState {
                    focused: true,
                    disabled: false,
                };
            }
            ACT_MATRIX_STATE_DISABLED => {
                self.preview.control_state = ControlState {
                    focused: false,
                    disabled: true,
                };
                self.focused_field = None;
            }
            ACT_MATRIX_STATE_INVALID => {
                self.preview.input_invalid = !self.preview.input_invalid;
            }
            id if (ACT_SELECT_COMPONENT_BASE..ACT_SELECT_COMPONENT_BASE + comp_count)
                .contains(&id) =>
            {
                let idx = (id - ACT_SELECT_COMPONENT_BASE) as usize;
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                }
            }
            id if (ACT_PREVIEW_TABS_BASE..ACT_PREVIEW_TABS_BASE + 4).contains(&id) => {
                self.preview.active_tab = (id - ACT_PREVIEW_TABS_BASE) as usize;
            }
            id if (ACT_PREVIEW_TREEMAP_BASE..ACT_PREVIEW_TREEMAP_BASE + 10).contains(&id) => {
                self.preview.treemap_selected = Some((id - ACT_PREVIEW_TREEMAP_BASE) as usize);
            }
            id if (ACT_PREVIEW_TREEMAP_PATTERN_BASE..ACT_PREVIEW_TREEMAP_PATTERN_BASE + 5)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_TREEMAP_PATTERN_BASE) as usize;
                if let Some(&pat) = TreemapPattern::ALL.get(idx) {
                    self.preview.treemap_pattern = pat;
                    self.preview.treemap_epoch = self.preview.treemap_epoch.wrapping_add(1);
                }
            }
            ACT_PREVIEW_TREEMAP_REPLAY => {
                self.preview.treemap_epoch = self.preview.treemap_epoch.wrapping_add(1);
            }
            ACT_COMP_SEARCH_FOCUS => {
                self.focused_field = Some(FocusedField::ComponentsSearch);
            }
            ACT_COMP_SEARCH_CLEAR => {
                self.components_query.clear();
                self.components_category = None;
            }
            ACT_COMP_CAT_ALL => {
                self.components_category = None;
            }
            id if (ACT_COMP_CAT_BASE..ACT_COMP_CAT_BASE + Category::ALL.len() as u64)
                .contains(&id) =>
            {
                let idx = (id - ACT_COMP_CAT_BASE) as usize;
                if let Some(&cat) = Category::ALL.get(idx) {
                    self.components_category = if self.components_category == Some(cat) {
                        None
                    } else {
                        Some(cat)
                    };
                }
            }
            id if (ACT_PREVIEW_RADIO_BASE..ACT_PREVIEW_RADIO_BASE + 3).contains(&id) => {
                self.preview.radio_selected = (id - ACT_PREVIEW_RADIO_BASE) as usize;
            }
            id if (ACT_PREVIEW_SELECT_OPT_BASE..ACT_PREVIEW_SELECT_OPT_BASE + 3).contains(&id) => {
                self.preview.select_selected = Some((id - ACT_PREVIEW_SELECT_OPT_BASE) as usize);
                self.preview.select_open = false;
            }
            id if (ACT_PREVIEW_ACCORDION_BASE..ACT_PREVIEW_ACCORDION_BASE + 3).contains(&id) => {
                let idx = (id - ACT_PREVIEW_ACCORDION_BASE) as usize;
                self.preview.accordion_open[idx] = !self.preview.accordion_open[idx];
            }
            id if (ACT_PREVIEW_TABLE_ROW_BASE..ACT_PREVIEW_TABLE_ROW_BASE + 8).contains(&id) => {
                let idx = (id - ACT_PREVIEW_TABLE_ROW_BASE) as usize;
                self.preview.table_selected[idx] = !self.preview.table_selected[idx];
            }
            id if (ACT_PREVIEW_TABLE_SORT_BASE..ACT_PREVIEW_TABLE_SORT_BASE + 4).contains(&id) => {
                let col = (id - ACT_PREVIEW_TABLE_SORT_BASE) as usize;
                if self.preview.table_sort_enabled && self.preview.table_sort_col == col {
                    self.preview.table_sort_dir = self.preview.table_sort_dir.toggle();
                } else {
                    self.preview.table_sort_enabled = true;
                    self.preview.table_sort_col = col;
                    self.preview.table_sort_dir = SortDirection::Asc;
                }
            }
            id if (ACT_PREVIEW_TABLE_FILTER_BASE..ACT_PREVIEW_TABLE_FILTER_BASE + 4)
                .contains(&id) =>
            {
                self.preview.table_filter_idx = (id - ACT_PREVIEW_TABLE_FILTER_BASE) as usize;
                self.preview.table_page = 1;
            }
            id if (ACT_PREVIEW_TABLE_COL_VIS_BASE..ACT_PREVIEW_TABLE_COL_VIS_BASE + 4)
                .contains(&id) =>
            {
                let col = (id - ACT_PREVIEW_TABLE_COL_VIS_BASE) as usize;
                let visible_count = self
                    .preview
                    .table_col_visible
                    .iter()
                    .filter(|&&v| v)
                    .count();
                if !self.preview.table_col_visible[col] || visible_count > 1 {
                    self.preview.table_col_visible[col] = !self.preview.table_col_visible[col];
                }
            }
            id if (ACT_PREVIEW_TABLE_COL_LEFT_BASE..ACT_PREVIEW_TABLE_COL_LEFT_BASE + 4)
                .contains(&id) =>
            {
                let col = (id - ACT_PREVIEW_TABLE_COL_LEFT_BASE) as usize;
                if let Some(pos) = self.preview.table_col_order.iter().position(|&c| c == col)
                    && let Some(prev) = (0..pos)
                        .rev()
                        .find(|&i| self.preview.table_col_visible[self.preview.table_col_order[i]])
                {
                    self.preview.table_col_order.swap(pos, prev);
                }
            }
            id if (ACT_PREVIEW_TABLE_COL_RIGHT_BASE..ACT_PREVIEW_TABLE_COL_RIGHT_BASE + 4)
                .contains(&id) =>
            {
                let col = (id - ACT_PREVIEW_TABLE_COL_RIGHT_BASE) as usize;
                if let Some(pos) = self.preview.table_col_order.iter().position(|&c| c == col)
                    && let Some(next) = ((pos + 1)..4)
                        .find(|&i| self.preview.table_col_visible[self.preview.table_col_order[i]])
                {
                    self.preview.table_col_order.swap(pos, next);
                }
            }
            id if (ACT_PREVIEW_TABLE_ROW_UP_BASE..ACT_PREVIEW_TABLE_ROW_UP_BASE + 8)
                .contains(&id) =>
            {
                let row_id = (id - ACT_PREVIEW_TABLE_ROW_UP_BASE) as usize;
                self.preview.table_sort_enabled = false;
                if let Some(pos) = self
                    .preview
                    .table_row_order
                    .iter()
                    .position(|&r| r == row_id)
                    && pos > 0
                {
                    self.preview.table_row_order.swap(pos, pos - 1);
                }
            }
            id if (ACT_PREVIEW_TABLE_ROW_DOWN_BASE..ACT_PREVIEW_TABLE_ROW_DOWN_BASE + 8)
                .contains(&id) =>
            {
                let row_id = (id - ACT_PREVIEW_TABLE_ROW_DOWN_BASE) as usize;
                self.preview.table_sort_enabled = false;
                if let Some(pos) = self
                    .preview
                    .table_row_order
                    .iter()
                    .position(|&r| r == row_id)
                    && pos + 1 < self.preview.table_row_order.len()
                {
                    self.preview.table_row_order.swap(pos, pos + 1);
                }
            }
            id if (ACT_PREVIEW_TABLE_ROW_ACTION_BASE..ACT_PREVIEW_TABLE_ROW_ACTION_BASE + 8)
                .contains(&id) =>
            {
                let row_id = (id - ACT_PREVIEW_TABLE_ROW_ACTION_BASE) as usize;
                self.preview.table_last_action_msg.clear();
                self.preview.table_active_action_row =
                    if self.preview.table_active_action_row == Some(row_id) {
                        None
                    } else {
                        Some(row_id)
                    };
            }
            id if (ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE
                ..ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE + 8)
                .contains(&id) =>
            {
                let row_id = (id - ACT_PREVIEW_TABLE_ROW_QUICK_COPY_BASE) as usize;
                let ids = [
                    "ORD-8419", "ORD-8420", "ORD-8421", "ORD-8422", "ORD-8423", "ORD-8424",
                    "ORD-8425", "ORD-8426",
                ];
                let pid = ids.get(row_id).copied().unwrap_or("ORD-8419");
                copy_to_clipboard(pid);
                self.preview.table_active_action_row = Some(row_id);
                self.preview.table_last_action_msg =
                    format!("Copied order ID \"{pid}\" to clipboard.");
            }
            ACT_PREVIEW_TABLE_ROW_ACTION_COPY => {
                if let Some(row_id) = self.preview.table_active_action_row {
                    let ids = [
                        "ORD-8419", "ORD-8420", "ORD-8421", "ORD-8422", "ORD-8423", "ORD-8424",
                        "ORD-8425", "ORD-8426",
                    ];
                    let pid = ids.get(row_id).copied().unwrap_or("ORD-8419");
                    copy_to_clipboard(pid);
                    self.preview.table_last_action_msg =
                        format!("Copied order ID \"{pid}\" to clipboard.");
                }
            }
            ACT_PREVIEW_TABLE_ROW_ACTION_VIEW => {
                if let Some(row_id) = self.preview.table_active_action_row {
                    let names = [
                        "Nadia Kusuma",
                        "Raka Pratama",
                        "Clara Lindqvist",
                        "Kenji Sato",
                        "Tariq Al-Mansoor",
                        "Maya Chen",
                        "Devon Brooks",
                        "Sora Takahashi",
                    ];
                    let name = names.get(row_id).copied().unwrap_or("Nadia Kusuma");
                    self.preview.table_last_action_msg =
                        format!("Opened full invoice ledger for {name}.");
                }
            }
            ACT_PREVIEW_TABLE_ROW_ACTION_CLOSE => {
                self.preview.table_active_action_row = None;
                self.preview.table_last_action_msg.clear();
            }
            ACT_PREVIEW_TABLE_STICKY_MODE => {
                self.preview.table_sticky_mode = (self.preview.table_sticky_mode + 1) % 3;
                self.preview.table_page = 1;
            }
            id if (ACT_PREVIEW_TABLE_PAGE_SIZE_BASE..ACT_PREVIEW_TABLE_PAGE_SIZE_BASE + 3)
                .contains(&id) =>
            {
                let sizes = [4usize, 6, 8];
                self.preview.table_page_size =
                    sizes[(id - ACT_PREVIEW_TABLE_PAGE_SIZE_BASE) as usize];
                self.preview.table_page = 1;
            }
            ACT_PREVIEW_TABLE_RESET => {
                self.preview.table_sort_enabled = false;
                self.preview.table_sort_col = 0;
                self.preview.table_sort_dir = SortDirection::Asc;
                self.preview.table_filter_idx = 0;
                self.preview.table_page = 1;
                self.preview.table_page_size = 4;
                self.preview.table_compact = false;
                self.preview.table_col_order = [0, 1, 2, 3];
                self.preview.table_col_visible = [true, true, true, true];
                self.preview.table_row_order = [0, 1, 2, 3, 4, 5, 6, 7];
                self.preview.table_sticky_mode = 0;
                self.preview.table_active_action_row = None;
                self.preview.table_last_action_msg.clear();
                self.preview.table_cols_menu_open = false;
                self.preview.table_drag_row = None;
                self.preview.table_drag_row_visual = None;
                self.preview.table_drag_col = None;
                self.preview.table_drag_col_visual = None;
            }
            id if (ACT_PREVIEW_CHART_SELECT_BASE..ACT_PREVIEW_CHART_SELECT_BASE + 8)
                .contains(&id) =>
            {
                self.preview.chart_selected = Some((id - ACT_PREVIEW_CHART_SELECT_BASE) as usize);
            }
            id if (ACT_PREVIEW_CHART_SERIES_BASE..ACT_PREVIEW_CHART_SERIES_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_CHART_SERIES_BASE) as usize;
                self.preview.chart_series_hidden[idx] = !self.preview.chart_series_hidden[idx];
            }
            id if (ACT_PREVIEW_CHART_HORIZ_BASE..ACT_PREVIEW_CHART_HORIZ_BASE + 6)
                .contains(&id) =>
            {
                self.preview.chart_horiz_selected =
                    Some((id - ACT_PREVIEW_CHART_HORIZ_BASE) as usize);
            }
            id if (ACT_PREVIEW_SIDEBAR_SUB_BASE..ACT_PREVIEW_SIDEBAR_SUB_BASE + 3)
                .contains(&id) =>
            {
                self.preview.sidebar_active_sub = (id - ACT_PREVIEW_SIDEBAR_SUB_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHART_PATTERN_BASE..ACT_PREVIEW_CHART_PATTERN_BASE + 4)
                .contains(&id) =>
            {
                self.preview.chart_pattern_idx = (id - ACT_PREVIEW_CHART_PATTERN_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHART_PIE_BASE..ACT_PREVIEW_CHART_PIE_BASE + 6).contains(&id) => {
                self.preview.chart_pie_selected = Some((id - ACT_PREVIEW_CHART_PIE_BASE) as usize);
            }
            id if (ACT_THEME_ACCENT_BASE..ACT_THEME_ACCENT_BASE + 6).contains(&id) => {
                let idx = (id - ACT_THEME_ACCENT_BASE) as usize;
                self.accent_idx = idx;
                self.theme_studio.accent_idx = idx;
                self.rebuild_theme();
            }
            id if (ACT_THEME_RADIUS_BASE..ACT_THEME_RADIUS_BASE + 5).contains(&id) => {
                let idx = (id - ACT_THEME_RADIUS_BASE) as usize;
                self.radius_idx = idx;
                self.theme_studio.radius_idx = idx;
                self.rebuild_theme();
            }
            id if (ACT_PREVIEW_ANIMATE_PRESET_BASE..ACT_PREVIEW_ANIMATE_PRESET_BASE + 6)
                .contains(&id) =>
            {
                self.preview.animate_preset_idx = (id - ACT_PREVIEW_ANIMATE_PRESET_BASE) as usize;
                self.preview.animate_replay_gen = self.preview.animate_replay_gen.wrapping_add(1);
            }
            id if (ACT_PREVIEW_CAL_DAY_BASE..ACT_PREVIEW_CAL_DAY_BASE + 31).contains(&id) => {
                self.preview.calendar_day = Some((id - ACT_PREVIEW_CAL_DAY_BASE) as u32 + 1);
                self.preview.date_picker_open = false;
            }
            id if (ACT_PREVIEW_COMBO_OPT_BASE..ACT_PREVIEW_COMBO_OPT_BASE + 4).contains(&id) => {
                self.preview.combobox_selected = Some((id - ACT_PREVIEW_COMBO_OPT_BASE) as usize);
                self.preview.combobox_open = false;
            }
            id if (ACT_PREVIEW_MENUBAR_BASE..ACT_PREVIEW_MENUBAR_BASE + 3).contains(&id) => {
                let idx = (id - ACT_PREVIEW_MENUBAR_BASE) as usize;
                self.preview.menubar_active = if self.preview.menubar_active == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            id if (ACT_PREVIEW_NAVMENU_BASE..ACT_PREVIEW_NAVMENU_BASE + 3).contains(&id) => {
                self.preview.nav_menu_active = (id - ACT_PREVIEW_NAVMENU_BASE) as usize;
            }
            id if (ACT_PREVIEW_PAGE_BASE..ACT_PREVIEW_PAGE_BASE + 10).contains(&id) => {
                self.preview.pagination.current = (id - ACT_PREVIEW_PAGE_BASE) as usize + 1;
            }
            id if (ACT_PREVIEW_SHEET_SIDE_BASE..ACT_PREVIEW_SHEET_SIDE_BASE + 4).contains(&id) => {
                self.preview.sheet_side = match id - ACT_PREVIEW_SHEET_SIDE_BASE {
                    1 => SheetSide::Left,
                    2 => SheetSide::Top,
                    3 => SheetSide::Bottom,
                    _ => SheetSide::Right,
                };
            }
            id if (ACT_PREVIEW_TREE_TOGGLE_BASE..ACT_PREVIEW_TREE_TOGGLE_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_TREE_TOGGLE_BASE) as usize;
                self.preview.tree_expanded[idx] = !self.preview.tree_expanded[idx];
            }
            id if (ACT_PREVIEW_TREE_SELECT_BASE..ACT_PREVIEW_TREE_SELECT_BASE + 6)
                .contains(&id) =>
            {
                self.preview.tree_selected = (id - ACT_PREVIEW_TREE_SELECT_BASE) as usize;
            }
            id if (ACT_PREVIEW_STEPS_BASE..ACT_PREVIEW_STEPS_BASE + 4).contains(&id) => {
                self.preview.steps_current = (id - ACT_PREVIEW_STEPS_BASE) as usize;
            }
            id if (ACT_PREVIEW_RATING_BASE..ACT_PREVIEW_RATING_BASE + 5).contains(&id) => {
                self.preview.rating_value = (id - ACT_PREVIEW_RATING_BASE) as usize + 1;
            }
            id if (ACT_PREVIEW_COLOR_BASE..ACT_PREVIEW_COLOR_BASE + 6).contains(&id) => {
                self.preview.color.selected = (id - ACT_PREVIEW_COLOR_BASE) as usize;
            }
            id if (ACT_PREVIEW_CHIP_TOGGLE_BASE..ACT_PREVIEW_CHIP_TOGGLE_BASE + 4)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_CHIP_TOGGLE_BASE) as usize;
                self.preview.chips_active[idx] = !self.preview.chips_active[idx];
            }
            id if (ACT_PREVIEW_MULTISELECT_OPT_BASE..ACT_PREVIEW_MULTISELECT_OPT_BASE + 4)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_MULTISELECT_OPT_BASE) as usize;
                self.preview.multiselect_selected[idx] = !self.preview.multiselect_selected[idx];
            }
            id if (ACT_PREVIEW_SONNER_DISMISS_BASE..ACT_PREVIEW_SONNER_DISMISS_BASE + 2)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_SONNER_DISMISS_BASE) as usize;
                self.preview.sonner_dismissed[idx] = true;
            }
            id if (ACT_SIDEBAR_SECTION_BASE..ACT_SIDEBAR_SECTION_BASE + 8).contains(&id) => {
                let idx = (id - ACT_SIDEBAR_SECTION_BASE) as usize;
                self.sidebar_sections_open[idx] = !self.sidebar_sections_open[idx];
            }
            id if (ACT_PREVIEW_ITABS_SELECT_BASE..ACT_PREVIEW_ITABS_SELECT_BASE + 4)
                .contains(&id) =>
            {
                self.preview.itabs_active = (id - ACT_PREVIEW_ITABS_SELECT_BASE) as usize;
            }
            id if (ACT_PREVIEW_ITABS_CLOSE_BASE..ACT_PREVIEW_ITABS_CLOSE_BASE + 3)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_ITABS_CLOSE_BASE) as usize;
                self.preview.itabs_open[idx] = false;
                let open_count = self.preview.itabs_open.iter().filter(|&&v| v).count();
                if open_count == 0 {
                    self.preview.itabs_active = 0;
                } else if self.preview.itabs_active >= open_count {
                    self.preview.itabs_active = open_count - 1;
                }
            }
            id if (ACT_PREVIEW_ITABS_VARIANT_BASE..ACT_PREVIEW_ITABS_VARIANT_BASE + 3)
                .contains(&id) =>
            {
                self.preview.itabs_variant = match id - ACT_PREVIEW_ITABS_VARIANT_BASE {
                    1 => TabVariant::Pill,
                    2 => TabVariant::Enclosed,
                    _ => TabVariant::Underline,
                };
            }
            id if (ACT_PREVIEW_MDIALOG_SIZE_BASE..ACT_PREVIEW_MDIALOG_SIZE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.mdialog_size = match id - ACT_PREVIEW_MDIALOG_SIZE_BASE {
                    0 => DialogSize::Sm,
                    2 => DialogSize::Lg,
                    3 => DialogSize::Xl,
                    _ => DialogSize::Md,
                };
            }
            id if (ACT_PREVIEW_MDIALOG_TONE_BASE..ACT_PREVIEW_MDIALOG_TONE_BASE + 4)
                .contains(&id) =>
            {
                self.preview.mdialog_tone = match id - ACT_PREVIEW_MDIALOG_TONE_BASE {
                    0 => DialogTone::Neutral,
                    2 => DialogTone::Warning,
                    3 => DialogTone::Destructive,
                    _ => DialogTone::Info,
                };
            }
            ACT_NAV_TYPESET => self.navigate_to(Route::Typeset),
            ACT_TYPESET_TAB_DOCS => {
                self.typeset_builder_mode = false;
            }
            ACT_TYPESET_TAB_BUILDER => {
                self.typeset_builder_mode = true;
            }
            ACT_TYPESET_FONT_TOGGLE => {
                let next = if self.typeset_config.body_family == FontFamily::Mono {
                    FontFamily::Sans
                } else {
                    FontFamily::Mono
                };
                self.typeset_config.body_family = next;
                self.typeset_config.heading_family = next;
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            ACT_TYPESET_STREAM_NEXT => {
                self.typeset_stream_count = (self.typeset_stream_count + 1).min(6);
            }
            ACT_TYPESET_STREAM_RESET => {
                self.typeset_stream_count = 1;
            }
            ACT_TYPESET_COPY_CODE => {
                let fn_name = match self.typeset_preset {
                    Some(p) => format!("typeset_{}", p.slug()),
                    None => "typeset_custom".to_string(),
                };
                let snippet = self.typeset_config.rust_preset_code(&fn_name);
                copy_to_clipboard(&snippet);
                self.typeset_code_copied = true;
            }
            ACT_PREVIEW_TYPESET_OPEN_BUILDER => {
                self.typeset_builder_mode = true;
                self.navigate_to(Route::Typeset);
            }
            id if (ACT_TYPESET_PRESET_BASE..ACT_TYPESET_PRESET_BASE + 5).contains(&id) => {
                let idx = (id - ACT_TYPESET_PRESET_BASE) as usize;
                let preset = TypesetPreset::ALL[idx];
                self.typeset_preset = Some(preset);
                self.typeset_config = preset.config();
                self.typeset_code_copied = false;
            }
            id if (ACT_TYPESET_CONTEXT_BASE..ACT_TYPESET_CONTEXT_BASE + 3).contains(&id) => {
                self.typeset_context = (id - ACT_TYPESET_CONTEXT_BASE) as usize;
            }
            id if (ACT_TYPESET_MEASURE_BASE..ACT_TYPESET_MEASURE_BASE + 4).contains(&id) => {
                self.typeset_config.measure = match id - ACT_TYPESET_MEASURE_BASE {
                    1 => Some(540.0),
                    2 => Some(680.0),
                    3 => Some(780.0),
                    _ => None,
                };
                self.typeset_preset = None;
                self.typeset_code_copied = false;
            }
            id if (ACT_PREVIEW_TYPESET_PRESET_BASE..ACT_PREVIEW_TYPESET_PRESET_BASE + 5)
                .contains(&id) =>
            {
                let idx = (id - ACT_PREVIEW_TYPESET_PRESET_BASE) as usize;
                self.preview.typeset_preview_preset = TypesetPreset::ALL[idx];
            }
            id if (ACT_TOC_SECTION_BASE..ACT_TOC_SECTION_BASE + 20).contains(&id) => {
                let idx = (id - ACT_TOC_SECTION_BASE) as usize;
                let entries = self.current_toc_entries();
                if let Some(&(_, anchor)) = entries.get(idx) {
                    self.pending_toc_anchor
                        .set(Some((self.current_main_scroll_id(), anchor)));
                }
            }
            id if (ACT_PALETTE_ITEM_BASE..ACT_PALETTE_ITEM_BASE + COMPONENTS.len() as u64 + 12)
                .contains(&id) =>
            {
                let idx = (id - ACT_PALETTE_ITEM_BASE) as usize;
                let base = COMPONENTS.len();
                if let Some(doc) = COMPONENTS.get(idx) {
                    self.navigate_to(Route::ComponentDetail(doc.id));
                } else {
                    match idx - base {
                        0 => self.navigate_to(Route::ComponentsIndex),
                        1 => {
                            self.theme_studio.mode = self.theme_studio.mode.toggle();
                            self.preset = if self.theme_studio.mode.is_dark() {
                                crate::ThemePreset::Dark
                            } else {
                                crate::ThemePreset::Light
                            };
                            self.rebuild_theme();
                        }
                        2 => self.navigate_to(Route::Typeset),
                        3 => self.navigate_to(Route::Benchmarks),
                        4 => self.navigate_to(Route::Ai),
                        5 => self.navigate_to(Route::Icons),
                        6 => self.navigate_to(Route::Blocks),
                        7 => self.navigate_to(Route::Charts),
                        8 => self.navigate_to(Route::Themes),
                        9 => self.navigate_to(Route::Motion),
                        10 => self.navigate_to(Route::Changelog),
                        11 => crate::browser_interop::open_external_url(
                            crate::changelog::parser::CRATES_IO_ROOT_URL,
                        ),
                        _ => {}
                    }
                }
                self.palette_open = false;
            }
            _ => return false,
        }
        true
    }
}
