use super::rich_widgets_state::*;
use eayui_components::{JsonTree, NavIndicator, NavLink, NavLinks};
use eayui_core::{EayTheme, NodeId, UiArena, div, text};

pub(super) fn json_tree_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    rw: &RichWidgetsDemoState,
) -> NodeId {
    let c = &theme.colors;
    let root = demo_json_tree_node();
    let tree = JsonTree::new(&root)
        .title("eayui-manifest.json")
        .expanded_mask(rw.json_mask)
        .on_toggle_base(eayui_core::indexed(|i| {
            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonToggle(i)))
        }))
        .on_expand_collapse(
            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonExpand)),
            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonCollapse)),
        )
        .on_copy_json(
            crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonCopy)),
            rw.json_copied,
        )
        .build(arena, theme);
    div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(theme.space.sm)
        .children([
            tree,
            text(
                arena,
                "Click any object or array row to fold/unfold nodes, or copy pretty JSON.",
                c.text_muted,
                theme.type_scale.caption,
            ),
        ])
        .build(arena)
}

pub(super) fn nav_links_preview(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let row = |arena: &mut UiArena, id: u64, ind: NavIndicator| {
        NavLinks::new(
            id,
            ["Product", "Solutions", "Pricing", "Docs"].map(NavLink::new),
        )
        .indicator(ind)
        .build(arena, theme)
    };
    let under = row(arena, 0x4E4C_0F01, NavIndicator::Underline);
    let glow = row(arena, 0x4E4C_0F02, NavIndicator::Highlight);
    let hint = text(
        arena,
        "Hover the links: the underline and highlight glide to the pointer, then settle on the active link.",
        c.text_muted,
        theme.type_scale.caption,
    );
    div()
        .col()
        .gap(theme.space.md)
        .children([under, glow, hint])
        .build(arena)
}
