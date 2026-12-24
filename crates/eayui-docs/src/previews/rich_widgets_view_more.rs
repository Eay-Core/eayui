use super::rich_widgets_state::*;
use eayui_components::{JsonTree, NavIndicator, NavLink, NavLinks, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

pub(super) fn json_tree_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    rw: &RichWidgetsDemoState,
) -> NodeId {
    let c = &theme.colors;
    let root = demo_json_tree_node();
    ui!(arena, theme =>
        Column(
            w_full,
            max_w: 560.0,
            gap: theme.space.sm,
            children: [
                JsonTree(
                    &root,
                    title: "eayui-manifest.json",
                    expanded_mask: rw.json_mask,
                    on_toggle: |i| crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonToggle(i))),
                    on_expand_collapse: (
                        crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonExpand)),
                        crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonCollapse)),
                    ),
                    on_copy_json: (
                        crate::Msg::Demo(crate::DemoMsg::Rw(crate::RwMsg::JsonCopy)),
                        rw.json_copied,
                    ),
                ),
                Text(
                    "Click any object or array row to fold/unfold nodes, or copy pretty JSON.",
                    color: c.text_muted,
                    size: theme.type_scale.caption,
                ),
            ],
        )
    )
}

pub(super) fn nav_links_preview(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let row = |arena: &mut UiArena, id: u64, ind: NavIndicator| {
        ui!(arena, theme =>
            NavLinks(
                id,
                ["Product", "Solutions", "Pricing", "Docs"].map(NavLink::new),
                indicator: ind,
            )
        )
    };
    ui!(arena, theme =>
        Column(
            gap: theme.space.md,
            children: [
                row(arena, 0x4E4C_0F01, NavIndicator::Underline),
                row(arena, 0x4E4C_0F02, NavIndicator::Highlight),
                Text(
                    "Hover the links: the underline and highlight glide to the pointer, then settle on the active link.",
                    color: c.text_muted,
                    size: theme.type_scale.caption,
                ),
            ],
        )
    )
}
