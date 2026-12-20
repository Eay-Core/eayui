//! `Pg` demo messages for remaining component-page actions.

use crate::playground::*;
use eayui_core::ActionId;

/// Messages for the `Pg` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PgMsg {
    /// Formerly `ACT_PG_ACCENT_BASE`.
    Accent(usize),
    /// Formerly `ACT_PG_COPY`.
    Copy,
    /// Formerly `ACT_PG_RADIUS_BASE`.
    Radius(usize),
    /// Formerly `ACT_PG_RESET`.
    Reset,
    /// Formerly `ACT_PG_SIZE_BASE`.
    Size(usize),
    /// Formerly `ACT_PG_STATE_BASE`.
    State(usize),
    /// Formerly `ACT_PG_SURFACE_BASE`.
    Surface(usize),
    /// Formerly `ACT_PG_VIEWPORT_BASE`.
    Viewport(usize),
    /// Pagination & DataTable demo (`15_500..15_700`).
    PaginationDemo(usize),
}

impl PgMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::Accent(i) => ACT_PG_ACCENT_BASE + i as ActionId,
            Self::Copy => ACT_PG_COPY,
            Self::Radius(i) => ACT_PG_RADIUS_BASE + i as ActionId,
            Self::Reset => ACT_PG_RESET,
            Self::Size(i) => ACT_PG_SIZE_BASE + i as ActionId,
            Self::State(i) => ACT_PG_STATE_BASE + i as ActionId,
            Self::Surface(i) => ACT_PG_SURFACE_BASE + i as ActionId,
            Self::Viewport(i) => ACT_PG_VIEWPORT_BASE + i as ActionId,
            Self::PaginationDemo(i) => 15_500 + i as ActionId,
        }
    }
}
