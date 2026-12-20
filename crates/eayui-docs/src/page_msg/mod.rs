//! Typed messages for standalone docs portal pages (`home`, `themes`, `icons`,
//! `charts`, `motion`, `ai`, `changelog`, `skills`, `starter`, `typeset`,
//! `benchmarks`, popovers, and detail views).

use crate::Msg;

mod ai;
mod bench;
mod charts;
mod detail;
mod glass;
mod home;
mod icons;
mod misc;
mod motion;
mod skills;
mod typeset;

pub use ai::AiPageMsg;
pub use bench::BenchPageMsg;
pub use charts::ChartsPageMsg;
pub use detail::DetailPageMsg;
pub use glass::GlassPageMsg;
pub use home::HomePageMsg;
pub use icons::IconsPageMsg;
pub use misc::MiscPageMsg;
pub use motion::MotionPageMsg;
pub use skills::SkillsPageMsg;
pub use typeset::TypesetPageMsg;

/// Typed messages for standalone docs portal pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, clippy::enum_variant_names)]
pub enum PageMsg {
    Ai(AiPageMsg),
    Bench(BenchPageMsg),
    Charts(ChartsPageMsg),
    Detail(DetailPageMsg),
    Glass(GlassPageMsg),
    Home(HomePageMsg),
    Icons(IconsPageMsg),
    Misc(MiscPageMsg),
    Motion(MotionPageMsg),
    Skills(SkillsPageMsg),
    Typeset(TypesetPageMsg),
}

impl PageMsg {
    /// Maps this typed page message to its legacy numeric action ID.
    pub(crate) fn action_id(self) -> u64 {
        match self {
            Self::Ai(m) => m.action_id(),
            Self::Bench(m) => m.action_id(),
            Self::Charts(m) => m.action_id(),
            Self::Detail(m) => m.action_id(),
            Self::Glass(m) => m.action_id(),
            Self::Home(m) => m.action_id(),
            Self::Icons(m) => m.action_id(),
            Self::Misc(m) => m.action_id(),
            Self::Motion(m) => m.action_id(),
            Self::Skills(m) => m.action_id(),
            Self::Typeset(m) => m.action_id(),
        }
    }
}

impl From<PageMsg> for Msg {
    fn from(m: PageMsg) -> Self {
        Msg::Page(m)
    }
}

impl From<AiPageMsg> for Msg {
    fn from(m: AiPageMsg) -> Self {
        Msg::Page(PageMsg::Ai(m))
    }
}
impl From<BenchPageMsg> for Msg {
    fn from(m: BenchPageMsg) -> Self {
        Msg::Page(PageMsg::Bench(m))
    }
}
impl From<ChartsPageMsg> for Msg {
    fn from(m: ChartsPageMsg) -> Self {
        Msg::Page(PageMsg::Charts(m))
    }
}
impl From<DetailPageMsg> for Msg {
    fn from(m: DetailPageMsg) -> Self {
        Msg::Page(PageMsg::Detail(m))
    }
}
impl From<GlassPageMsg> for Msg {
    fn from(m: GlassPageMsg) -> Self {
        Msg::Page(PageMsg::Glass(m))
    }
}
impl From<HomePageMsg> for Msg {
    fn from(m: HomePageMsg) -> Self {
        Msg::Page(PageMsg::Home(m))
    }
}
impl From<IconsPageMsg> for Msg {
    fn from(m: IconsPageMsg) -> Self {
        Msg::Page(PageMsg::Icons(m))
    }
}
impl From<MiscPageMsg> for Msg {
    fn from(m: MiscPageMsg) -> Self {
        Msg::Page(PageMsg::Misc(m))
    }
}
impl From<MotionPageMsg> for Msg {
    fn from(m: MotionPageMsg) -> Self {
        Msg::Page(PageMsg::Motion(m))
    }
}
impl From<SkillsPageMsg> for Msg {
    fn from(m: SkillsPageMsg) -> Self {
        Msg::Page(PageMsg::Skills(m))
    }
}
impl From<TypesetPageMsg> for Msg {
    fn from(m: TypesetPageMsg) -> Self {
        Msg::Page(PageMsg::Typeset(m))
    }
}
