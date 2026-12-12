//! Action IDs and interactive demo state for `/docs/components/form-field` (`Field`)
//! and `/docs/components/tabs` (`Tabs`).

use eayui_core::ActionId;

/// Focus actions for interactive inputs inside Field & Tabs demos (`5960..5977`).
pub const ACT_FT_FOCUS_BASE: ActionId = 5960;
/// Number of focusable text inputs across Field & Tabs demos.
pub const FT_FOCUS_COUNT: u8 = 17;

/// Hero Payment Form: toggle expiry month dropdown.
pub const ACT_FT_HERO_MONTH_TOGGLE: ActionId = 5981;
/// Hero Payment Form: select expiry month (`5982..5988`).
pub const ACT_FT_HERO_MONTH_OPT_BASE: ActionId = 5982;
/// Hero Payment Form: toggle expiry year dropdown.
pub const ACT_FT_HERO_YEAR_TOGGLE: ActionId = 5989;
/// Hero Payment Form: select expiry year (`5990..5995`).
pub const ACT_FT_HERO_YEAR_OPT_BASE: ActionId = 5990;
/// Hero Payment Form: toggle "Same as shipping address".
pub const ACT_FT_HERO_BILLING_SAME: ActionId = 5996;
/// Hero Payment Form: submit button.
pub const ACT_FT_HERO_SUBMIT: ActionId = 5997;
/// Hero Payment Form: cancel / reset button.
pub const ACT_FT_HERO_CANCEL: ActionId = 5998;

/// Field Select demo: toggle department dropdown.
pub const ACT_FT_SELECT_TOGGLE: ActionId = 6000;
/// Field Select demo: select department option (`6001..6006`).
pub const ACT_FT_SELECT_OPT_BASE: ActionId = 6001;
/// Field Slider demo: click or drag to adjust budget.
pub const ACT_FT_SLIDER_DRAG: ActionId = 6007;
/// Field Checkbox demo: toggle 3 items (`6010..6013`).
pub const ACT_FT_CB_BASE: ActionId = 6010;
/// Field Radio demo: select subscription plan (`6015..6018`).
pub const ACT_FT_RADIO_BASE: ActionId = 6015;
/// Field Switch demo: toggle 2FA switch.
pub const ACT_FT_SWITCH_2FA: ActionId = 6020;
/// Field Choice Card demo: select compute environment (`6022..6024`).
pub const ACT_FT_CHOICE_CARD_BASE: ActionId = 6022;
/// Field Group demo: toggle notification checkboxes (`6026..6028`).
pub const ACT_FT_GROUP_CB_BASE: ActionId = 6026;
/// Field RTL demo: toggle Arabic notifications switch.
pub const ACT_FT_RTL_SWITCH: ActionId = 6030;
/// Field Responsive demo: select orientation (`0=Vertical, 1=Horizontal, 2=Responsive`).
pub const ACT_FT_RESP_ORIENT_BASE: ActionId = 6032;
/// Field Responsive demo: toggle narrow/wide simulated container width.
pub const ACT_FT_RESP_WIDTH_TOGGLE: ActionId = 6036;
/// Field Validation demo: cycle single error / multi-error list / valid state.
pub const ACT_FT_VAL_MODE_CYCLE: ActionId = 6038;

/// Tabs Hero demo: switch Account / Password (`6050..6052`).
pub const ACT_FT_TABS_HERO_BASE: ActionId = 6050;
/// Tabs Hero demo: save changes action.
pub const ACT_FT_TABS_HERO_SAVE: ActionId = 6053;
/// Tabs Line variant demo (`6055..6058`).
pub const ACT_FT_TABS_LINE_BASE: ActionId = 6055;
/// Tabs Vertical orientation demo (`6060..6063`).
pub const ACT_FT_TABS_VERT_BASE: ActionId = 6060;
/// Tabs Disabled trigger demo (`6065..6068`).
pub const ACT_FT_TABS_DIS_BASE: ActionId = 6065;
/// Tabs Icons demo (`6070..6073`).
pub const ACT_FT_TABS_ICON_BASE: ActionId = 6070;
/// Tabs RTL demo (`6075..6078`).
pub const ACT_FT_TABS_RTL_BASE: ActionId = 6075;

/// Interactive state for the `Field` and `Tabs` Base-Nova doc pages.
pub struct FtDemoState {
    /// Active focused slot (`0..17`) if any text input in Field/Tabs demos is focused.
    pub focused_slot: Option<u8>,
    /// Slot 0: Hero cardholder name.
    pub hero_card_name: String,
    /// Slot 1: Hero card number.
    pub hero_card_number: String,
    /// Slot 2: Hero CVV.
    pub hero_cvv: String,
    /// Slot 3: Hero comments.
    pub hero_comments: String,
    /// Hero expiry month dropdown open flag & selected index.
    pub hero_month_open: bool,
    /// Selected month index (`0..6`).
    pub hero_month_idx: usize,
    /// Hero expiry year dropdown open flag & selected index.
    pub hero_year_open: bool,
    /// Selected year index (`0..5`).
    pub hero_year_idx: usize,
    /// Hero billing address same-as-shipping checkbox.
    pub hero_billing_same: bool,
    /// Hero submit feedback banner text.
    pub hero_status: Option<&'static str>,

