//! Interactive state and action IDs for `/docs/components/checkbox` and `/docs/components/combobox`.

use eayui_core::ActionId;

// ---------------------------------------------------------------------------
// Checkbox action IDs (4200..4249)
// ---------------------------------------------------------------------------

/// Toggle hero demo "Accept terms and conditions" checkbox.
pub const ACT_CB_DEMO_TERMS: ActionId = 4200;
/// Toggle hero demo "Accept terms with description" checkbox.
pub const ACT_CB_DEMO_DESC: ActionId = 4201;
/// Toggle hero demo interactive "Enable notifications" card checkbox.
pub const ACT_CB_DEMO_CARD: ActionId = 4202;
/// Toggle Controlled Checked State example checkbox.
pub const ACT_CB_CONTROLLED: ActionId = 4203;
/// Toggle Invalid State example checkbox.
pub const ACT_CB_INVALID: ActionId = 4204;
/// Toggle Basic example checkbox.
pub const ACT_CB_BASIC: ActionId = 4205;
/// Toggle Description example checkbox.
pub const ACT_CB_DESC: ActionId = 4206;
/// Base action ID for Checkbox Group items (`4210..4214`).
pub const ACT_CB_GROUP_BASE: ActionId = 4210;
/// Select-all header checkbox in Checkbox Table example.
pub const ACT_CB_TABLE_ALL: ActionId = 4215;
/// Base action ID for Checkbox Table rows (`4216..4220`).
pub const ACT_CB_TABLE_ROW_BASE: ActionId = 4216;
/// Base action ID for Checkbox RTL items (`4222..4225`).
pub const ACT_CB_RTL_BASE: ActionId = 4222;

// ---------------------------------------------------------------------------
// Combobox action IDs (4300..4639)
// ---------------------------------------------------------------------------

/// Per-instance action stride (30 IDs reserved per combobox slot).
pub const COMBO_SLOT_STRIDE: ActionId = 30;
/// Base action ID for all combobox slots (`0..11`, spanning `4300..4630`).
pub const ACT_COMBO_BASE: ActionId = 4300;
/// Quick-filter preset action IDs for the Auto Highlight example (`4630..4634`).
pub const ACT_COMBO_AUTOHI_PRESET_BASE: ActionId = 4630;

/// Returns the toggle/focus action ID for combobox `slot`.
#[must_use]
pub const fn combo_act_toggle(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE
}

/// Returns the input-click/focus action ID for combobox `slot`.
#[must_use]
pub const fn combo_act_focus(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE + 1
}

/// Returns the clear action ID for combobox `slot`.
#[must_use]
pub const fn combo_act_clear(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE + 2
}

/// Returns the dismiss action ID for combobox `slot`.
#[must_use]
pub const fn combo_act_dismiss(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE + 3
}

/// Returns the base option-selection action ID (`+ option_index`, up to 12 options) for `slot`.
#[must_use]
pub const fn combo_act_opt_base(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE + 4
}

/// Returns the base chip-removal action ID (`+ option_index`, up to 10 options) for `slot`.
#[must_use]
pub const fn combo_act_chip_base(slot: u8) -> ActionId {
    ACT_COMBO_BASE + (slot as ActionId) * COMBO_SLOT_STRIDE + 16
}

/// Typed message for toggling combobox `slot`.
#[must_use]
pub const fn combo_msg_toggle(slot: u8) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
        (slot as usize) * COMBO_SLOT_STRIDE as usize,
    )))
}

/// Typed message for focusing combobox `slot`.
#[must_use]
pub const fn combo_msg_focus(slot: u8) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
        (slot as usize) * COMBO_SLOT_STRIDE as usize + 1,
    )))
}

/// Typed message for clearing combobox `slot`.
#[must_use]
pub const fn combo_msg_clear(slot: u8) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
        (slot as usize) * COMBO_SLOT_STRIDE as usize + 2,
    )))
}

/// Typed message for dismissing combobox `slot`.
#[must_use]
pub const fn combo_msg_dismiss(slot: u8) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
        (slot as usize) * COMBO_SLOT_STRIDE as usize + 3,
    )))
}

/// Typed message for selecting option `idx` of combobox `slot`.
#[must_use]
pub const fn combo_msg_opt(slot: u8, idx: usize) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
        (slot as usize) * COMBO_SLOT_STRIDE as usize + 4 + idx,
    )))
}

/// Indexed action base for removing chips of combobox `slot`.
pub fn combo_msg_chip_base(slot: u8) -> impl Fn(usize) -> crate::Msg + 'static {
    let base = (slot as usize) * COMBO_SLOT_STRIDE as usize + 16;
    move |i| {
        crate::Msg::Demo(crate::DemoMsg::Combo(crate::demo_msg::ComboMsg::ComboBase(
            base + i,
        )))
    }
}

