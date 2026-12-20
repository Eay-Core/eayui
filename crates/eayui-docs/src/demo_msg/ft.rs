//! `Ft` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Ft` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FtMsg {
    /// Formerly `ACT_FT_CB_BASE`.
    Cb(usize),
    /// Formerly `ACT_FT_CHOICE_CARD_BASE`.
    ChoiceCard(usize),
    /// Formerly `ACT_FT_FOCUS_BASE`.
    Focus(usize),
    /// Formerly `ACT_FT_GROUP_CB_BASE`.
    GroupCb(usize),
    /// Formerly `ACT_FT_HERO_BILLING_SAME`.
    HeroBillingSame,
    /// Formerly `ACT_FT_HERO_CANCEL`.
    HeroCancel,
    /// Formerly `ACT_FT_HERO_MONTH_OPT_BASE`.
    HeroMonthOpt(usize),
    /// Formerly `ACT_FT_HERO_MONTH_TOGGLE`.
    HeroMonthToggle,
    /// Formerly `ACT_FT_HERO_SUBMIT`.
    HeroSubmit,
    /// Formerly `ACT_FT_HERO_YEAR_OPT_BASE`.
    HeroYearOpt(usize),
    /// Formerly `ACT_FT_HERO_YEAR_TOGGLE`.
    HeroYearToggle,
    /// Formerly `ACT_FT_RADIO_BASE`.
    Radio(usize),
    /// Formerly `ACT_FT_RESP_ORIENT_BASE`.
    RespOrient(usize),
    /// Formerly `ACT_FT_RESP_WIDTH_TOGGLE`.
    RespWidthToggle,
    /// Formerly `ACT_FT_RTL_SWITCH`.
    RtlSwitch,
    /// Formerly `ACT_FT_SELECT_OPT_BASE`.
    SelectOpt(usize),
    /// Formerly `ACT_FT_SELECT_TOGGLE`.
    SelectToggle,
    /// Formerly `ACT_FT_SLIDER_DRAG`.
    SliderDrag,
    /// Formerly `ACT_FT_SWITCH_2FA`.
    Switch2fa,
    /// Formerly `ACT_FT_TABS_DIS_BASE`.
    TabsDis(usize),
    /// Formerly `ACT_FT_TABS_HERO_BASE`.
    TabsHero(usize),
    /// Formerly `ACT_FT_TABS_HERO_SAVE`.
    TabsHeroSave,
    /// Formerly `ACT_FT_TABS_ICON_BASE`.
    TabsIcon(usize),
    /// Formerly `ACT_FT_TABS_LINE_BASE`.
    TabsLine(usize),
    /// Formerly `ACT_FT_TABS_RTL_BASE`.
    TabsRtl(usize),
    /// Formerly `ACT_FT_TABS_VERT_BASE`.
    TabsVert(usize),
    /// Formerly `ACT_FT_VAL_MODE_CYCLE`.
    ValModeCycle,
}

impl FtMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Cb(i) => ACT_FT_CB_BASE + i as ActionId,
            Self::ChoiceCard(i) => ACT_FT_CHOICE_CARD_BASE + i as ActionId,
            Self::Focus(i) => ACT_FT_FOCUS_BASE + i as ActionId,
            Self::GroupCb(i) => ACT_FT_GROUP_CB_BASE + i as ActionId,
            Self::HeroBillingSame => ACT_FT_HERO_BILLING_SAME,
            Self::HeroCancel => ACT_FT_HERO_CANCEL,
            Self::HeroMonthOpt(i) => ACT_FT_HERO_MONTH_OPT_BASE + i as ActionId,
            Self::HeroMonthToggle => ACT_FT_HERO_MONTH_TOGGLE,
            Self::HeroSubmit => ACT_FT_HERO_SUBMIT,
            Self::HeroYearOpt(i) => ACT_FT_HERO_YEAR_OPT_BASE + i as ActionId,
            Self::HeroYearToggle => ACT_FT_HERO_YEAR_TOGGLE,
            Self::Radio(i) => ACT_FT_RADIO_BASE + i as ActionId,
            Self::RespOrient(i) => ACT_FT_RESP_ORIENT_BASE + i as ActionId,
            Self::RespWidthToggle => ACT_FT_RESP_WIDTH_TOGGLE,
            Self::RtlSwitch => ACT_FT_RTL_SWITCH,
            Self::SelectOpt(i) => ACT_FT_SELECT_OPT_BASE + i as ActionId,
            Self::SelectToggle => ACT_FT_SELECT_TOGGLE,
            Self::SliderDrag => ACT_FT_SLIDER_DRAG,
            Self::Switch2fa => ACT_FT_SWITCH_2FA,
            Self::TabsDis(i) => ACT_FT_TABS_DIS_BASE + i as ActionId,
            Self::TabsHero(i) => ACT_FT_TABS_HERO_BASE + i as ActionId,
            Self::TabsHeroSave => ACT_FT_TABS_HERO_SAVE,
            Self::TabsIcon(i) => ACT_FT_TABS_ICON_BASE + i as ActionId,
            Self::TabsLine(i) => ACT_FT_TABS_LINE_BASE + i as ActionId,
            Self::TabsRtl(i) => ACT_FT_TABS_RTL_BASE + i as ActionId,
            Self::TabsVert(i) => ACT_FT_TABS_VERT_BASE + i as ActionId,
            Self::ValModeCycle => ACT_FT_VAL_MODE_CYCLE,
        }
    }
}