    /// Slot 4: Field Input example username.
    pub demo_username: String,
    /// Slot 5: Field Textarea example feedback.
    pub demo_feedback: String,
    /// Field Select example open flag & selected index.
    pub demo_dept_open: bool,
    /// Selected department index (`0..5`).
    pub demo_dept_idx: Option<usize>,
    /// Field Slider example budget in USD (`100..=1000`).
    pub demo_budget: f32,
    /// Slot 6..8: Fieldset street, city, postal code.
    pub demo_street: String,
    /// Slot 7: Fieldset city.
    pub demo_city: String,
    /// Slot 8: Fieldset postal code.
    pub demo_zip: String,
    /// Field Checkbox demo checked flags (`[Hard disks, External disks, Connected servers]`).
    pub demo_cbs: [bool; 3],
    /// Field Radio demo selected plan (`0=Monthly, 1=Yearly, 2=Lifetime`).
    pub demo_radio: usize,
    /// Field Switch demo 2FA enabled flag.
    pub demo_2fa: bool,
    /// Field Choice Card demo selected compute environment (`0=Kubernetes, 1=Virtual Machine`).
    pub demo_choice_card: usize,
    /// Field Group demo checkboxes (`[Responses, Push notifications]`).
    pub demo_group_cbs: [bool; 2],
    /// Slot 9: Field Group email.
    pub demo_group_email: String,
    /// Slot 10: RTL full name.
    pub demo_rtl_name: String,
    /// Field RTL demo switch.
    pub demo_rtl_notify: bool,
    /// Field Responsive demo orientation (`0=Vertical, 1=Horizontal, 2=Responsive`).
    pub demo_resp_orient: usize,
    /// Field Responsive demo simulated wide (`true`) vs narrow (`false`) container.
    pub demo_resp_wide: bool,
    /// Slot 11: Responsive name input.
    pub demo_resp_name: String,
    /// Slot 12: Validation email input.
    pub demo_val_email: String,
    /// Validation error mode (`0=Single Error, 1=Multi-Error List, 2=Valid`).
    pub demo_val_mode: usize,

    /// Tabs Hero active tab (`0=Account, 1=Password`).
    pub tabs_hero_idx: usize,
    /// Slot 13: Tabs Hero account name.
    pub tabs_account_name: String,
    /// Slot 14: Tabs Hero account username.
    pub tabs_account_user: String,
    /// Slot 15: Tabs Hero current password.
    pub tabs_pw_current: String,
    /// Slot 16: Tabs Hero new password.
    pub tabs_pw_new: String,
    /// Tabs Hero saved badge message.
    pub tabs_hero_saved: Option<&'static str>,
    /// Tabs Line variant active index (`0..3`).
    pub tabs_line_idx: usize,
    /// Tabs Vertical orientation active index (`0..3`).
    pub tabs_vert_idx: usize,
    /// Tabs Disabled demo active index (`0..3`, index `2` disabled).
    pub tabs_dis_idx: usize,
    /// Tabs Icons demo active index (`0..3`).
    pub tabs_icon_idx: usize,
    /// Tabs RTL demo active index (`0..3`).
    pub tabs_rtl_idx: usize,
}

impl Default for FtDemoState {
    fn default() -> Self {
        Self {
            focused_slot: None,
            hero_card_name: "Evil Rabbit".to_string(),
            hero_card_number: "1234 5678 9012 3411".to_string(),
            hero_cvv: "123".to_string(),
            hero_comments: String::new(),
            hero_month_open: false,
            hero_month_idx: 2,
            hero_year_open: false,
            hero_year_idx: 2,
            hero_billing_same: true,
            hero_status: None,

            demo_username: "Max Leiter".to_string(),
            demo_feedback: "Love the zero-JS GPU rendering speed.".to_string(),
            demo_dept_open: false,
            demo_dept_idx: Some(0),
            demo_budget: 650.0,
            demo_street: "123 Main St".to_string(),
            demo_city: "New York".to_string(),
            demo_zip: "90502".to_string(),
            demo_cbs: [true, true, false],
            demo_radio: 0,
            demo_2fa: true,
            demo_choice_card: 0,
            demo_group_cbs: [true, false],
            demo_group_email: "alex@example.com".to_string(),
            demo_rtl_name: "أحمد المنصور".to_string(),
            demo_rtl_notify: true,
            demo_resp_orient: 2,
            demo_resp_wide: true,
            demo_resp_name: "Evil Rabbit".to_string(),
            demo_val_email: "bad-email".to_string(),
            demo_val_mode: 1,

            tabs_hero_idx: 0,
            tabs_account_name: "Pedro Duarte".to_string(),
            tabs_account_user: "@peduarte".to_string(),
            tabs_pw_current: "••••••••".to_string(),
            tabs_pw_new: String::new(),
            tabs_hero_saved: None,
            tabs_line_idx: 0,
            tabs_vert_idx: 0,
            tabs_dis_idx: 0,
            tabs_icon_idx: 0,
            tabs_rtl_idx: 0,
        }
    }
}
