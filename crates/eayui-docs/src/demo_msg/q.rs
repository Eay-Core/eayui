//! `Q` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Q` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum QMsg {
    /// Formerly `ACT_Q_ANIM_CHOICE_BASE`.
    AnimChoice(usize),
    /// Formerly `ACT_Q_ANIM_NEXT`.
    AnimNext,
    /// Formerly `ACT_Q_ANIM_PREV`.
    AnimPrev,
    /// Formerly `ACT_Q_ANIM_RESET`.
    AnimReset,
    /// Formerly `ACT_Q_CARD_CHOICE_BASE`.
    CardChoice(usize),
    /// Formerly `ACT_Q_CARD_NEXT`.
    CardNext,
    /// Formerly `ACT_Q_CARD_PREV`.
    CardPrev,
    /// Formerly `ACT_Q_CARD_RESET`.
    CardReset,
    /// Formerly `ACT_Q_COND_CHOICE_BASE`.
    CondChoice(usize),
    /// Formerly `ACT_Q_COND_NEXT`.
    CondNext,
    /// Formerly `ACT_Q_COND_PREV`.
    CondPrev,
    /// Formerly `ACT_Q_COND_RESET`.
    CondReset,
    /// Formerly `ACT_Q_CTRL_CHOICE_BASE`.
    CtrlChoice(usize),
    /// Formerly `ACT_Q_CTRL_NEXT`.
    CtrlNext,
    /// Formerly `ACT_Q_CTRL_PREV`.
    CtrlPrev,
    /// Formerly `ACT_Q_CTRL_STEP_BASE`.
    CtrlStep(usize),
    /// Formerly `ACT_Q_DLG_CHOICE_BASE`.
    DlgChoice(usize),
    /// Formerly `ACT_Q_DLG_CLOSE`.
    DlgClose,
    /// Formerly `ACT_Q_DLG_NEXT`.
    DlgNext,
    /// Formerly `ACT_Q_DLG_OPEN`.
    DlgOpen,
    /// Formerly `ACT_Q_DLG_PREV`.
    DlgPrev,
    /// Formerly `ACT_Q_DLG_RESET`.
    DlgReset,
    /// Formerly `ACT_Q_FREE_FOCUS`.
    FreeFocus,
    /// Formerly `ACT_Q_FREE_NEXT`.
    FreeNext,
    /// Formerly `ACT_Q_FREE_PREV`.
    FreePrev,
    /// Formerly `ACT_Q_FREE_RESET`.
    FreeReset,
    /// Formerly `ACT_Q_HERO_CHOICE_BASE`.
    HeroChoice(usize),
    /// Formerly `ACT_Q_HERO_INPUT_FOCUS`.
    HeroInputFocus,
    /// Formerly `ACT_Q_HERO_NEXT`.
    HeroNext,
    /// Formerly `ACT_Q_HERO_PREV`.
    HeroPrev,
    /// Formerly `ACT_Q_HERO_RESET`.
    HeroReset,
    /// Formerly `ACT_Q_HERO_SKIP`.
    HeroSkip,
    /// Formerly `ACT_Q_HERO_SUBMIT`.
    HeroSubmit,
    /// Formerly `ACT_Q_MULTI_CHOICE_BASE`.
    MultiChoice(usize),
    /// Formerly `ACT_Q_MULTI_NEXT`.
    MultiNext,
    /// Formerly `ACT_Q_MULTI_PREV`.
    MultiPrev,
    /// Formerly `ACT_Q_MULTI_RESET`.
    MultiReset,
    /// Formerly `ACT_Q_NAVST_CHOICE_BASE`.
    NavstChoice(usize),
    /// Formerly `ACT_Q_NAVST_NEXT`.
    NavstNext,
    /// Formerly `ACT_Q_NAVST_PREV`.
    NavstPrev,
    /// Formerly `ACT_Q_NAVST_RESET`.
    NavstReset,
    /// Formerly `ACT_Q_PROG_CHOICE_BASE`.
    ProgChoice(usize),
    /// Formerly `ACT_Q_PROG_NEXT`.
    ProgNext,
    /// Formerly `ACT_Q_PROG_PREV`.
    ProgPrev,
    /// Formerly `ACT_Q_PROG_RESET`.
    ProgReset,
    /// Formerly `ACT_Q_RESUME_CHOICE_BASE`.
    ResumeChoice(usize),
    /// Formerly `ACT_Q_RESUME_NEXT`.
    ResumeNext,
    /// Formerly `ACT_Q_RESUME_PREV`.
    ResumePrev,
    /// Formerly `ACT_Q_RESUME_RESET`.
    ResumeReset,
    /// Formerly `ACT_Q_SHORTCUT_CHOICE_BASE`.
    ShortcutChoice(usize),
    /// Formerly `ACT_Q_SHORTCUT_MODE_TOGGLE`.
    ShortcutModeToggle,
    /// Formerly `ACT_Q_SHORTCUT_NEXT`.
    ShortcutNext,
    /// Formerly `ACT_Q_SHORTCUT_PREV`.
    ShortcutPrev,
    /// Formerly `ACT_Q_SHORTCUT_RESET`.
    ShortcutReset,
    /// Formerly `ACT_Q_SKIP_CHOICE_BASE`.
    SkipChoice(usize),
    /// Formerly `ACT_Q_SKIP_DO`.
    SkipDo,
    /// Formerly `ACT_Q_SKIP_NEXT`.
    SkipNext,
    /// Formerly `ACT_Q_SKIP_PREV`.
    SkipPrev,
    /// Formerly `ACT_Q_SKIP_RESET`.
    SkipReset,
    /// Formerly `ACT_Q_VAL_CHOICE_BASE`.
    ValChoice(usize),
    /// Formerly `ACT_Q_VAL_FOCUS`.
    ValFocus,
    /// Formerly `ACT_Q_VAL_NEXT`.
    ValNext,
    /// Formerly `ACT_Q_VAL_PREV`.
    ValPrev,
    /// Formerly `ACT_Q_VAL_RESET`.
    ValReset,
}

