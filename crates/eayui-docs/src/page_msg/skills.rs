//! Typed messages for the `skills` docs page.

/// Typed messages for this docs page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum SkillsPageMsg {
    SkillsAgentTabBase(usize),
    SkillsCopyCli,
    SkillsCopyFile,
    SkillsCopyPromptBase(usize),
    SkillsSelectFileBase(usize),
    SkillsViewRaw,
    SkillsViewRendered,
}

impl SkillsPageMsg {
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::SkillsAgentTabBase(i) => crate::skills_page::ACT_SKILLS_AGENT_TAB_BASE + i as u64,
            Self::SkillsCopyCli => crate::skills_page::ACT_SKILLS_COPY_CLI,
            Self::SkillsCopyFile => crate::skills_page::ACT_SKILLS_COPY_FILE,
            Self::SkillsCopyPromptBase(i) => {
                crate::skills_page::ACT_SKILLS_COPY_PROMPT_BASE + i as u64
            }
            Self::SkillsSelectFileBase(i) => {
                crate::skills_page::ACT_SKILLS_SELECT_FILE_BASE + i as u64
            }
            Self::SkillsViewRaw => crate::skills_page::ACT_SKILLS_VIEW_RAW,
            Self::SkillsViewRendered => crate::skills_page::ACT_SKILLS_VIEW_RENDERED,
        }
    }
}
