//! Small navbar pieces: version pill, nav links, search field and icon buttons.

use crate::changelog::parser::WORKSPACE_VERSION;
use crate::{DocsApp, Msg, Nav, Route};
use eayui_components::{Icon, IconKind};
use eayui_core::{Action, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap};

impl DocsApp {
    pub(crate) fn version_pill(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.route == Route::Changelog;
        let ver = text_mono(
            arena,
            format!("v{WORKSPACE_VERSION}"),
            if active { c.accent } else { c.text_muted },
            11.0,
        );
        div()
            .row()
            .shrink_0()
            .items_center()
            .px(7.0)
            .py(2.5)
            .bg(if active {
                c.accent.with_alpha(0.16)
            } else if self.nav.glass {
                c.surface.with_alpha(0.28)
            } else {
                c.surface
            })
            .hover_bg(c.hover)
            .border(
                1.0,
                if active {
                    c.accent.with_alpha(0.55)
                } else {
                    c.border.with_alpha(if self.nav.glass { 0.6 } else { 1.0 })
                },
            )
            .rounded(99.0)
            .on_click(Msg::Nav(Nav::Changelog))
            .child(text_no_wrap(arena, ver))
            .build(arena)
    }

    /// Text link with an accent underline when its page is active.
    pub(crate) fn nav_link(
        &self,
        arena: &mut UiArena,
        label: &str,
        active: bool,
        act: impl Into<Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let lbl = if active {
            text_medium(arena, label, c.text, 13.0)
        } else {
            text(arena, label, c.text_muted, 13.0)
        };
        let bar = div()
            .w_full()
            .h(2.0)
            .rounded(1.0)
            .bg(if active {
                c.accent
            } else {
                c.accent.with_alpha(0.0)
            })
            .build(arena);
        div()
            .col()
            .shrink_0()
            .items_center()
            .gap(4.0)
            .px(7.0)
            .pt(8.0)
            .rounded(t.radius.md)
            .hover_bg(c.hover)
            .on_click(act)
            .children([text_no_wrap(arena, lbl), bar])
            .build(arena)
    }

    /// Input-looking search trigger with a `⌘K` key cap; icon-only when `full` is false.
    pub(crate) fn search_field(&self, arena: &mut UiArena, full: bool, wide_input: bool) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let icon = Icon::new(IconKind::Search)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, t);
        if !full {
            return self.icon_btn_node(arena, icon, Msg::OpenPalette);
        }
        let hint_str = if wide_input {
            "Search documentation..."
        } else {
            "Search docs..."
        };
        let hint = text(arena, hint_str, c.text_muted, 12.5);
        let cmd = Icon::new(IconKind::Command)
            .size(10.0)
            .color(c.text_muted)
            .build(arena, t);
        let k = text_mono(arena, "K", c.text_muted, 10.5);
        let cap = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(1.5)
            .px(5.0)
            .py(1.5)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(4.0)
            .children([cmd, text_no_wrap(arena, k)])
            .build(arena);
        div()
            .row()
            .w(if wide_input { 220.0 } else { 172.0 })
            .h(32.0)
            .shrink_0()
            .items_center()
            .gap(8.0)
            .pl(10.0)
            .pr(6.0)
            .bg(c
                .surface
                .with_alpha(if self.nav.glass { 0.28 } else { 0.7 }))
            .hover_bg(c.hover)
            .border(
                1.0,
                c.border.with_alpha(if self.nav.glass { 0.6 } else { 1.0 }),
            )
            .rounded(t.radius.md)
            .on_click(Msg::OpenPalette)
            .children([
                icon,
                div()
                    .grow(1.0)
                    .min_w(0.0)
                    .clip()
                    .child(text_no_wrap(arena, hint))
                    .build(arena),
                cap,
            ])
            .build(arena)
    }

    pub(crate) fn icon_btn(
        &self,
        arena: &mut UiArena,
        kind: IconKind,
        act: impl Into<Action>,
    ) -> NodeId {
        let icon = Icon::new(kind)
            .size(15.0)
            .color(self.theme.colors.text_secondary)
            .build(arena, &self.theme);
        self.icon_btn_node(arena, icon, act)
    }

    pub(crate) fn icon_btn_node(
        &self,
        arena: &mut UiArena,
        icon: NodeId,
        act: impl Into<Action>,
    ) -> NodeId {
        div()
            .row()
            .w(32.0)
            .h(32.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(self.theme.radius.md)
            .hover_bg(self.theme.colors.hover)
            .on_click(act)
            .child(icon)
            .build(arena)
    }
}