impl QMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::AnimChoice(i) => ACT_Q_ANIM_CHOICE_BASE + i as ActionId,
            Self::AnimNext => ACT_Q_ANIM_NEXT,
            Self::AnimPrev => ACT_Q_ANIM_PREV,
            Self::AnimReset => ACT_Q_ANIM_RESET,
            Self::CardChoice(i) => ACT_Q_CARD_CHOICE_BASE + i as ActionId,
            Self::CardNext => ACT_Q_CARD_NEXT,
            Self::CardPrev => ACT_Q_CARD_PREV,
            Self::CardReset => ACT_Q_CARD_RESET,
            Self::CondChoice(i) => ACT_Q_COND_CHOICE_BASE + i as ActionId,
            Self::CondNext => ACT_Q_COND_NEXT,
            Self::CondPrev => ACT_Q_COND_PREV,
            Self::CondReset => ACT_Q_COND_RESET,
            Self::CtrlChoice(i) => ACT_Q_CTRL_CHOICE_BASE + i as ActionId,
            Self::CtrlNext => ACT_Q_CTRL_NEXT,
            Self::CtrlPrev => ACT_Q_CTRL_PREV,
            Self::CtrlStep(i) => ACT_Q_CTRL_STEP_BASE + i as ActionId,
            Self::DlgChoice(i) => ACT_Q_DLG_CHOICE_BASE + i as ActionId,
            Self::DlgClose => ACT_Q_DLG_CLOSE,
            Self::DlgNext => ACT_Q_DLG_NEXT,
            Self::DlgOpen => ACT_Q_DLG_OPEN,
            Self::DlgPrev => ACT_Q_DLG_PREV,
            Self::DlgReset => ACT_Q_DLG_RESET,
            Self::FreeFocus => ACT_Q_FREE_FOCUS,
            Self::FreeNext => ACT_Q_FREE_NEXT,
            Self::FreePrev => ACT_Q_FREE_PREV,
            Self::FreeReset => ACT_Q_FREE_RESET,
            Self::HeroChoice(i) => ACT_Q_HERO_CHOICE_BASE + i as ActionId,
            Self::HeroInputFocus => ACT_Q_HERO_INPUT_FOCUS,
            Self::HeroNext => ACT_Q_HERO_NEXT,
            Self::HeroPrev => ACT_Q_HERO_PREV,
            Self::HeroReset => ACT_Q_HERO_RESET,
            Self::HeroSkip => ACT_Q_HERO_SKIP,
            Self::HeroSubmit => ACT_Q_HERO_SUBMIT,
            Self::MultiChoice(i) => ACT_Q_MULTI_CHOICE_BASE + i as ActionId,
            Self::MultiNext => ACT_Q_MULTI_NEXT,
            Self::MultiPrev => ACT_Q_MULTI_PREV,
            Self::MultiReset => ACT_Q_MULTI_RESET,
            Self::NavstChoice(i) => ACT_Q_NAVST_CHOICE_BASE + i as ActionId,
            Self::NavstNext => ACT_Q_NAVST_NEXT,
            Self::NavstPrev => ACT_Q_NAVST_PREV,
            Self::NavstReset => ACT_Q_NAVST_RESET,
            Self::ProgChoice(i) => ACT_Q_PROG_CHOICE_BASE + i as ActionId,
            Self::ProgNext => ACT_Q_PROG_NEXT,
            Self::ProgPrev => ACT_Q_PROG_PREV,
            Self::ProgReset => ACT_Q_PROG_RESET,
            Self::ResumeChoice(i) => ACT_Q_RESUME_CHOICE_BASE + i as ActionId,
            Self::ResumeNext => ACT_Q_RESUME_NEXT,
            Self::ResumePrev => ACT_Q_RESUME_PREV,
            Self::ResumeReset => ACT_Q_RESUME_RESET,
            Self::ShortcutChoice(i) => ACT_Q_SHORTCUT_CHOICE_BASE + i as ActionId,
            Self::ShortcutModeToggle => ACT_Q_SHORTCUT_MODE_TOGGLE,
            Self::ShortcutNext => ACT_Q_SHORTCUT_NEXT,
            Self::ShortcutPrev => ACT_Q_SHORTCUT_PREV,
            Self::ShortcutReset => ACT_Q_SHORTCUT_RESET,
            Self::SkipChoice(i) => ACT_Q_SKIP_CHOICE_BASE + i as ActionId,
            Self::SkipDo => ACT_Q_SKIP_DO,
            Self::SkipNext => ACT_Q_SKIP_NEXT,
            Self::SkipPrev => ACT_Q_SKIP_PREV,
            Self::SkipReset => ACT_Q_SKIP_RESET,
            Self::ValChoice(i) => ACT_Q_VAL_CHOICE_BASE + i as ActionId,
            Self::ValFocus => ACT_Q_VAL_FOCUS,
            Self::ValNext => ACT_Q_VAL_NEXT,
            Self::ValPrev => ACT_Q_VAL_PREV,
            Self::ValReset => ACT_Q_VAL_RESET,
        }
    }
}
