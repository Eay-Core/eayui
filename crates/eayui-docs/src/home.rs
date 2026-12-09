//! `v3.shadcn.com`-inspired Landing Page (`/`) with live interactive bento showcase.

use crate::previews::{
    ACT_PREVIEW_CHECKBOX, ACT_PREVIEW_OPEN_MODAL, ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE,
    ACT_PREVIEW_STEPPER_DEC, ACT_PREVIEW_STEPPER_INC, ACT_PREVIEW_SWITCH,
};
use crate::{ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_THEMES, DocsApp, SCROLL_HOME};
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Checkbox, ColumnAlign,
    ControlSize, DataTable, RadioGroup, RadioItem, RadioOrientation, Separator, Switch,
    TableColumn, TableRow, Toast, ToastTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_semibold};

impl DocsApp {
    pub(crate) fn render_home_landing(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        // --- Hero (left-aligned inside centered max-w container, matching v3.shadcn.com) ---
        let announce = text_medium(
            arena,
            "Pure Rust GPU UI  •  82 Components  ->",
            c.text_secondary,
            t.type_scale.small,
        );
        let hero_title = text_bold(arena, "Build your component library", c.text, 34.0);
        let hero_sub = text(
            arena,
            "A set of beautifully-designed, GPU-instanced Rust components powered by wgpu, taffy Flexbox, and cosmic-text. Native desktop & WebAssembly.",
            c.text_muted,
            t.type_scale.label,
        );
        let cta_start = Button::new("Get Started")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_DOCS)
            .build(arena, t);
        let cta_browse = Button::new("Browse Components")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let cta_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([cta_start, cta_browse])
            .build(arena);

        let hero = div()
            .col()
            .w_full()
            .py(t.space.xl)
            .gap(t.space.sm)
            .children([announce, hero_title, hero_sub, cta_row])
            .build(arena);

