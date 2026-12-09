use crate::DocsApp;
use crate::previews::*;
use eayui_components::add_days;
use eayui_core::ActionId;

const REF_YEAR: i32 = 2026;
const REF_MONTH: u32 = 6;
const REF_DAY: u32 = 13;

fn step_ym(year: &mut i32, month: &mut u32, delta: i32) {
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

impl DocsApp {
    /// Handles `AspectRatio` preview ratio selection and all 11 `Calendar` example actions (`2400..=2880`).
    pub(crate) fn handle_calendar_ar_actions(&mut self, action_id: ActionId) -> bool {
        let cal = &mut self.preview.cal_demo;
        match action_id {
            // AspectRatio preview switcher
            id if (ACT_AR_RATIO_BASE..ACT_AR_RATIO_BASE + 4).contains(&id) => {
                self.preview.ar_ratio_idx = (id - ACT_AR_RATIO_BASE) as usize;
            }

            // 1. Persian / Jalali Calendar
            ACT_CAL_PERSIAN_PREV => step_ym(&mut cal.persian.0, &mut cal.persian.1, -1),
            ACT_CAL_PERSIAN_NEXT => step_ym(&mut cal.persian.0, &mut cal.persian.1, 1),
            id if (ACT_CAL_PERSIAN_DAY_BASE..ACT_CAL_PERSIAN_DAY_BASE + 31).contains(&id) => {
                cal.persian.2 = Some((id - ACT_CAL_PERSIAN_DAY_BASE) as u32 + 1);
            }

            // 2. TimeZone Calendar
            id if (ACT_CAL_TZ_BASE..ACT_CAL_TZ_BASE + 5).contains(&id) => {
                cal.tz_idx = (id - ACT_CAL_TZ_BASE) as usize;
            }
            ACT_CAL_TZ_PREV => step_ym(&mut cal.tz_date.0, &mut cal.tz_date.1, -1),
            ACT_CAL_TZ_NEXT => step_ym(&mut cal.tz_date.0, &mut cal.tz_date.1, 1),
            id if (ACT_CAL_TZ_DAY_BASE..ACT_CAL_TZ_DAY_BASE + 31).contains(&id) => {
                cal.tz_date.2 = Some((id - ACT_CAL_TZ_DAY_BASE) as u32 + 1);
            }

            // 3. Basic Calendar
            ACT_CAL_BASIC_PREV => step_ym(&mut cal.basic.0, &mut cal.basic.1, -1),
            ACT_CAL_BASIC_NEXT => step_ym(&mut cal.basic.0, &mut cal.basic.1, 1),
            id if (ACT_CAL_BASIC_DAY_BASE..ACT_CAL_BASIC_DAY_BASE + 31).contains(&id) => {
                cal.basic.2 = Some((id - ACT_CAL_BASIC_DAY_BASE) as u32 + 1);
            }

            // 4. Range Calendar
            ACT_CAL_RANGE_PREV => {
                step_ym(&mut cal.range_ym.0, &mut cal.range_ym.1, -1);
                cal.range = None;
                cal.range_selecting_end = false;
            }
            ACT_CAL_RANGE_NEXT => {
                step_ym(&mut cal.range_ym.0, &mut cal.range_ym.1, 1);
                cal.range = None;
                cal.range_selecting_end = false;
            }
            id if (ACT_CAL_RANGE_DAY_BASE..ACT_CAL_RANGE_DAY_BASE + 31).contains(&id) => {
                let d = (id - ACT_CAL_RANGE_DAY_BASE) as u32 + 1;
                if cal.range_selecting_end {
                    let start = cal.range.map(|(a, _)| a).unwrap_or(d);
                    cal.range = Some(if start <= d { (start, d) } else { (d, start) });
                    cal.range_selecting_end = false;
                } else {
                    cal.range = Some((d, d));
                    cal.range_selecting_end = true;
                }
            }

            // 5. Month & Year Selector
            ACT_CAL_CAP_PREV_M => step_ym(&mut cal.caption.0, &mut cal.caption.1, -1),
            ACT_CAL_CAP_NEXT_M => step_ym(&mut cal.caption.0, &mut cal.caption.1, 1),
            ACT_CAL_CAP_PREV_Y => cal.caption.0 = (cal.caption.0 - 1).max(1950),
            ACT_CAL_CAP_NEXT_Y => cal.caption.0 = (cal.caption.0 + 1).min(2050),
            id if (ACT_CAL_CAP_DAY_BASE..ACT_CAL_CAP_DAY_BASE + 31).contains(&id) => {
                cal.caption.2 = Some((id - ACT_CAL_CAP_DAY_BASE) as u32 + 1);
            }

            // 6. Presets
            ACT_CAL_PRESET_PREV => step_ym(&mut cal.presets.0, &mut cal.presets.1, -1),
            ACT_CAL_PRESET_NEXT => step_ym(&mut cal.presets.0, &mut cal.presets.1, 1),
            id if (ACT_CAL_PRESET_DAY_BASE..ACT_CAL_PRESET_DAY_BASE + 31).contains(&id) => {
                cal.presets.2 = Some((id - ACT_CAL_PRESET_DAY_BASE) as u32 + 1);
            }
            id if (ACT_CAL_PRESET_BTN_BASE..ACT_CAL_PRESET_BTN_BASE + 5).contains(&id) => {
                let delta = match id - ACT_CAL_PRESET_BTN_BASE {
                    1 => 1,
                    2 => 3,
                    3 => 7,
                    4 => 14,
                    _ => 0,
                };
                let (y, m, d) = add_days(REF_YEAR, REF_MONTH, REF_DAY, delta);
                cal.presets = (y, m, Some(d));
            }

            // 7. Date & Time Picker
            ACT_CAL_TIME_PREV => step_ym(&mut cal.time_date.0, &mut cal.time_date.1, -1),
            ACT_CAL_TIME_NEXT => step_ym(&mut cal.time_date.0, &mut cal.time_date.1, 1),
            id if (ACT_CAL_TIME_DAY_BASE..ACT_CAL_TIME_DAY_BASE + 31).contains(&id) => {
                cal.time_date.2 = Some((id - ACT_CAL_TIME_DAY_BASE) as u32 + 1);
            }
            ACT_CAL_TIME_START_DEC => {
                cal.time_start_min = (cal.time_start_min + 1440 - 15) % 1440;
            }
            ACT_CAL_TIME_START_INC => {
                cal.time_start_min = (cal.time_start_min + 15) % 1440;
            }
            ACT_CAL_TIME_END_DEC => {
                cal.time_end_min = (cal.time_end_min + 1440 - 15) % 1440;
            }
            ACT_CAL_TIME_END_INC => {
                cal.time_end_min = (cal.time_end_min + 15) % 1440;
            }

            // 8. Booked Dates
            ACT_CAL_BOOKED_PREV => step_ym(&mut cal.booked.0, &mut cal.booked.1, -1),
            ACT_CAL_BOOKED_NEXT => step_ym(&mut cal.booked.0, &mut cal.booked.1, 1),
            id if (ACT_CAL_BOOKED_DAY_BASE..ACT_CAL_BOOKED_DAY_BASE + 31).contains(&id) => {
                let d = (id - ACT_CAL_BOOKED_DAY_BASE) as u32 + 1;
                if !CAL_BOOKED_DAYS.contains(&d) {
                    cal.booked.2 = Some(d);
                }
            }

            // 9. Custom Cell Size
            id if (ACT_CAL_SIZE_BASE..ACT_CAL_SIZE_BASE + 3).contains(&id) => {
                cal.custom_size_idx = (id - ACT_CAL_SIZE_BASE) as usize;
            }
            ACT_CAL_SIZE_PREV => step_ym(&mut cal.custom_date.0, &mut cal.custom_date.1, -1),
            ACT_CAL_SIZE_NEXT => step_ym(&mut cal.custom_date.0, &mut cal.custom_date.1, 1),
            id if (ACT_CAL_SIZE_DAY_BASE..ACT_CAL_SIZE_DAY_BASE + 31).contains(&id) => {
                cal.custom_date.2 = Some((id - ACT_CAL_SIZE_DAY_BASE) as u32 + 1);
            }

            // 10. Week Numbers
            ACT_CAL_WEEK_PREV => step_ym(&mut cal.week.0, &mut cal.week.1, -1),
            ACT_CAL_WEEK_NEXT => step_ym(&mut cal.week.0, &mut cal.week.1, 1),
            id if (ACT_CAL_WEEK_DAY_BASE..ACT_CAL_WEEK_DAY_BASE + 31).contains(&id) => {
                cal.week.2 = Some((id - ACT_CAL_WEEK_DAY_BASE) as u32 + 1);
            }

            // 11. RTL Calendar
            ACT_CAL_RTL_PREV => step_ym(&mut cal.rtl.0, &mut cal.rtl.1, -1),
            ACT_CAL_RTL_NEXT => step_ym(&mut cal.rtl.0, &mut cal.rtl.1, 1),
            id if (ACT_CAL_RTL_DAY_BASE..ACT_CAL_RTL_DAY_BASE + 31).contains(&id) => {
                cal.rtl.2 = Some((id - ACT_CAL_RTL_DAY_BASE) as u32 + 1);
            }

            _ => return false,
        }
        true
    }
}
