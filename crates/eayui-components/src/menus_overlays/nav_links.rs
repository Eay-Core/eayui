//! [`NavLinks`]: a row of navigation links with a spring-animated sliding indicator
//! (underline, hover highlight, segmented pill, or tab underline).

use std::borrow::Cow;

use eayui_core::{
    AUTO_ACTION, AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena,
    div, text, text_medium, text_mono, text_no_wrap,
};

use crate::{Icon, IconKind};

/// Look and behaviour of the [`NavLinks`] indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavIndicator {
    /// 2px accent underline that glides to the hovered link, then back to the active one.
    #[default]
    Underline,
    /// Soft wash that glides beneath the hovered link.
    Highlight,
    /// Raised pill on the active item inside a recessed tray (segmented control).
    Pill,
    /// Flush underline on the active item only (tab strip).
    Tab,
}

impl NavIndicator {
    const fn follows_hover(self) -> bool {
        matches!(self, Self::Underline | Self::Highlight)
    }
}

/// One entry of a [`NavLinks`] row.
#[derive(Debug, Clone)]
pub struct NavLink<'a> {
    label: Cow<'a, str>,
    icon: Option<IconKind>,
    count: Option<u32>,
    on_click: ActionId,
}

impl<'a> NavLink<'a> {
    /// Creates a link; without [`Self::on_click`] the row manages selection itself.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            count: None,
            on_click: AUTO_ACTION,
        }
    }

    /// Leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Trailing count badge (hidden when `0`).
    #[must_use]
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// Action dispatched when the link is clicked.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = action.into().id();
        self
    }
}

/// Navigation link row with a sliding indicator.
///
/// Give every link an [`NavLink::on_click`] and drive [`Self::active`] yourself, or
/// leave the actions out and the row keeps its own selection in arena auto-state.
#[derive(Debug, Clone)]
pub struct NavLinks<'a> {
    id: u64,
    links: Vec<NavLink<'a>>,
    active: Option<usize>,
    indicator: NavIndicator,
    icons_only: bool,
}

impl<'a> NavLinks<'a> {
    /// Creates a row; `id` keys the hover tracking and indicator springs.
    #[must_use]
    pub fn new(id: u64, links: impl IntoIterator<Item = NavLink<'a>>) -> Self {
        Self {
            id,
            links: links.into_iter().collect(),
            active: Some(0),
            indicator: NavIndicator::default(),
            icons_only: false,
        }
    }

    /// Active link index (controlled mode), or the initial one in auto mode.
    #[must_use]
    pub fn active(mut self, active: Option<usize>) -> Self {
        self.active = active;
        self
    }

    /// Indicator style.
    #[must_use]
    pub fn indicator(mut self, indicator: NavIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Hide labels and show only icons (for narrow bars).
    #[must_use]
    pub fn icons_only(mut self, icons_only: bool) -> Self {
        self.icons_only = icons_only;
        self
    }

    fn key(&self, slot: u64) -> u64 {
        // Tracked/spring keys are 32-bit in auto-state, so fold the id in.
        (self.id.wrapping_mul(0x9E37_79B9) ^ 0x4E4C_0000 ^ (slot << 24)) & 0xFFFF_FFFF
    }

    /// Emits the row into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut actions: Vec<ActionId> = self.links.iter().map(|l| l.on_click).collect();
        crate::auto::pick(
            arena,
            actions.iter_mut().collect(),
            &mut self.active,
            self.id,
        );
        let active = self.active;

        let n = self.links.len();
        let item_k = |s: &Self, i: usize| s.key(16 + i as u64);
        let hovered = (0..n).find(|&i| arena.pointer_in(item_k(&self, i)).is_some());
        let target = if self.indicator.follows_hover() {
            hovered.or(active)
        } else {
            active
        };

        let mut kids = Vec::with_capacity(n + 1);
        let row_k = self.key(1);
        if let Some(tgt) = target
            && let (Some(row), Some(it)) = (
                arena.tracked_bounds(row_k),
                arena.tracked_bounds(item_k(&self, tgt)),
            )
        {
            let x = arena.animate_spring(self.key(2), it.x - row.x);
            let w = arena.animate_spring(self.key(3), it.width);
            let ind = match self.indicator {
                NavIndicator::Underline | NavIndicator::Tab => div()
                    .absolute()
                    .inset(None, None, Some(0.0), Some(x))
                    .w(w)
                    .h(2.0)
                    .rounded(1.0)
                    .bg(c.accent),
                NavIndicator::Highlight => div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(x))
                    .w(w)
                    .rounded(theme.radius.sm)
                    .bg(c.hover),
                NavIndicator::Pill => div()
                    .absolute()
                    .inset(Some(3.0), None, Some(3.0), Some(x - 1.0))
                    .w(w)
                    .rounded(theme.radius.full)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .shadow_md(),
            };
            kids.push(ind.build(arena));
        }

        let py = if self.indicator == NavIndicator::Tab {
            10.0
        } else {
            6.0
        };
        for (i, link) in self.links.iter().enumerate() {
            let on = active == Some(i) || (self.indicator.follows_hover() && hovered == Some(i));
            let col = if on { c.text } else { c.text_muted };
            let mut parts = Vec::with_capacity(3);
            if let Some(ic) = link.icon {
                parts.push(Icon::new(ic).size(14.0).color(col).build(arena, theme));
            }
            if !self.icons_only || link.icon.is_none() {
                let l = if active == Some(i) {
                    text_medium(arena, link.label.as_ref(), col, 13.0)
                } else {
                    text(arena, link.label.as_ref(), col, 13.0)
                };
                parts.push(text_no_wrap(arena, l));
            }
            if let Some(n) = link.count.filter(|&n| n > 0) {
                let sel = active == Some(i);
                let num = text_mono(
                    arena,
                    n.to_string(),
                    if sel { c.on_accent } else { c.text_muted },
                    10.0,
                );
                parts.push(
                    div()
                        .row()
                        .px(5.0)
                        .rounded(theme.radius.full)
                        .bg(if sel { c.accent } else { c.hover })
                        .child(num)
                        .build(arena),
                );
            }
            kids.push(
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .gap(6.0)
                    .px(12.0)
                    .py(py)
                    .track_bounds(item_k(&self, i))
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(actions[i]))
                    .accessible(
                        Accessible::new(AccessRole::Link, link.label.as_ref())
                            .current(active == Some(i)),
                    )
                    .children(parts)
                    .build(arena),
            );
        }

        let mut row = div()
            .row()
            .items_center()
            .track_bounds(row_k)
            .accessible(Accessible::new(AccessRole::Navigation, "Navigation"))
            .children(kids);
        if self.indicator == NavIndicator::Pill {
            row = row
                .p(3.0)
                .rounded(theme.radius.full)
                .bg(c.elevated)
                .border(1.0, c.border);
        }
        row.build(arena)
    }
}
