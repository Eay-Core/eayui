use eayui_core::ActionId;

/// Base action ID for selecting AspectRatio live preview ratio (`2400..2404`: 16:9, 1:1, 9:16, 4:3).
pub const ACT_AR_RATIO_BASE: ActionId = 2400;

/// Previous month in Calendar Persian/Jalali example.
pub const ACT_CAL_PERSIAN_PREV: ActionId = 2410;
/// Next month in Calendar Persian/Jalali example.
pub const ACT_CAL_PERSIAN_NEXT: ActionId = 2411;
/// Base day click action in Calendar Persian/Jalali example (`2415..2446`).
pub const ACT_CAL_PERSIAN_DAY_BASE: ActionId = 2415;

/// Base timezone chip selector in Calendar TimeZone example (`2450..2455`).
pub const ACT_CAL_TZ_BASE: ActionId = 2450;
/// Previous month in Calendar TimeZone example.
pub const ACT_CAL_TZ_PREV: ActionId = 2456;
/// Next month in Calendar TimeZone example.
pub const ACT_CAL_TZ_NEXT: ActionId = 2457;
/// Base day click action in Calendar TimeZone example (`2460..2491`).
pub const ACT_CAL_TZ_DAY_BASE: ActionId = 2460;

/// Previous month in Calendar Basic example.
pub const ACT_CAL_BASIC_PREV: ActionId = 2495;
/// Next month in Calendar Basic example.
pub const ACT_CAL_BASIC_NEXT: ActionId = 2496;
/// Base day click action in Calendar Basic example (`2500..2531`).
pub const ACT_CAL_BASIC_DAY_BASE: ActionId = 2500;

/// Previous month in Calendar Range example.
pub const ACT_CAL_RANGE_PREV: ActionId = 2535;
/// Next month in Calendar Range example.
pub const ACT_CAL_RANGE_NEXT: ActionId = 2536;
/// Base day click action in Calendar Range example (`2540..2571`).
pub const ACT_CAL_RANGE_DAY_BASE: ActionId = 2540;

/// Previous month in Calendar Month & Year Selector example.
pub const ACT_CAL_CAP_PREV_M: ActionId = 2575;
/// Next month in Calendar Month & Year Selector example.
pub const ACT_CAL_CAP_NEXT_M: ActionId = 2576;
/// Previous year in Calendar Month & Year Selector example.
pub const ACT_CAL_CAP_PREV_Y: ActionId = 2577;
/// Next year in Calendar Month & Year Selector example.
pub const ACT_CAL_CAP_NEXT_Y: ActionId = 2578;
/// Base day click action in Calendar Month & Year Selector example (`2580..2611`).
pub const ACT_CAL_CAP_DAY_BASE: ActionId = 2580;

/// Previous month in Calendar Presets example.
pub const ACT_CAL_PRESET_PREV: ActionId = 2615;
/// Next month in Calendar Presets example.
pub const ACT_CAL_PRESET_NEXT: ActionId = 2616;
/// Base day click action in Calendar Presets example (`2620..2651`).
pub const ACT_CAL_PRESET_DAY_BASE: ActionId = 2620;
/// Base quick-preset button action in Calendar Presets example (`2655..2660`).
pub const ACT_CAL_PRESET_BTN_BASE: ActionId = 2655;

/// Previous month in Calendar Date & Time Picker example.
pub const ACT_CAL_TIME_PREV: ActionId = 2665;
/// Next month in Calendar Date & Time Picker example.
pub const ACT_CAL_TIME_NEXT: ActionId = 2666;
/// Base day click action in Calendar Date & Time Picker example (`2670..2701`).
pub const ACT_CAL_TIME_DAY_BASE: ActionId = 2670;
/// Decrement start time by 15 minutes.
pub const ACT_CAL_TIME_START_DEC: ActionId = 2705;
/// Increment start time by 15 minutes.
pub const ACT_CAL_TIME_START_INC: ActionId = 2706;
/// Decrement end time by 15 minutes.
pub const ACT_CAL_TIME_END_DEC: ActionId = 2707;
/// Increment end time by 15 minutes.
pub const ACT_CAL_TIME_END_INC: ActionId = 2708;

/// Previous month in Calendar Booked Dates example.
pub const ACT_CAL_BOOKED_PREV: ActionId = 2710;
/// Next month in Calendar Booked Dates example.
pub const ACT_CAL_BOOKED_NEXT: ActionId = 2711;
/// Base day click action in Calendar Booked Dates example (`2715..2746`).
pub const ACT_CAL_BOOKED_DAY_BASE: ActionId = 2715;

