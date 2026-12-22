//! [`DockPane`] descriptor and the pane header (title or tab strip) for
//! [`super::DockPanel`].

use super::DockRegion;
use crate::icons::{Icon, IconKind};
use eayui_core::{
    AUTO_ACTION, AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena,
    auto_drag_action, div, text_medium,
};

/// Content descriptor for one collapsible pane inside [`super::DockPanel`].
#[derive(Debug, Clone, Copy)]
pub struct DockPane<'a> {
    /// Pane header title.
    pub title: &'a str,
    /// Whether this pane is currently visible (initial state when uncontrolled).
    pub open: bool,
    /// Preferred pane dimension (width for left/right, height for bottom); the
    /// starting size when the user can resize it.
    pub size: f32,
    /// Pre-built content node rendered inside this pane.
    pub body: NodeId,
    /// Action dispatched when the pane toggle/close control is clicked; pass
    /// `AUTO_ACTION` to let the panel keep the open state itself.
    pub on_toggle: ActionId,
    /// Optional `(label, body)` tabs; when set they replace the title and `body`.
    pub tabs: &'a [(&'a str, NodeId)],
    /// Active tab index (initial value when uncontrolled).
    pub active_tab: usize,
    /// Tab `i` dispatches `on_tab_base + i`; `AUTO_ACTION` keeps the active tab
    /// in the panel.
    pub on_tab_base: ActionId,
}

impl<'a> DockPane<'a> {
    /// Creates a new [`DockPane`] descriptor.
    #[must_use]
    pub fn new(
        title: &'a str,
        open: bool,
        size: f32,
        body: NodeId,
        on_toggle: impl Into<Action>,
    ) -> Self {
        Self {
            title,
            open,
            size,
            body,
            on_toggle: on_toggle.into().id(),
            tabs: &[],
            active_tab: 0,
            on_tab_base: AUTO_ACTION,
        }
    }

    /// Turns the pane into a tabbed pane (e.g. `Terminal | Problems | Output`).
    /// Build every tab body up front; only the active one is shown.
    #[must_use]
    pub const fn tabs(mut self, tabs: &'a [(&'a str, NodeId)]) -> Self {
        self.tabs = tabs;
        self
    }

    /// Controls the active tab: tab `i` delivers `on_tab(i)`.
    #[must_use]
    pub fn active_tab<M: eayui_core::Message>(
        mut self,
        index: usize,
        on_tab: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.active_tab = index;
        self.on_tab_base = eayui_core::indexed(on_tab);
        self
    }

    /// Resolves the tab strip `(label, action, active)` and the body to show.
    pub(super) fn resolve_tabs(
        &self,
        arena: &mut UiArena,
        seed: (u64, DockRegion),
    ) -> (Vec<(&'a str, ActionId, bool)>, NodeId) {
        let n = self.tabs.len();
        if n == 0 {
            return (Vec::new(), self.body);
        }
        let (active, actions): (usize, Vec<ActionId>) = if self.on_tab_base == AUTO_ACTION {
            let mut v = self.active_tab as i64;
            let k = crate::auto::int(arena, &mut v, 0, n as i64 - 1, (seed, "dock-tab"));
            (v as usize, (0..n).map(|i| crate::auto::set(k, i)).collect())
        } else {
            let base = self.on_tab_base;
            (
                self.active_tab.min(n - 1),
                (0..n).map(|i| base + i as ActionId).collect(),
            )
        };
        let strip = self
            .tabs
            .iter()
            .zip(actions)
            .enumerate()
            .map(|(i, (&(label, _), act))| (label, act, i == active))
            .collect();
        (strip, self.tabs[active].1)
    }
}

pub(super) fn splitter_action(base: u64, region: DockRegion) -> ActionId {
    auto_drag_action((base ^ region.salt()) & 0xFFFF_FFFF)
}

/// Pane header: the title (or a tab strip when `tabs` is non-empty) plus an
/// optional close button.
pub(super) fn pane_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    lbl: &str,
    tabs: &[(&str, ActionId, bool)],
    close: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let title = if tabs.is_empty() {
        text_medium(arena, lbl, c.text_secondary, 11.0)
    } else {
        let tab_nodes: Vec<NodeId> = tabs
            .iter()
            .map(|&(label, act, active)| {
                let t = text_medium(
                    arena,
                    label,
                    if active { c.text } else { c.text_muted },
                    11.0,
                );
                let underline = if active {
                    c.accent
                } else {
                    c.accent.with_alpha(0.0)
                };
                div()
                    .col()
                    .h_full()
                    .justify_center()
                    .px(8.0)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 2.0, 0.0, underline))
                    .accessible(Accessible::new(AccessRole::Tab, label).selected(active))
                    .on_click(Action::from_id(act))
                    .child(t)
                    .build(arena)
            })
            .collect();
        div()
            .row()
            .h_full()
            .min_w(0.0)
            .clip()
            .children(tab_nodes)
            .build(arena)
    };
    let mut kids = vec![title];
    if let Some(act) = close {
        let x = Icon::new(IconKind::Close)
            .size(11.0)
            .color(c.text_muted)
            .build(arena, theme);
        kids.push(
            div()
                .row()
                .w(20.0)
                .h(20.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(theme.radius.sm)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .accessible(Accessible::new(AccessRole::Button, format!("Close {lbl}")))
                .on_click(Action::from_id(act))
                .child(x)
                .build(arena),
        );
    }
    div()
        .row()
        .w_full()
        .h(28.0)
        .shrink_0()
        .items_center()
        .justify_between()
        .px(if tabs.is_empty() { 10.0 } else { 2.0 })
        .pr(6.0)
        .bg(c.surface)
        .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
        .children(kids)
        .build(arena)
}