        // --- Example category strip ---
        let ex_tabs = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children([
                Button::new("Examples")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_HOME)
                    .build(arena, t),
                Button::new("Components (82)")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_COMPONENTS)
                    .build(arena, t),
                Button::new("Themes")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_THEMES)
                    .build(arena, t),
                Button::new("Docs")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_NAV_DOCS)
                    .build(arena, t),
            ])
            .build(arena);

        // Helper for crisp shadcn card shell (children evaluated before arena borrow).
        let card_shell = |children: Vec<NodeId>, arena: &mut UiArena| {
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

        // --- Top Row (4 symmetrical cards matching v3.shadcn.com) ---
        // 1. Total Revenue
        let rev_dots: Vec<NodeId> = [22.0_f32, 34.0, 26.0, 18.0, 28.0, 32.0, 52.0]
            .into_iter()
            .map(|h| {
                let stem = div()
                    .w(2.0)
                    .h(h)
                    .bg(c.border_strong)
                    .rounded(1.0)
                    .build(arena);
                let dot = div()
                    .w(6.0)
                    .h(6.0)
                    .bg(c.accent)
                    .rounded(t.radius.full)
                    .build(arena);
                div()
                    .col()
                    .grow(1.0)
                    .items_center()
                    .gap(2.0)
                    .children([dot, stem])
                    .build(arena)
            })
            .collect();
        let rev_chart = div()
            .row()
            .w_full()
            .h(64.0)
            .items_end()
            .gap(t.space.xs)
            .children(rev_dots)
            .build(arena);
        let card_revenue = card_shell(
            vec![
                text_medium(arena, "Total Revenue", c.text_secondary, t.type_scale.small),
                text_bold(arena, "$15,231.89", c.text, 24.0),
                text(
                    arena,
                    "+20.1% from last month",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                rev_chart,
            ],
            arena,
        );

        // 2. Subscriptions (+2350 + 8 vertical white bars)
        let sub_bars: Vec<NodeId> = [48.0_f32, 62.0, 38.0, 56.0, 44.0, 52.0, 58.0, 42.0]
            .into_iter()
            .map(|h| {
                div()
                    .grow(1.0)
                    .h(h)
                    .bg(c.accent)
                    .rounded(t.radius.sm)
                    .build(arena)
            })
            .collect();
        let sub_chart = div()
            .row()
            .w_full()
            .h(64.0)
            .items_end()
            .gap(6.0)
            .children(sub_bars)
            .build(arena);
        let card_subs = card_shell(
            vec![
                text_medium(arena, "Subscriptions", c.text_secondary, t.type_scale.small),
                text_bold(arena, "+2350", c.text, 24.0),
                text(
                    arena,
                    "+180.1% from last month",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                sub_chart,
            ],
            arena,
        );

        // 3. Calendar (June 2026 7-column grid)
        let cal_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(arena, "<", c.text_muted, t.type_scale.small),
                text_semibold(arena, "June 2026", c.text, t.type_scale.small),
                text(arena, ">", c.text_muted, t.type_scale.small),
            ])
            .build(arena);
        let dow_cells: Vec<NodeId> = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| {
                div()
                    .row()
                    .grow(1.0)
                    .justify_center()
                    .child(text(arena, d, c.text_muted, t.type_scale.caption))
                    .build(arena)
            })
            .collect();
        let dow_row = div().row().w_full().children(dow_cells).build(arena);
        let weeks: [[&str; 7]; 4] = [
            ["31", "1", "2", "3", "4", "5", "6"],
            ["7", "8", "9", "10", "11", "12", "13"],
            ["14", "15", "16", "17", "18", "19", "20"],
            ["21", "22", "23", "24", "25", "26", "27"],
        ];
        let mut cal_rows = vec![cal_hdr, dow_row];
        for week in weeks {
            let cells: Vec<NodeId> = week
                .into_iter()
                .map(|day| {
                    let is_selected = day == "5" || day == "13";
                    let is_in_range = matches!(day, "6" | "7" | "8" | "9" | "10" | "11" | "12");
                    let fg = if is_selected {
                        c.on_accent
                    } else if day == "31" {
                        c.text_muted
                    } else {
                        c.text
                    };
                    let mut cell = div()
                        .row()
                        .grow(1.0)
                        .h(22.0)
                        .items_center()
                        .justify_center()
                        .rounded(t.radius.sm)
                        .child(text_medium(arena, day, fg, t.type_scale.caption));
                    if is_selected {
                        cell = cell.bg(c.accent);
                    } else if is_in_range {
                        cell = cell.bg(c.elevated);
                    }
                    cell.build(arena)
                })
                .collect();
            cal_rows.push(div().row().w_full().gap(2.0).children(cells).build(arena));
        }
        let card_calendar = card_shell(cal_rows, arena);

        // 4. Move Goal (interactive - / 360 / + + 12 bars + Set Goal button)
        let goal_cal = 300 + self.preview.stepper_value * 15;
        let dec_btn = Button::new("-")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPPER_DEC)
            .build(arena, t);
        let inc_btn = Button::new("+")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_STEPPER_INC)
            .build(arena, t);
        let goal_center = div()
            .col()
            .grow(1.0)
            .items_center()
            .children([
                text_bold(arena, format!("{goal_cal}"), c.text, 28.0),
                text(arena, "CALORIES/DAY", c.text_muted, 10.0),
            ])
            .build(arena);
        let goal_ctrl = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([dec_btn, goal_center, inc_btn])
            .build(arena);
        let goal_bars: Vec<NodeId> = [
            28.0_f32, 22.0, 16.0, 26.0, 20.0, 24.0, 18.0, 30.0, 22.0, 16.0, 24.0, 28.0,
        ]
        .into_iter()
        .map(|h| div().grow(1.0).h(h).bg(c.accent).rounded(2.0).build(arena))
        .collect();
        let goal_chart = div()
            .row()
            .w_full()
            .h(34.0)
            .items_end()
            .gap(4.0)
            .children(goal_bars)
            .build(arena);
        let set_goal_btn = Button::new("Set Goal")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_NAV_COMPONENTS)
            .build(arena, t);
        let card_goal = card_shell(
            vec![
                text_semibold(arena, "Move Goal", c.text, t.type_scale.body),
                text(
                    arena,
                    "Set your daily activity goal.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                goal_ctrl,
                goal_chart,
                set_goal_btn,
            ],
            arena,
        );

        let vw = arena.viewport_width;
        let top_section = if vw >= 1120.0 {
            div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs, card_calendar, card_goal])
                .build(arena)
        } else if vw >= 760.0 {
            let r1 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs])
                .build(arena);
            let r2 = div()
                .row()
                .w_full()
                .gap(t.space.md)
                .children([card_calendar, card_goal])
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([r1, r2])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([card_revenue, card_subs, card_calendar, card_goal])
                .build(arena)
        };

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

        let page_px = if vw < 800.0 { t.space.md } else { t.space.xl };
        let container = div()
            .col()
            .w_full()
            .max_w(1280.0)
            .gap(t.space.md)
            .px(page_px)
            .py(t.space.lg)
            .children([hero, ex_tabs, top_section, bottom_section])
            .build(arena);

        let body_h = (arena.viewport_height - 56.0).max(120.0);
        div()
            .col()
            .w_full()
            .h(body_h)
            .min_h(0.0)
            .items_center()
            .scroll_y(SCROLL_HOME)
            .child(container)
            .build(arena)
    }
}
