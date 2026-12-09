use crate::previews::{
    ACT_PREVIEW_CHECKBOX, ACT_PREVIEW_OPEN_MODAL, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_SWITCH,
};
use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Checkbox, ColumnAlign,
    ControlSize, DataTable, RadioGroup, RadioItem, RadioOrientation, Separator, Switch,
    TableColumn, TableRow, Toast, ToastTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    pub(super) fn render_home_bottom_row(&self, arena: &mut UiArena, vw: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let card_shell = |children: Vec<NodeId>, arena: &mut UiArena| -> NodeId {
            div()
                .col()
                .grow(1.0)
                .gap(t.space.sm)
                .p(t.space.lg)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children(children)
                .build(arena)
        };
        let is_mobile = vw < 800.0;
        let _ = is_mobile;
        // --- Bottom Row (3 balanced columns matching v3.shadcn.com) ---
        // Col 1: Team Members + Cookie Settings
        let member_row =
            |arena: &mut UiArena, name: &str, email: &str, role: &str, st: AvatarStatus| {
                let av = Avatar::new(name)
                    .size(ControlSize::Sm)
                    .status(st)
                    .build(arena, t);
                let nm = text_medium(arena, name, c.text, t.type_scale.small);
                let em = text(arena, email, c.text_muted, t.type_scale.caption);
                let info = div()
                    .col()
                    .grow(1.0)
                    .gap(1.0)
                    .children([nm, em])
                    .build(arena);
                let role_btn = Badge::new(role).tone(BadgeTone::Neutral).build(arena, t);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(t.space.sm)
                    .children([av, info, role_btn])
                    .build(arena)
            };
        let card_team = card_shell(
            vec![
                text_semibold(arena, "Team Members", c.text, t.type_scale.label),
                text(
                    arena,
                    "Invite your team members to collaborate.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                member_row(
                    arena,
                    "Sofia Davis",
                    "m@example.com",
                    "Owner v",
                    AvatarStatus::Online,
                ),
                member_row(
                    arena,
                    "Jackson Lee",
                    "p@example.com",
                    "Member v",
                    AvatarStatus::Away,
                ),
                member_row(
                    arena,
                    "Isabella Nguyen",
                    "i@example.com",
                    "Member v",
                    AvatarStatus::Busy,
                ),
            ],
            arena,
        );

        let sw_strict = Switch::new(
            if self.preview.switch_on {
                "Strictly Necessary (On)"
            } else {
                "Strictly Necessary (Off)"
            },
            self.preview.switch_on,
        )
        .size(ControlSize::Sm)
        .on_click(ACT_PREVIEW_SWITCH)
        .build(arena, t);
        let cb_func = Checkbox::new(self.preview.checkbox_state)
            .label("Functional Cookies")
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_CHECKBOX)
            .build(arena, t);
        let card_cookies = card_shell(
            vec![
                text_semibold(arena, "Cookie Settings", c.text, t.type_scale.label),
                text(
                    arena,
                    "Manage your cookie settings here.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                sw_strict,
                Separator::horizontal().build(arena, t),
                cb_func,
            ],
            arena,
        );

        let col_left = div()
            .col()
            .grow(1.0)
            .gap(t.space.md)
            .children([card_team, card_cookies])
            .build(arena);

        // Col 2: Chat card (Sofia Davis)
        let chat_av = Avatar::new("Sofia Davis")
            .size(ControlSize::Sm)
            .status(AvatarStatus::Online)
            .build(arena, t);
        let chat_user = div()
            .col()
            .grow(1.0)
            .children([
                text_semibold(arena, "Sofia Davis", c.text, t.type_scale.small),
                text(arena, "m@example.com", c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let chat_plus = Button::new("+")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_OPEN_MODAL)
            .build(arena, t);
        let chat_hdr = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .children([chat_av, chat_user, chat_plus])
            .build(arena);

        let bubble_left = |arena: &mut UiArena, msg: &str| {
            let b = div()
                .px(t.space.md)
                .py(t.space.sm)
                .bg(c.elevated)
                .rounded(t.radius.md)
                .child(text(arena, msg, c.text, t.type_scale.small))
                .build(arena);
            div().row().w_full().justify_start().child(b).build(arena)
        };
        let bubble_right = |arena: &mut UiArena, msg: &str| {
            let b = div()
                .px(t.space.md)
                .py(t.space.sm)
                .bg(c.accent)
                .rounded(t.radius.md)
                .child(text_medium(arena, msg, c.on_accent, t.type_scale.small))
                .build(arena);
            div().row().w_full().justify_end().child(b).build(arena)
        };

        let chat_input = div()
            .row()
            .grow(1.0)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text(
                arena,
                "Type your message...",
                c.text_muted,
                t.type_scale.small,
            ))
            .build(arena);
        let chat_send = Button::new("Send")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let chat_footer = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.xs)
            .children([chat_input, chat_send])
            .build(arena);

        let col_mid = card_shell(
            vec![
                chat_hdr,
                Separator::horizontal().build(arena, t),
                bubble_left(arena, "Hi, how can I help you today?"),
                bubble_right(arena, "Hey, I'm having trouble with my account."),
                bubble_left(arena, "What seems to be the problem?"),
                bubble_right(arena, "I can't log in."),
                div().grow(1.0).build(arena),
                chat_footer,
            ],
            arena,
        );

        // Col 3: Workspace Crates (DataTable + RadioGroup + Toast)
        let table = DataTable::new(
            [
                TableColumn::new("Crate").width(120.0),
                TableColumn::new("Role"),
                TableColumn::new("Tests")
                    .width(56.0)
                    .align(ColumnAlign::Right),
            ],
            [
                TableRow::new(["eayui-core", "wgpu SDF + Taffy", "69"]),
                TableRow::new(["eayui-comp", "28 Rust builders", "51"]),
                TableRow::new(["eayui-docs", "Native & WASM", "28"]),
            ],
        )
        .build(arena, t);
        let backend_radio = RadioGroup::new(
            [
                RadioItem::new("Metal", ACT_PREVIEW_RADIO_BASE),
                RadioItem::new("Vulkan", ACT_PREVIEW_RADIO_BASE + 1),
                RadioItem::new("WebGPU", ACT_PREVIEW_RADIO_BASE + 2),
            ],
            Some(self.preview.radio_selected),
        )
        .orientation(RadioOrientation::Horizontal)
        .size(ControlSize::Sm)
        .build(arena, t);
        let toast = Toast::new(
            "100% Pure Rust GPU",
            "Zero HTML/CSS — 120 FPS native & WASM.",
        )
        .tone(ToastTone::Success)
        .build(arena, t);

        let col_right = card_shell(
            vec![
                text_semibold(arena, "Workspace & Pipeline", c.text, t.type_scale.label),
                text(
                    arena,
                    "Live DataTable, RadioGroup, and Toast.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                table,
                backend_radio,
                toast,
            ],
            arena,
        );

        let bottom_section = if vw >= 1120.0 {
            div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid, col_right])
                .build(arena)
        } else if vw >= 760.0 {
            let b1 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid])
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([b1, col_right])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([col_left, col_mid, col_right])
                .build(arena)
        };

        bottom_section
    }
}