/// Slot indices for the 11 live Combobox instances in `eayui-docs`.
pub const COMBO_SLOT_DEMO: u8 = 0;
/// Basic combobox slot.
pub const COMBO_SLOT_BASIC: u8 = 1;
/// Multiple chips combobox slot.
pub const COMBO_SLOT_MULTI: u8 = 2;
/// Clear button combobox slot.
pub const COMBO_SLOT_CLEAR: u8 = 3;
/// Groups combobox slot.
pub const COMBO_SLOT_GROUPS: u8 = 4;
/// Custom items combobox slot.
pub const COMBO_SLOT_CUSTOM: u8 = 5;
/// Invalid combobox slot.
pub const COMBO_SLOT_INVALID: u8 = 6;
/// Auto highlight combobox slot.
pub const COMBO_SLOT_AUTOHI: u8 = 7;
/// Popup trigger combobox slot.
pub const COMBO_SLOT_POPUP: u8 = 8;
/// Input group addon combobox slot.
pub const COMBO_SLOT_INPUT_GROUP: u8 = 9;
/// RTL combobox slot.
pub const COMBO_SLOT_RTL: u8 = 10;

// ---------------------------------------------------------------------------
// Label & Field demo action IDs (4800..4829)
// ---------------------------------------------------------------------------

/// Toggle hero `label-demo` "Accept terms and conditions" checkbox/label.
pub const ACT_LABEL_DEMO_TERMS: ActionId = 4800;
/// Base action ID to focus any Label/Field demo text input (`4801..4807`).
pub const ACT_LABEL_FOCUS_BASE: ActionId = 4801;
/// Cycle expiry month in `field-demo` payment form.
pub const ACT_LABEL_FIELD_MONTH_NEXT: ActionId = 4810;
/// Cycle expiry year in `field-demo` payment form.
pub const ACT_LABEL_FIELD_YEAR_NEXT: ActionId = 4811;
/// Toggle "Same as shipping address" in `field-demo`.
pub const ACT_LABEL_FIELD_SAME_ADDR: ActionId = 4812;
/// Validate & submit `field-demo` payment form.
pub const ACT_LABEL_FIELD_SUBMIT: ActionId = 4813;
/// Reset `field-demo` payment form to defaults.
pub const ACT_LABEL_FIELD_RESET: ActionId = 4814;
/// Toggle RTL terms checkbox/label in `label-rtl`.
pub const ACT_LABEL_RTL_TERMS: ActionId = 4815;

/// Input slot: Hero / Usage email address.
pub const LABEL_FIELD_EMAIL: u8 = 0;
/// Input slot: `field-demo` Name on Card.
pub const LABEL_FIELD_CARD_NAME: u8 = 1;
/// Input slot: `field-demo` Card Number.
pub const LABEL_FIELD_CARD_NUM: u8 = 2;
/// Input slot: `field-demo` CVV.
pub const LABEL_FIELD_CVV: u8 = 3;
/// Input slot: `field-demo` Additional comments.
pub const LABEL_FIELD_COMMENTS: u8 = 4;
/// Input slot: `label-rtl` RTL email address.
pub const LABEL_FIELD_RTL_EMAIL: u8 = 5;

// ---------------------------------------------------------------------------
// Switch demo action IDs (4830..4849)
// ---------------------------------------------------------------------------

/// Toggle `switch-description` example switch.
pub const ACT_SW_DESC: ActionId = 4830;
/// Base action ID for `switch-choice-card` cards (`4831..4834`).
pub const ACT_SW_CARD_BASE: ActionId = 4831;
/// Toggle `switch-invalid` example switch.
pub const ACT_SW_INVALID: ActionId = 4835;
/// Base action ID for `switch-sizes` (`Sm`, `Md`, `Lg`) switches (`4836..4839`).
pub const ACT_SW_SIZE_BASE: ActionId = 4836;
/// Base action ID for `switch-rtl` switches (`4840..4843`).
pub const ACT_SW_RTL_BASE: ActionId = 4840;

/// Interactive state for a single [`eayui_components::Combobox`] instance.
#[derive(Debug, Clone)]
pub struct ComboInstance {
    /// Whether the dropdown list is currently open.
    pub open: bool,
    /// Selected single option index.
    pub selected: Option<usize>,
    /// Live search/filter query text.
    pub query: String,
    /// Highlighted filtered row index for keyboard/auto-highlight navigation.
    pub highlighted: Option<usize>,
}

impl ComboInstance {
    /// Creates a new closed [`ComboInstance`] with optional initial selection.
    #[must_use]
    pub fn new(selected: Option<usize>) -> Self {
        Self {
            open: false,
            selected,
            query: String::new(),
            highlighted: None,
        }
    }
}

