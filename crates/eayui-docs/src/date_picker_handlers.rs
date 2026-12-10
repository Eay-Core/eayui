use crate::previews::*;
use crate::{DocsApp, FocusedField};
use eayui_components::{add_days, days_in_month, format_date, parse_natural_date};
use eayui_core::ActionId;

const REF_YEAR: i32 = 2026;
const REF_MONTH: u32 = 6;
const REF_DAY: u32 = 13;

fn step_month(year: &mut i32, month: &mut u32, delta: i32) {
    if delta < 0 {
        if *month <= 1 {
            *month = 12;
            *year -= 1;
        } else {
            *month -= 1;
        }
    } else if *month >= 12 {
        *month = 1;
        *year += 1;
    } else {
        *month += 1;
    }
}

fn format_minutes_hms(total_minutes: u32) -> String {
    let m = total_minutes % (24 * 60);
    format!("{:02}:{:02}:00", m / 60, m % 60)
}

impl DocsApp {
    /// Closes all open DatePicker popovers across the preview and examples.
    pub(crate) fn close_all_date_pickers(&mut self) {
        self.preview.date_picker_open = false;
        self.preview.dp_basic_open = false;
        self.preview.dp_range_open = false;
        self.preview.dp_dob_open = false;
        self.preview.dp_input_open = false;
        self.preview.dp_time_open = false;
        self.preview.dp_nat_open = false;
        self.preview.dp_rtl_open = false;
    }

    /// Synchronizes parsed dates when the user types into Date Input, Time Input, or Natural Language fields.
    pub(crate) fn sync_date_picker_text_field(&mut self, field: FocusedField) {
        match field {
            FocusedField::DateInput => {
                if let Some((y, m, d)) =
                    parse_natural_date(&self.preview.dp_input_text, REF_YEAR, REF_MONTH, REF_DAY)
                {
                    self.preview.dp_input_year = y;
                    self.preview.dp_input_month = m;
                    self.preview.dp_input_day = Some(d);
                }
            }
            FocusedField::DateNaturalInput => {
                if let Some((y, m, d)) =
                    parse_natural_date(&self.preview.dp_nat_text, REF_YEAR, REF_MONTH, REF_DAY)
                {
                    self.preview.dp_nat_year = y;
                    self.preview.dp_nat_month = m;
                    self.preview.dp_nat_day = Some(d);
                }
            }
            FocusedField::DateTimeInput => {
                let parts: Vec<&str> = self.preview.dp_time_text.trim().split(':').collect();
                if parts.len() >= 2
                    && let (Ok(h), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>())
                    && h < 24
                    && m < 60
                {
                    self.preview.dp_time_minutes = h * 60 + m;
                }
            }
            _ => {}
        }
    }

