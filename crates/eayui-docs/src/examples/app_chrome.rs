use crate::previews::app_chrome_state::*;
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Badge, BadgeTone, BottomNavItem, BottomNavStyle, BottomNavigationBar, ExpansionTile, FabSize,
    FabTone, FloatingActionButton, IconKind, NavRailDestination, NavigationRail, TagInput,
    add_unique_tag,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text};

impl DocsApp {
    pub(crate) fn handle_app_chrome_actions(&mut self, action_id: ActionId) -> bool {
        let ac = &mut self.preview.app_chrome;
        match action_id {
            id if (ACT_AC_EXP_TOGGLE_BASE..ACT_AC_EXP_TOGGLE_BASE + 3).contains(&id) => {
                let idx = (id - ACT_AC_EXP_TOGGLE_BASE) as usize;
                ac.exp_open[idx] = !ac.exp_open[idx];
            }
            ACT_AC_EXP_EXPAND_ALL => ac.exp_open = [true, true, true],
            ACT_AC_EXP_COLLAPSE_ALL => ac.exp_open = [false, false, false],
            id if (ACT_AC_BNAV_SELECT_BASE..ACT_AC_BNAV_SELECT_BASE + 4).contains(&id) => {
                ac.bnav_active = (id - ACT_AC_BNAV_SELECT_BASE) as usize;
            }
            id if (ACT_AC_BNAV_STYLE_BASE..ACT_AC_BNAV_STYLE_BASE + 3).contains(&id) => {
                ac.bnav_style = match id - ACT_AC_BNAV_STYLE_BASE {
                    1 => BottomNavStyle::Shifting,
                    2 => BottomNavStyle::FloatingPill,
                    _ => BottomNavStyle::Fixed,
                };
            }
            ACT_AC_BNAV_LABELS => ac.bnav_show_labels = !ac.bnav_show_labels,
            ACT_AC_FAB_CLICK => {
                ac.fab_dial_open = !ac.fab_dial_open;
                ac.fab_last_action = if ac.fab_dial_open {
                    "Speed Dial expanded — pick a quick action"
                } else {
                    "Speed Dial collapsed"
                };
            }
            id if (ACT_AC_FAB_DIAL_BASE..ACT_AC_FAB_DIAL_BASE + 3).contains(&id) => {
                ac.fab_last_action = match id - ACT_AC_FAB_DIAL_BASE {
                    0 => "Created New Document via Speed Dial",
                    1 => "Created New Folder via Speed Dial",
                    _ => "Started 120 FPS GPU Benchmark",
                };
                ac.fab_dial_open = false;
            }
            id if (ACT_AC_FAB_SIZE_BASE..ACT_AC_FAB_SIZE_BASE + 4).contains(&id) => {
                ac.fab_size = match id - ACT_AC_FAB_SIZE_BASE {
                    0 => FabSize::Small,
                    2 => FabSize::Large,
                    3 => FabSize::Extended,
                    _ => FabSize::Regular,
                };
            }
            id if (ACT_AC_FAB_TONE_BASE..ACT_AC_FAB_TONE_BASE + 3).contains(&id) => {
                ac.fab_tone = match id - ACT_AC_FAB_TONE_BASE {
                    1 => FabTone::Surface,
                    2 => FabTone::Danger,
                    _ => FabTone::Accent,
                };
            }
            id if (ACT_AC_RAIL_SELECT_BASE..ACT_AC_RAIL_SELECT_BASE + 4).contains(&id) => {
                ac.rail_selected = (id - ACT_AC_RAIL_SELECT_BASE) as usize;
            }
            ACT_AC_RAIL_EXTENDED => ac.rail_extended = !ac.rail_extended,
            ACT_AC_TAG_FOCUS => {
                ac.tag_focused = true;
                self.focused_field = Some(FocusedField::TagInput);
            }
            id if (ACT_AC_TAG_REMOVE_BASE..ACT_AC_TAG_REMOVE_BASE + 12).contains(&id) => {
                let idx = (id - ACT_AC_TAG_REMOVE_BASE) as usize;
                if idx < ac.tag_items.len() {
                    ac.tag_items.remove(idx);
                }
            }
            id if (ACT_AC_TAG_SUG_BASE..ACT_AC_TAG_SUG_BASE + 4).contains(&id) => {
                let idx = (id - ACT_AC_TAG_SUG_BASE) as usize;
                if let Some(&tag) = TAG_INPUT_SUGGESTIONS.get(idx) {
                    let _ = add_unique_tag(&mut ac.tag_items, tag, 8);
                }
            }
            ACT_AC_TAG_RESET => {
                ac.tag_items = vec!["rust".to_string(), "wgpu".to_string(), "wasm".to_string()];
                ac.tag_draft.clear();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn examples_expansion_tile(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let ac = &self.preview.app_chrome;

        let b1 = text(
            arena,
            "Borderless inset tile ideal for nested sidebar or settings groups.",
            c.text_secondary,
            t.type_scale.small,
        );
        let borderless = ExpansionTile::new(
            91,
            "Borderless Disclosure Row",
            ac.exp_open[0],
            crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::ExpToggle(0))),
            b1,
        )
        .subtitle("Minimal chrome without outer card border")
        .bordered(false)
        .width(420.0)
        .build(arena, t);

        let b2 = div()
            .row()
            .gap(8.0)
            .children([
                Badge::new("Zero Alloc")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                Badge::new("WGSL SDF")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
            ])
            .build(arena);
        let badged = ExpansionTile::new(
            92,
            "Status & Leading Icon",
            true,
            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::ExpToggle(1))),
            b2,
        )
        .leading_icon(IconKind::Check)
        .badge("Verified", BadgeTone::Success)
        .width(420.0)
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Borderless Variant",
                "Clean disclosure tile inside nested lists.",
                borderless,
            ),
            self.example_frame(
                arena,
                "Icon + Semantic Badge",
                "Combines leading geometric icon with status pill.",
                badged,
            ),
        ]
    }

    pub(super) fn examples_bottom_navigation_bar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let active = self.preview.app_chrome.bnav_active;

        let mk_items = || {
            [
                BottomNavItem::new(
                    "Home",
                    IconKind::Grid,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::BnavSelect(0))),
                ),
                BottomNavItem::new(
                    "Inbox",
                    IconKind::File,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(1))),
                )
                .badge("3"),
                BottomNavItem::new(
                    "Profile",
                    IconKind::Settings,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::BnavSelect(2))),
                ),
            ]
        };

        let floating = BottomNavigationBar::new(mk_items(), active)
            .style(BottomNavStyle::FloatingPill)
            .width(340.0)
            .build(arena, t);

        let shifting = BottomNavigationBar::new(mk_items(), active)
            .style(BottomNavStyle::Shifting)
            .show_labels(false)
            .width(340.0)
            .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Floating Pill Dock",
                "Detached capsule bar with soft shadow elevation.",
                floating,
            ),
            self.example_frame(
                arena,
                "Shifting Icon-Only Mode",
                "Expands only the active destination label cleanly.",
                shifting,
            ),
        ]
    }

    pub(super) fn examples_floating_action_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let sizes = div()
            .row()
            .wrap()
            .items_center()
            .gap(14.0)
            .children([
                FloatingActionButton::new(
                    IconKind::Plus,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .size(FabSize::Small)
                .build(arena, t),
                FloatingActionButton::new(
                    IconKind::Plus,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .size(FabSize::Regular)
                .build(arena, t),
                FloatingActionButton::new(
                    IconKind::Sparkles,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .size(FabSize::Large)
                .build(arena, t),
                FloatingActionButton::extended(
                    IconKind::Plus,
                    "Compose",
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .build(arena, t),
            ])
            .build(arena);

        let tones = div()
            .row()
            .wrap()
            .items_center()
            .gap(14.0)
            .children([
                FloatingActionButton::extended(
                    IconKind::Sparkles,
                    "Accent",
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .tone(FabTone::Accent)
                .build(arena, t),
                FloatingActionButton::extended(
                    IconKind::Settings,
                    "Surface",
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .tone(FabTone::Surface)
                .build(arena, t),
                FloatingActionButton::extended(
                    IconKind::Close,
                    "Delete",
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::FabClick)),
                )
                .tone(FabTone::Danger)
                .build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Size Presets",
                "Small (38px), Regular (48px), Large (56px), and Extended pill.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Semantic Tones",
                "Accent, neutral elevated Surface, and destructive Danger variants.",
                tones,
            ),
        ]
    }

    pub(super) fn examples_navigation_rail(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let sel = self.preview.app_chrome.rail_selected;
        let mk_dests = || {
            [
                NavRailDestination::new(
                    "Feed",
                    IconKind::Grid,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::RailSelect(0))),
                ),
                NavRailDestination::new(
                    "Tasks",
                    IconKind::Check,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailSelect(1))),
                )
                .badge("9"),
                NavRailDestination::new(
                    "Docs",
                    IconKind::File,
                    crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::RailSelect(2))),
                ),
            ]
        };

        let compact = NavigationRail::new(mk_dests(), sel)
            .id(0x4E52_0002)
            .extended(false)
            .height(210.0)
            .build(arena, t);
        let extended = NavigationRail::new(mk_dests(), sel)
            .id(0x4E52_0003)
            .extended(true)
            .height(210.0)
            .build(arena, t);

        let side_by_side = div()
            .row()
            .gap(20.0)
            .children([compact, extended])
            .build(arena);
        vec![self.example_frame(
            arena,
            "Compact vs Extended Rail",
            "Compare 72px compact icon rail with 184px extended desktop mode.",
            side_by_side,
        )]
    }

    pub(super) fn examples_tag_input(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let static_tags = vec![
            "design-system".to_string(),
            "gpu".to_string(),
            "accessibility".to_string(),
        ];
        let focused_demo = TagInput::new(
            &static_tags,
            "keyboard",
            crate::Msg::Demo(crate::DemoMsg::Ac(crate::AcMsg::TagFocus)),
            eayui_core::indexed(|i| {
                crate::Msg::Demo(crate::DemoMsg::Ac(crate::demo_msg::AcMsg::TagRemove(i)))
            }),
        )
        .focused(true)
        .max_tags(5)
        .width(420.0)
        .build(arena, t);

        vec![self.example_frame(
            arena,
            "Focused Caret & Limit Counter",
            "Displays theme focus_ring outline, inline live caret, and capacity counter.",
            focused_demo,
        )]
    }
}
