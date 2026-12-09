use eayui_core::ActionId;

/// Base action ID for quick presets inside the main `DatePicker` demo (`2000..2004`).
pub const ACT_PREVIEW_DP_PRESET_BASE: ActionId = 2000;
/// Clears the selected date in the main `DatePicker` demo.
pub const ACT_PREVIEW_DP_CLEAR: ActionId = 2005;

/// Toggle open/close on the Basic Date Picker example.
pub const ACT_DP_BASIC_TOGGLE: ActionId = 2010;
/// Previous month in the Basic Date Picker example.
pub const ACT_DP_BASIC_PREV: ActionId = 2011;
/// Next month in the Basic Date Picker example.
pub const ACT_DP_BASIC_NEXT: ActionId = 2012;
/// Base day click action in the Basic Date Picker example (`2020..2051`).
pub const ACT_DP_BASIC_DAY_BASE: ActionId = 2020;

/// Toggle open/close on the Range Picker example.
pub const ACT_DP_RANGE_TOGGLE: ActionId = 2060;
/// Previous month in the Range Picker example.
pub const ACT_DP_RANGE_PREV: ActionId = 2061;
/// Next month in the Range Picker example.
pub const ACT_DP_RANGE_NEXT: ActionId = 2062;
/// Base day click action in the Range Picker example (`2070..2101`).
pub const ACT_DP_RANGE_DAY_BASE: ActionId = 2070;
/// Base quick-range preset action in the Range Picker example (`2105..2109`).
pub const ACT_DP_RANGE_PRESET_BASE: ActionId = 2105;

/// Toggle open/close on the Date of Birth example.
pub const ACT_DP_DOB_TOGGLE: ActionId = 2110;
/// Previous month in the Date of Birth example.
pub const ACT_DP_DOB_PREV_MONTH: ActionId = 2111;
/// Next month in the Date of Birth example.
pub const ACT_DP_DOB_NEXT_MONTH: ActionId = 2112;
/// Previous year in the Date of Birth example.
pub const ACT_DP_DOB_PREV_YEAR: ActionId = 2113;
/// Next year in the Date of Birth example.
pub const ACT_DP_DOB_NEXT_YEAR: ActionId = 2114;
/// Base day click action in the Date of Birth example (`2120..2151`).
pub const ACT_DP_DOB_DAY_BASE: ActionId = 2120;

/// Focus the editable text input in the Input Date Picker example.
pub const ACT_DP_INPUT_FOCUS: ActionId = 2160;
/// Toggle the calendar popover in the Input Date Picker example.
pub const ACT_DP_INPUT_TOGGLE: ActionId = 2161;
/// Previous month in the Input Date Picker example.
pub const ACT_DP_INPUT_PREV: ActionId = 2162;
/// Next month in the Input Date Picker example.
pub const ACT_DP_INPUT_NEXT: ActionId = 2163;
/// Base day click action in the Input Date Picker example (`2170..2201`).
pub const ACT_DP_INPUT_DAY_BASE: ActionId = 2170;

/// Toggle the calendar popover in the Time Picker example.
pub const ACT_DP_TIME_TOGGLE: ActionId = 2210;
/// Previous month in the Time Picker example.
pub const ACT_DP_TIME_PREV: ActionId = 2211;
/// Next month in the Time Picker example.
pub const ACT_DP_TIME_NEXT: ActionId = 2212;
/// Base day click action in the Time Picker example (`2220..2251`).
pub const ACT_DP_TIME_DAY_BASE: ActionId = 2220;
/// Focus the time text input in the Time Picker example.
pub const ACT_DP_TIME_FOCUS: ActionId = 2255;
/// Step time down by 15 minutes in the Time Picker example.
pub const ACT_DP_TIME_DEC: ActionId = 2256;
/// Step time up by 15 minutes in the Time Picker example.
pub const ACT_DP_TIME_INC: ActionId = 2257;

/// Focus the natural-language text input in the Natural Language Picker example.
pub const ACT_DP_NAT_FOCUS: ActionId = 2260;
/// Toggle the calendar popover in the Natural Language Picker example.
pub const ACT_DP_NAT_TOGGLE: ActionId = 2261;
/// Previous month in the Natural Language Picker example.
pub const ACT_DP_NAT_PREV: ActionId = 2262;
/// Next month in the Natural Language Picker example.
pub const ACT_DP_NAT_NEXT: ActionId = 2263;
/// Base day click action in the Natural Language Picker example (`2270..2301`).
pub const ACT_DP_NAT_DAY_BASE: ActionId = 2270;
/// Base quick-phrase chip action in the Natural Language Picker example (`2305..2310`).
pub const ACT_DP_NAT_CHIP_BASE: ActionId = 2305;

/// Toggle open/close on the RTL Date Picker example.
pub const ACT_DP_RTL_TOGGLE: ActionId = 2320;
/// Previous month in the RTL Date Picker example.
pub const ACT_DP_RTL_PREV: ActionId = 2321;
/// Next month in the RTL Date Picker example.
pub const ACT_DP_RTL_NEXT: ActionId = 2322;
/// Base day click action in the RTL Date Picker example (`2330..2361`).
pub const ACT_DP_RTL_DAY_BASE: ActionId = 2330;

/// Built-in natural-language quick phrases for the Natural Language Date Picker example.
pub const DP_NATURAL_PHRASES: [&str; 5] = [
    "Tomorrow",
    "In 2 days",
    "Next Monday",
    "Next week",
    "Dec 25",
];