    /// Handles all `DatePicker` preview presets and interactive example actions (`2000..=2365`).
    pub(crate) fn handle_date_picker_actions(&mut self, action_id: ActionId) -> bool {
        match action_id {
            // Main Demo presets
            id if (ACT_PREVIEW_DP_PRESET_BASE..ACT_PREVIEW_DP_PRESET_BASE + 4).contains(&id) => {
                let delta = match id - ACT_PREVIEW_DP_PRESET_BASE {
                    1 => 1,
                    2 => 3,
                    3 => 7,
                    _ => 0,
                };
                let (y, m, d) = add_days(REF_YEAR, REF_MONTH, REF_DAY, delta);
                self.preview.calendar_year = y;
                self.preview.calendar_month = m;
                self.preview.calendar_day = Some(d);
                self.preview.date_picker_open = false;
            }
            ACT_PREVIEW_DP_CLEAR => {
                self.preview.calendar_day = None;
            }

            // 1. Basic
            ACT_DP_BASIC_TOGGLE => {
                self.preview.dp_basic_open = !self.preview.dp_basic_open;
            }
            ACT_DP_BASIC_PREV => {
                step_month(
                    &mut self.preview.dp_basic_year,
                    &mut self.preview.dp_basic_month,
                    -1,
                );
            }
            ACT_DP_BASIC_NEXT => {
                step_month(
                    &mut self.preview.dp_basic_year,
                    &mut self.preview.dp_basic_month,
                    1,
                );
            }
            id if (ACT_DP_BASIC_DAY_BASE..ACT_DP_BASIC_DAY_BASE + 31).contains(&id) => {
                self.preview.dp_basic_day = Some((id - ACT_DP_BASIC_DAY_BASE) as u32 + 1);
                self.preview.dp_basic_open = false;
            }

            // 2. Range Picker
            ACT_DP_RANGE_TOGGLE => {
                self.preview.dp_range_open = !self.preview.dp_range_open;
            }
            ACT_DP_RANGE_PREV => {
                step_month(
                    &mut self.preview.dp_range_year,
                    &mut self.preview.dp_range_month,
                    -1,
                );
                self.preview.dp_range = None;
                self.preview.dp_range_selecting_end = false;
            }
            ACT_DP_RANGE_NEXT => {
                step_month(
                    &mut self.preview.dp_range_year,
                    &mut self.preview.dp_range_month,
                    1,
                );
                self.preview.dp_range = None;
                self.preview.dp_range_selecting_end = false;
            }
            id if (ACT_DP_RANGE_DAY_BASE..ACT_DP_RANGE_DAY_BASE + 31).contains(&id) => {
                let day = (id - ACT_DP_RANGE_DAY_BASE) as u32 + 1;
                if self.preview.dp_range_selecting_end {
                    let start = self.preview.dp_range.map(|(a, _)| a).unwrap_or(day);
                    let range = if start <= day {
                        (start, day)
                    } else {
                        (day, start)
                    };
                    self.preview.dp_range = Some(range);
                    self.preview.dp_range_selecting_end = false;
                } else {
                    self.preview.dp_range = Some((day, day));
                    self.preview.dp_range_selecting_end = true;
                }
            }
            id if (ACT_DP_RANGE_PRESET_BASE..ACT_DP_RANGE_PRESET_BASE + 4).contains(&id) => {
                let dim = days_in_month(self.preview.dp_range_year, self.preview.dp_range_month);
                self.preview.dp_range = Some(match id - ACT_DP_RANGE_PRESET_BASE {
                    0 => (12, 15.min(dim)),
                    1 => (10, 17.min(dim)),
                    2 => (5, 19.min(dim)),
                    _ => (1, dim),
                });
                self.preview.dp_range_selecting_end = false;
            }

            // 3. Date of Birth
            ACT_DP_DOB_TOGGLE => {
                self.preview.dp_dob_open = !self.preview.dp_dob_open;
            }
            ACT_DP_DOB_PREV_MONTH => {
                step_month(
                    &mut self.preview.dp_dob_year,
                    &mut self.preview.dp_dob_month,
                    -1,
                );
            }
            ACT_DP_DOB_NEXT_MONTH => {
                step_month(
                    &mut self.preview.dp_dob_year,
                    &mut self.preview.dp_dob_month,
                    1,
                );
            }
            ACT_DP_DOB_PREV_YEAR => {
                self.preview.dp_dob_year = (self.preview.dp_dob_year - 1).max(1920);
            }
            ACT_DP_DOB_NEXT_YEAR => {
                self.preview.dp_dob_year = (self.preview.dp_dob_year + 1).min(2026);
            }
            id if (ACT_DP_DOB_DAY_BASE..ACT_DP_DOB_DAY_BASE + 31).contains(&id) => {
                self.preview.dp_dob_day = Some((id - ACT_DP_DOB_DAY_BASE) as u32 + 1);
                self.preview.dp_dob_open = false;
            }

            // 4. Input
            ACT_DP_INPUT_FOCUS => {
                let next = self.focused_field != Some(FocusedField::DateInput);
                self.focused_field = next.then_some(FocusedField::DateInput);
            }
            ACT_DP_INPUT_TOGGLE => {
                self.preview.dp_input_open = !self.preview.dp_input_open;
            }
            ACT_DP_INPUT_PREV => {
                step_month(
                    &mut self.preview.dp_input_year,
                    &mut self.preview.dp_input_month,
                    -1,
                );
            }
            ACT_DP_INPUT_NEXT => {
                step_month(
                    &mut self.preview.dp_input_year,
                    &mut self.preview.dp_input_month,
                    1,
                );
            }
            id if (ACT_DP_INPUT_DAY_BASE..ACT_DP_INPUT_DAY_BASE + 31).contains(&id) => {
                let d = (id - ACT_DP_INPUT_DAY_BASE) as u32 + 1;
                self.preview.dp_input_day = Some(d);
                self.preview.dp_input_text =
                    format_date(self.preview.dp_input_year, self.preview.dp_input_month, d);
                self.preview.dp_input_open = false;
            }

            // 5. Time Picker
            ACT_DP_TIME_TOGGLE => {
                self.preview.dp_time_open = !self.preview.dp_time_open;
            }
            ACT_DP_TIME_PREV => {
                step_month(
                    &mut self.preview.dp_time_year,
                    &mut self.preview.dp_time_month,
                    -1,
                );
            }
            ACT_DP_TIME_NEXT => {
                step_month(
                    &mut self.preview.dp_time_year,
                    &mut self.preview.dp_time_month,
                    1,
                );
            }
            id if (ACT_DP_TIME_DAY_BASE..ACT_DP_TIME_DAY_BASE + 31).contains(&id) => {
                self.preview.dp_time_day = Some((id - ACT_DP_TIME_DAY_BASE) as u32 + 1);
                self.preview.dp_time_open = false;
            }
            ACT_DP_TIME_FOCUS => {
                let next = self.focused_field != Some(FocusedField::DateTimeInput);
                self.focused_field = next.then_some(FocusedField::DateTimeInput);
            }
            ACT_DP_TIME_DEC => {
                self.preview.dp_time_minutes = (self.preview.dp_time_minutes + 1440 - 15) % 1440;
                self.preview.dp_time_text = format_minutes_hms(self.preview.dp_time_minutes);
            }
            ACT_DP_TIME_INC => {
                self.preview.dp_time_minutes = (self.preview.dp_time_minutes + 15) % 1440;
                self.preview.dp_time_text = format_minutes_hms(self.preview.dp_time_minutes);
            }

            // 6. Natural Language Picker
            ACT_DP_NAT_FOCUS => {
                let next = self.focused_field != Some(FocusedField::DateNaturalInput);
                self.focused_field = next.then_some(FocusedField::DateNaturalInput);
            }
            ACT_DP_NAT_TOGGLE => {
                self.preview.dp_nat_open = !self.preview.dp_nat_open;
            }
            ACT_DP_NAT_PREV => {
                step_month(
                    &mut self.preview.dp_nat_year,
                    &mut self.preview.dp_nat_month,
                    -1,
                );
            }
            ACT_DP_NAT_NEXT => {
                step_month(
                    &mut self.preview.dp_nat_year,
                    &mut self.preview.dp_nat_month,
                    1,
                );
            }
            id if (ACT_DP_NAT_DAY_BASE..ACT_DP_NAT_DAY_BASE + 31).contains(&id) => {
                let d = (id - ACT_DP_NAT_DAY_BASE) as u32 + 1;
                self.preview.dp_nat_day = Some(d);
                self.preview.dp_nat_text =
                    format_date(self.preview.dp_nat_year, self.preview.dp_nat_month, d);
                self.preview.dp_nat_open = false;
            }
            id if (ACT_DP_NAT_CHIP_BASE..ACT_DP_NAT_CHIP_BASE + 5).contains(&id) => {
                let phrase = DP_NATURAL_PHRASES[(id - ACT_DP_NAT_CHIP_BASE) as usize];
                self.preview.dp_nat_text = phrase.to_string();
                self.sync_date_picker_text_field(FocusedField::DateNaturalInput);
            }

            // 7. RTL
            ACT_DP_RTL_TOGGLE => {
                self.preview.dp_rtl_open = !self.preview.dp_rtl_open;
            }
            ACT_DP_RTL_PREV => {
                step_month(
                    &mut self.preview.dp_rtl_year,
                    &mut self.preview.dp_rtl_month,
                    -1,
                );
            }
            ACT_DP_RTL_NEXT => {
                step_month(
                    &mut self.preview.dp_rtl_year,
                    &mut self.preview.dp_rtl_month,
                    1,
                );
            }
            id if (ACT_DP_RTL_DAY_BASE..ACT_DP_RTL_DAY_BASE + 31).contains(&id) => {
                self.preview.dp_rtl_day = Some((id - ACT_DP_RTL_DAY_BASE) as u32 + 1);
                self.preview.dp_rtl_open = false;
            }

            _ => return false,
        }
        true
    }
}
