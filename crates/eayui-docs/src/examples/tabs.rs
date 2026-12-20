//! Interactive shadcn Base-Nova documentation page for [`Tabs`]
//! (`ComponentId::Tabs`, route `#/docs/components/tabs`).

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, Field, FieldLabel, IconKind,
    LabelDirection, TabsContent, TabsDirection, TabsList, TabsOrientation, TabsRoot, TabsTrigger,
    TabsVariant, TextInput,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium};

/// Builds the Base-Nova Account / Password interactive tabbed Card hero preview.
pub(crate) fn build_tabs_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let ft = &state.ft;
    let tr_acc = TabsTrigger::new(
        "Account",
        ft.tabs_hero_idx == 0,
        crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::TabsHero(0))),
    )
    .anim_id(7001)
    .build(arena, theme);
    let tr_pw = TabsTrigger::new(
        "Password",
        ft.tabs_hero_idx == 1,
        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsHero(1))),
    )
    .anim_id(7002)
    .build(arena, theme);
    let list = TabsList::new([tr_acc, tr_pw]).build(arena, theme);

    let panel_card = if ft.tabs_hero_idx == 0 {
        let l1 = FieldLabel::new("Name")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                13,
            ))))
            .build(arena, theme);
        let i1 = TextInput::new(&ft.tabs_account_name)
            .focused(ft.focused_slot == Some(13))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(13)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                13,
            ))))
            .build(arena, theme);
        let f1 = Field::new([l1, i1]).build(arena, theme);

        let l2 = FieldLabel::new("Username")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                14,
            ))))
            .build(arena, theme);
        let i2 = TextInput::new(&ft.tabs_account_user)
            .focused(ft.focused_slot == Some(14))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(14)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                14,
            ))))
            .build(arena, theme);
        let f2 = Field::new([l2, i2]).build(arena, theme);

        let fields = div()
            .col()
            .w_full()
            .gap(theme.space.md)
            .children([f1, f2])
            .build(arena);
        let mut footer_items = vec![
            Button::new("Save changes")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                    crate::FtMsg::TabsHeroSave,
                )))
                .build(arena, theme),
        ];
        if let Some(msg) = ft.tabs_hero_saved {
            footer_items.push(Badge::new(msg).tone(BadgeTone::Success).build(arena, theme));
        }
        let footer = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(footer_items)
            .build(arena);

        Card::new("Account")
            .description("Make changes to your account here. Click save when you're done.")
            .child(fields)
            .footer(footer)
            .build(arena, theme)
    } else {
        let l1 = FieldLabel::new("Current password")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                15,
            ))))
            .build(arena, theme);
        let i1 = TextInput::new(&ft.tabs_pw_current)
            .focused(ft.focused_slot == Some(15))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(15)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                15,
            ))))
            .build(arena, theme);
        let f1 = Field::new([l1, i1]).build(arena, theme);

        let l2 = FieldLabel::new("New password")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                16,
            ))))
            .build(arena, theme);
        let i2 = TextInput::new(&ft.tabs_pw_new)
            .placeholder("Enter new password")
            .focused(ft.focused_slot == Some(16))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(16)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                16,
            ))))
            .build(arena, theme);
        let f2 = Field::new([l2, i2]).build(arena, theme);

        let fields = div()
            .col()
            .w_full()
            .gap(theme.space.md)
            .children([f1, f2])
            .build(arena);
        let mut footer_items = vec![
            Button::new("Save password")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                    crate::FtMsg::TabsHeroSave,
                )))
                .build(arena, theme),
        ];
        if let Some(msg) = ft.tabs_hero_saved {
            footer_items.push(Badge::new(msg).tone(BadgeTone::Success).build(arena, theme));
        }
        let footer = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children(footer_items)
            .build(arena);

        Card::new("Password")
            .description("Change your password here. After saving, you'll be logged out.")
            .child(fields)
            .footer(footer)
            .build(arena, theme)
    };

    let content = TabsContent::new(panel_card)
        .anim_id(7000, ft.tabs_hero_idx)
        .build(arena);
    let root = TabsRoot::new(list, content).build(arena, theme);

    div().col().w_full().max_w(440.0).child(root).build(arena)
}

