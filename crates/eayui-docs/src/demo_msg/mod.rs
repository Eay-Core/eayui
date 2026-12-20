//! Remaining component-page messages, grouped by the old action-id prefix.
//!
//! Each family maps back to its numeric ids so existing handlers keep working.

mod ac;
mod ar;
mod attach;
mod cal;
mod cb;
mod ce;
mod chart;
mod charts;
mod color;
mod combo;
mod ctx;
mod dnd;
mod dp;
mod ft;
mod ig;
mod img;
mod item;
mod label;
mod lv;
mod mp;
mod navm;
mod pack;
mod pg;
mod pop;
mod pro;
mod q;
mod resizable;
mod rw;
mod sa;
mod select;
mod sg;
mod sw;
mod syntax;

pub use ac::AcMsg;
pub use ar::ArMsg;
pub use attach::AttachMsg;
pub use cal::CalMsg;
pub use cb::CbMsg;
pub use ce::CeMsg;
pub use chart::ChartMsg;
pub use charts::ChartsMsg;
pub use color::ColorMsg;
pub use combo::ComboMsg;
pub use ctx::CtxMsg;
pub use dnd::DndMsg;
pub(crate) use dnd::{dnd_msg, dnd_numeric};
pub use dp::DpMsg;
pub use ft::FtMsg;
pub use ig::IgMsg;
pub use img::ImgMsg;
pub use item::ItemMsg;
pub use label::LabelMsg;
pub use lv::LvMsg;
pub use mp::MpMsg;
pub use navm::NavmMsg;
pub use pack::PackMsg;
pub use pg::PgMsg;
pub use pop::PopMsg;
pub use pro::ProMsg;
pub use q::QMsg;
pub use resizable::ResizableMsg;
pub use rw::RwMsg;
pub use sa::SaMsg;
pub use select::SelectMsg;
pub use sg::SgMsg;
pub use sw::SwMsg;
pub use syntax::SyntaxMsg;

use eayui_core::{ActionId, Message};

/// A click or drag on a component page that 5b did not cover.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DemoMsg {
    /// `Ac` demo actions.
    Ac(AcMsg),
    /// `Ar` demo actions.
    Ar(ArMsg),
    /// `Attach` demo actions.
    Attach(AttachMsg),
    /// `Cal` demo actions.
    Cal(CalMsg),
    /// `Cb` demo actions.
    Cb(CbMsg),
    /// `Ce` demo actions.
    Ce(CeMsg),
    /// `Chart` demo actions.
    Chart(ChartMsg),
    /// `Charts` demo actions.
    Charts(ChartsMsg),
    /// `Color` demo actions.
    Color(ColorMsg),
    /// `Combo` demo actions.
    Combo(ComboMsg),
    /// `Ctx` demo actions.
    Ctx(CtxMsg),
    /// `Dp` demo actions.
    Dp(DpMsg),
    /// `Ft` demo actions.
    Ft(FtMsg),
    /// `Ig` demo actions.
    Ig(IgMsg),
    /// `Img` demo actions.
    Img(ImgMsg),
    /// Drag-and-drop demo actions.
    Dnd(DndMsg),
    /// Code-syntax switcher actions.
    Syntax(SyntaxMsg),
    /// `Item` demo actions.
    Item(ItemMsg),
    /// `Label` demo actions.
    Label(LabelMsg),
    /// `Lv` demo actions.
    Lv(LvMsg),
    /// `Mp` demo actions.
    Mp(MpMsg),
    /// `Navm` demo actions.
    Navm(NavmMsg),
    /// `Pack` demo actions.
    Pack(PackMsg),
    /// `Pg` demo actions.
    Pg(PgMsg),
    /// `Pop` demo actions.
    Pop(PopMsg),
    /// `Pro` demo actions.
    Pro(ProMsg),
    /// `Q` demo actions.
    Q(QMsg),
    /// `Resizable` demo actions.
    Resizable(ResizableMsg),
    /// `Rw` demo actions.
    Rw(RwMsg),
    /// `Sa` demo actions.
    Sa(SaMsg),
    /// `Select` demo actions.
    Select(SelectMsg),
    /// `Sg` demo actions.
    Sg(SgMsg),
    /// `Sw` demo actions.
    Sw(SwMsg),
}

impl Message for DemoMsg {}

impl DemoMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Ac(msg) => msg.action_id(),
            Self::Ar(msg) => msg.action_id(),
            Self::Attach(msg) => msg.action_id(),
            Self::Cal(msg) => msg.action_id(),
            Self::Cb(msg) => msg.action_id(),
            Self::Ce(msg) => msg.action_id(),
            Self::Chart(msg) => msg.action_id(),
            Self::Charts(msg) => msg.action_id(),
            Self::Color(msg) => msg.action_id(),
            Self::Combo(msg) => msg.action_id(),
            Self::Ctx(msg) => msg.action_id(),
            Self::Dp(msg) => msg.action_id(),
            Self::Ft(msg) => msg.action_id(),
            Self::Ig(msg) => msg.action_id(),
            Self::Img(msg) => msg.action_id(),
            Self::Dnd(msg) => msg.action_id(),
            Self::Syntax(msg) => msg.action_id(),
            Self::Item(msg) => msg.action_id(),
            Self::Label(msg) => msg.action_id(),
            Self::Lv(msg) => msg.action_id(),
            Self::Mp(msg) => msg.action_id(),
            Self::Navm(msg) => msg.action_id(),
            Self::Pack(msg) => msg.action_id(),
            Self::Pg(msg) => msg.action_id(),
            Self::Pop(msg) => msg.action_id(),
            Self::Pro(msg) => msg.action_id(),
            Self::Q(msg) => msg.action_id(),
            Self::Resizable(msg) => msg.action_id(),
            Self::Rw(msg) => msg.action_id(),
            Self::Sa(msg) => msg.action_id(),
            Self::Select(msg) => msg.action_id(),
            Self::Sg(msg) => msg.action_id(),
            Self::Sw(msg) => msg.action_id(),
        }
    }
}