/// Base cell-size preset selector in Calendar Custom Cell Size example (`2750..2753`).
pub const ACT_CAL_SIZE_BASE: ActionId = 2750;
/// Previous month in Calendar Custom Cell Size example.
pub const ACT_CAL_SIZE_PREV: ActionId = 2755;
/// Next month in Calendar Custom Cell Size example.
pub const ACT_CAL_SIZE_NEXT: ActionId = 2756;
/// Base day click action in Calendar Custom Cell Size example (`2760..2791`).
pub const ACT_CAL_SIZE_DAY_BASE: ActionId = 2760;

/// Previous month in Calendar Week Numbers example.
pub const ACT_CAL_WEEK_PREV: ActionId = 2795;
/// Next month in Calendar Week Numbers example.
pub const ACT_CAL_WEEK_NEXT: ActionId = 2796;
/// Base day click action in Calendar Week Numbers example (`2800..2831`).
pub const ACT_CAL_WEEK_DAY_BASE: ActionId = 2800;

/// Previous month in Calendar RTL example.
pub const ACT_CAL_RTL_PREV: ActionId = 2835;
/// Next month in Calendar RTL example.
pub const ACT_CAL_RTL_NEXT: ActionId = 2836;
/// Base day click action in Calendar RTL example (`2840..2871`).
pub const ACT_CAL_RTL_DAY_BASE: ActionId = 2840;

/// Sample timezones cycled in the Calendar TimeZone example.
pub const CAL_TIMEZONES: [&str; 5] = [
    "UTC",
    "America/New_York",
    "Europe/London",
    "Asia/Jakarta",
    "Asia/Tokyo",
];

/// Sample booked day numbers in the Calendar Booked Dates example.
pub const CAL_BOOKED_DAYS: [u32; 7] = [6, 7, 14, 15, 16, 22, 23];

/// Interactive state backing all 11 Calendar doc showcase sections.
pub struct CalendarDemoState {
    /// Persian/Jalali calendar `(year, month, selected_day)`.
    pub persian: (i32, u32, Option<u32>),
    /// TimeZone example `(year, month, selected_day)` and selected timezone index.
    pub tz_date: (i32, u32, Option<u32>),
    /// Active timezone index (`0..5`).
    pub tz_idx: usize,
    /// Basic example `(year, month, selected_day)`.
    pub basic: (i32, u32, Option<u32>),
    /// Range example `(year, month)`, inclusive range, and click phase.
    pub range_ym: (i32, u32),
    /// Selected range `(start, end)` in Range Calendar example.
    pub range: Option<(u32, u32)>,
    /// Whether the next click completes the range end date.
    pub range_selecting_end: bool,
    /// Month & Year Selector example `(year, month, selected_day)`.
    pub caption: (i32, u32, Option<u32>),
    /// Presets example `(year, month, selected_day)`.
    pub presets: (i32, u32, Option<u32>),
    /// Date & Time Picker example `(year, month, selected_day)`.
    pub time_date: (i32, u32, Option<u32>),
    /// Start time in minutes from midnight (`10:30` = `630`).
    pub time_start_min: u32,
    /// End time in minutes from midnight (`12:30` = `750`).
    pub time_end_min: u32,
    /// Booked Dates example `(year, month, selected_day)`.
    pub booked: (i32, u32, Option<u32>),
    /// Custom Cell Size example `(year, month, selected_day)` and tier index (`0=32px, 1=42px, 2=48px`).
    pub custom_date: (i32, u32, Option<u32>),
    /// Active custom cell size tier (`0..3`).
    pub custom_size_idx: usize,
    /// Week Numbers example `(year, month, selected_day)`.
    pub week: (i32, u32, Option<u32>),
    /// RTL example `(year, month, selected_day)`.
    pub rtl: (i32, u32, Option<u32>),
}

impl Default for CalendarDemoState {
    fn default() -> Self {
        Self {
            persian: (1405, 3, Some(23)),
            tz_date: (2026, 6, Some(13)),
            tz_idx: 3,
            basic: (2026, 6, Some(13)),
            range_ym: (2026, 6),
            range: Some((8, 16)),
            range_selecting_end: false,
            caption: (2026, 6, Some(13)),
            presets: (2026, 6, Some(13)),
            time_date: (2026, 6, Some(13)),
            time_start_min: 10 * 60 + 30,
            time_end_min: 12 * 60 + 30,
            booked: (2026, 6, Some(11)),
            custom_date: (2026, 6, Some(13)),
            custom_size_idx: 1,
            week: (2026, 6, Some(13)),
            rtl: (2026, 6, Some(13)),
        }
    }
}