impl DocsApp {
    pub(super) fn examples_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.tabs_sec_composition(arena),
            self.tabs_sec_line(arena),
            self.tabs_sec_vertical(arena),
            self.tabs_sec_disabled(arena),
            self.tabs_sec_icons(arena),
            self.tabs_sec_rtl(arena),
        ]
    }

    fn tabs_sec_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let lines = [
            "TabsRoot (orientation: Horizontal | Vertical, direction: Ltr | Rtl)",
            "├── TabsList (variant: Default | Line)",
            "│   ├── TabsTrigger (label, active, icon, disabled, anim_id)",
            "│   └── TabsTrigger (...)",
            "└── TabsContent (120 FPS GPU spring fade + axis slide via anim_id)",
        ];
        let mut rows = Vec::with_capacity(lines.len());
        for line in lines {
            rows.push(text(arena, line, c.text, t.type_scale.caption));
        }
        let box_node = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(rows)
            .build(arena);
        let framed = self.example_frame(
            arena,
            "Composition",
            "Compose TabsRoot, TabsList, TabsTrigger, and TabsContent—or use Tabs::new(...) for a quick strip.",
            box_node,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_COMPOSITION)
            .child(framed)
            .build(arena)
    }

    fn tabs_sec_line(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let labels = ["Overview", "Analytics", "Reports"];
        let copies = [
            "View your key metrics, deployment health, and recent activity in real time.",
            "Track GPU frame pacing, shader draw calls, and interaction latency across sessions.",
            "Export monthly usage summaries and audit logs as CSV or JSON.",
        ];
        let triggers: Vec<NodeId> = labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                TabsTrigger::new(
                    *lbl,
                    ft.tabs_line_idx == i,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsLine(i))),
                )
                .variant(TabsVariant::Line)
                .anim_id(7100 + i as u64)
                .build(arena, t)
            })
            .collect();
        let list = TabsList::new(triggers)
            .variant(TabsVariant::Line)
            .w_full(true)
            .build(arena, t);
        let panel = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(4.0)
            .children([
                text_medium(arena, labels[ft.tabs_line_idx], c.text, t.type_scale.small),
                text(
                    arena,
                    copies[ft.tabs_line_idx],
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let content = TabsContent::new(panel)
            .anim_id(7110, ft.tabs_line_idx)
            .build(arena);
        let root = TabsRoot::new(list, content).build(arena, t);
        let stage = div().col().w_full().max_w(460.0).child(root).build(arena);
        let framed = self.example_frame(
            arena,
            "Line",
            "Use TabsVariant::Line on TabsList and TabsTrigger for a minimal underline indicator.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_LINE)
            .child(framed)
            .build(arena)
    }

    fn tabs_sec_vertical(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let items = [
            (
                "Account",
                "Manage profile identity, display handle, and avatar.",
            ),
            (
                "Password",
                "Rotate credentials, hardware keys, and active sessions.",
            ),
            (
                "Notifications",
                "Configure desktop push, mentions, and weekly digest alerts.",
            ),
        ];
        let triggers: Vec<NodeId> = items
            .iter()
            .enumerate()
            .map(|(i, (lbl, _))| {
                TabsTrigger::new(
                    *lbl,
                    ft.tabs_vert_idx == i,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsVert(i))),
                )
                .orientation(TabsOrientation::Vertical)
                .variant(TabsVariant::Line)
                .anim_id(7200 + i as u64)
                .build(arena, t)
            })
            .collect();
        let list = TabsList::new(triggers)
            .orientation(TabsOrientation::Vertical)
            .variant(TabsVariant::Line)
            .build(arena, t);
        let (title, desc) = items[ft.tabs_vert_idx];
        let panel = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(4.0)
            .children([
                text_medium(arena, title, c.text, t.type_scale.small),
                text(arena, desc, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let content = TabsContent::new(panel)
            .orientation(TabsOrientation::Vertical)
            .anim_id(7210, ft.tabs_vert_idx)
            .build(arena);
        let root = TabsRoot::new(list, content)
            .orientation(TabsOrientation::Vertical)
            .build(arena, t);
        let stage = div().col().w_full().max_w(520.0).child(root).build(arena);
        let framed = self.example_frame(
            arena,
            "Vertical",
            "Set TabsOrientation::Vertical on TabsRoot, TabsList, and TabsTrigger for a side-by-side rail.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_VERTICAL)
            .child(framed)
            .build(arena)
    }

    fn tabs_sec_disabled(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let tr0 = TabsTrigger::new(
            "Home",
            ft.tabs_dis_idx == 0,
            crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::TabsDis(0))),
        )
        .anim_id(7300)
        .build(arena, t);
        let tr1 = TabsTrigger::new(
            "Settings",
            ft.tabs_dis_idx == 1,
            crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsDis(1))),
        )
        .anim_id(7301)
        .build(arena, t);
        let tr2 = TabsTrigger::new(
            "Disabled",
            false,
            crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsDis(2))),
        )
        .disabled(true)
        .build(arena, t);
        let list = TabsList::new([tr0, tr1, tr2]).build(arena, t);
        let copy = if ft.tabs_dis_idx == 0 {
            "Home dashboard — click Settings to switch; Disabled cannot be activated."
        } else {
            "Settings panel — Disabled tab stays dimmed and suppresses pointer events."
        };
        let panel = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text(arena, copy, c.text_muted, t.type_scale.caption))
            .build(arena);
        let content = TabsContent::new(panel)
            .anim_id(7310, ft.tabs_dis_idx)
            .build(arena);
        let root = TabsRoot::new(list, content).build(arena, t);
        let stage = div().col().w_full().max_w(440.0).child(root).build(arena);
        let framed = self.example_frame(
            arena,
            "Disabled",
            "Call .disabled(true) on any TabsTrigger to dim it and prevent pointer activation.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_DISABLED)
            .child(framed)
            .build(arena)
    }

    fn tabs_sec_icons(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let specs = [
            (
                "Preview",
                IconKind::Eye,
                "Live interactive GPU preview rendered at 120 FPS.",
            ),
            (
                "Code",
                IconKind::File,
                "Zero-runtime Pure Rust builder syntax with full type safety.",
            ),
            (
                "Settings",
                IconKind::Settings,
                "Theme tokens, radius scale, and accessibility preferences.",
            ),
        ];
        let triggers: Vec<NodeId> = specs
            .iter()
            .enumerate()
            .map(|(i, (lbl, icon, _))| {
                TabsTrigger::new(
                    *lbl,
                    ft.tabs_icon_idx == i,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsIcon(i))),
                )
                .icon(*icon)
                .anim_id(7400 + i as u64)
                .build(arena, t)
            })
            .collect();
        let list = TabsList::new(triggers).build(arena, t);
        let panel = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text(
                arena,
                specs[ft.tabs_icon_idx].2,
                c.text_muted,
                t.type_scale.caption,
            ))
            .build(arena);
        let content = TabsContent::new(panel)
            .anim_id(7410, ft.tabs_icon_idx)
            .build(arena);
        let root = TabsRoot::new(list, content).build(arena, t);
        let stage = div().col().w_full().max_w(440.0).child(root).build(arena);
        let framed = self.example_frame(
            arena,
            "Icons",
            "Pair TabsTrigger::icon(IconKind) with crisp SDF GPU glyphs that automatically mirror in RTL.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_ICONS)
            .child(framed)
            .build(arena)
    }

    fn tabs_sec_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let specs = [
            (
                "الحساب",
                "قم بتحديث معلومات حسابك وتفضيلات الملف الشخصي من هنا.",
            ),
            (
                "كلمة المرور",
                "قم بتغيير كلمة المرور الخاصة بك للحفاظ على أمان حسابك.",
            ),
            (
                "الإشعارات",
                "تحكم في تنبيهات البريد الإلكتروني والإشعارات الفورية.",
            ),
        ];
        let triggers: Vec<NodeId> = specs
            .iter()
            .enumerate()
            .map(|(i, (lbl, _))| {
                TabsTrigger::new(
                    *lbl,
                    ft.tabs_rtl_idx == i,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsRtl(i))),
                )
                .direction(TabsDirection::Rtl)
                .anim_id(7500 + i as u64)
                .build(arena, t)
            })
            .collect();
        let list = TabsList::new(triggers)
            .direction(TabsDirection::Rtl)
            .build(arena, t);
        let (title, body) = specs[ft.tabs_rtl_idx];
        let panel = div()
            .col()
            .w_full()
            .items_end()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(4.0)
            .children([
                FieldLabel::new(title)
                    .direction(LabelDirection::Rtl)
                    .build(arena, t),
                text(arena, body, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let content = TabsContent::new(panel)
            .direction(TabsDirection::Rtl)
            .anim_id(7510, ft.tabs_rtl_idx)
            .build(arena);
        let root = TabsRoot::new(list, content)
            .direction(TabsDirection::Rtl)
            .build(arena, t);
        let stage = div().col().w_full().max_w(440.0).child(root).build(arena);
        let framed = self.example_frame(
            arena,
            "RTL",
            "Right-to-left Arabic Tabs mirroring strip order, alignment, and slide transitions.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_TABS_RTL)
            .child(framed)
            .build(arena)
    }
}