/// Combined interactive demo state for `/docs/components/checkbox` and `/docs/components/combobox`.
#[derive(Debug, Clone)]
pub struct FormsDemoState {
    /// Hero Checkbox demo: "Accept terms and conditions".
    pub cb_demo_terms: bool,
    /// Hero Checkbox demo: "Accept terms" with description.
    pub cb_demo_desc: bool,
    /// Hero Checkbox demo: interactive "Enable notifications" card.
    pub cb_demo_card: bool,
    /// Controlled Checked State example toggle.
    pub cb_controlled: bool,
    /// Invalid State example toggle (`false` shows invalid styling until accepted).
    pub cb_invalid_accepted: bool,
    /// Basic example checkbox.
    pub cb_basic: bool,
    /// Description example checkbox.
    pub cb_desc: bool,
    /// Group example flags (`Hard disks`, `External disks`, `CDs, DVDs, and iPods`, `Connected servers`).
    pub cb_group: [bool; 4],
    /// Table example row selection flags.
    pub cb_table_rows: [bool; 4],
    /// RTL example flags.
    pub cb_rtl: [bool; 3],
    /// Multi-select chip indices for `COMBO_SLOT_MULTI`.
    pub combo_multi_selected: Vec<usize>,
    /// All 11 combobox demo instances indexed by `COMBO_SLOT_*`.
    pub combos: [ComboInstance; 11],
    /// Hero `label-demo` "Accept terms and conditions" checked flag.
    pub label_demo_terms: bool,
    /// Live text values for Label & Field demo inputs indexed by `LABEL_FIELD_*`.
    pub label_inputs: [String; 6],
    /// Selected expiry month index (`0..12`) in `field-demo`.
    pub label_field_month: usize,
    /// Selected expiry year index (`0..5`) in `field-demo`.
    pub label_field_year: usize,
    /// "Same as shipping address" toggle in `field-demo`.
    pub label_field_same_addr: bool,
    /// Whether the user has attempted to submit `field-demo` (triggers validation errors/success).
    pub label_field_submitted: bool,
    /// Checked state for `label-rtl` checkbox.
    pub label_rtl_terms: bool,
    /// Focus indicator flag for the hero `label-demo` email input.
    pub label_email_focused: bool,
    /// `switch-description` toggle state.
    pub sw_desc: bool,
    /// `switch-choice-card` toggle states (3 cards).
    pub sw_cards: [bool; 3],
    /// `switch-invalid` toggle state (`false` renders invalid error until accepted).
    pub sw_invalid_accepted: bool,
    /// `switch-sizes` toggle states (`Sm`, `Md`, `Lg`).
    pub sw_sizes: [bool; 3],
    /// `switch-rtl` toggle states (basic, description, choice card).
    pub sw_rtl: [bool; 3],
}

impl Default for FormsDemoState {
    fn default() -> Self {
        let mut auto_hi = ComboInstance::new(None);
        auto_hi.highlighted = Some(0);
        Self {
            cb_demo_terms: true,
            cb_demo_desc: true,
            cb_demo_card: true,
            cb_controlled: false,
            cb_invalid_accepted: false,
            cb_basic: false,
            cb_desc: true,
            cb_group: [true, true, false, false],
            cb_table_rows: [true, false, true, false],
            cb_rtl: [true, false, true],
            combo_multi_selected: vec![0, 2],
            combos: [
                ComboInstance::new(Some(0)), // Demo
                ComboInstance::new(None),    // Basic
                ComboInstance::new(None),    // Multiple
                ComboInstance::new(Some(0)), // Clear
                ComboInstance::new(Some(0)), // Groups
                ComboInstance::new(Some(0)), // Custom
                ComboInstance::new(None),    // Invalid
                auto_hi,                     // AutoHighlight
                ComboInstance::new(Some(0)), // Popup
                ComboInstance::new(Some(1)), // InputGroup
                ComboInstance::new(Some(0)), // RTL
            ],
            label_demo_terms: false,
            label_inputs: [
                "you@example.com".to_string(),
                "Evil Rabbit".to_string(),
                "1234 5678 9012 3456".to_string(),
                "123".to_string(),
                String::new(),
                "user@example.com".to_string(),
            ],
            label_field_month: 5,
            label_field_year: 2,
            label_field_same_addr: true,
            label_field_submitted: false,
            label_rtl_terms: true,
            label_email_focused: false,
            sw_desc: true,
            sw_cards: [true, false, true],
            sw_invalid_accepted: false,
            sw_sizes: [true, true, false],
            sw_rtl: [true, false, true],
        }
    }
}
