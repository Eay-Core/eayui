use super::state::*;
use crate::{DocsApp, copy_to_clipboard};
use eayui_core::ActionId;

const EXTRA_KANBAN_SEEDS: [(&str, &str, &str); 4] = [
    ("Zero-copy WASM texture upload", "WASM", "Ken Thompson"),
    ("Keyboard focus-ring polish", "A11y", "Barbara Liskov"),
    ("GPU instanced sparkline batch", "Charts", "Donald Knuth"),
    ("Theme preset hot-reload", "Design", "Radia Perlman"),
];

const CHAT_QUICK_PROMPTS: [(&str, &str); 3] = [
    (
        "Optimize WGSL fragment branch cost",
        "Replaced branchy AA step with smoothstep SDF union — saved 0.08 ms/frame on WebGL2 and Metal.",
    ),
    (
        "Add responsive tablet breakpoint",
        "Bound container width to arena.animate_spring so Desktop -> Tablet -> Mobile transitions smoothly at 120 FPS.",
    ),
    (
        "Generate Rust chart snippet",
        "Chart::multi_series(months, [desktop, mobile]).kind(ChartKind::Area).tooltip_indicator(Dot).build(arena, theme)",
    ),
];

const BLOCK_SNIPPETS: [&str; 9] = [
    "// dashboard-01: Collapsible Sidebar + KPI Tiles + Area Chart + DataTable\nAppShell::new(sidebar, navbar, div().col().gap(16.0).children([kpi_grid, area_chart, data_table]).build(arena))\n    .build(arena, theme)",
    "// sidebar-07: Collapsible Icon Rail + Nested Playground + Breadcrumb\nAppShell::new(\n    Sidebar::new(groups).collapsed(collapsed).header(workspace_tile).footer(user_tile).build(arena, theme),\n    Navbar::new().on_toggle_sidebar(ACT_TOGGLE).left([breadcrumb]).build(arena, theme),\n    workspace_canvas,\n).build(arena, theme)",
    "// login-04: Split-Screen Auth Suite (Sign In / Sign Up / 2FA OTP)\ndiv().row().children([auth_form_panel, branded_visual_panel]).build(arena)",
    "// chat-01: Multi-Thread AI Workspace + Live Quick Replies\nAppShell::new(thread_sidebar, status_navbar, div().col().children([messages, quick_chips, composer]).build(arena))\n    .build(arena, theme)",
    "// settings-01: Multi-Tab Workspace Settings (Profile / GPU / Shortcuts / Alerts)\ndiv().row().gap(20.0).children([settings_sidebar, active_settings_panel]).build(arena)",
    "// kanban-01: Interactive Sprint Kanban Board with Column Transitions\nLayoutGrid::responsive(avail_w, 260.0, 3, [backlog_col, wip_col, done_col]).build(arena, theme)",
    "// pricing-01: SaaS Pricing Matrix with Spring Monthly/Annual Interpolation\ndiv().col().children([billing_switch, tier_cards_grid, summary_bar]).build(arena)",
    "// booking-01: Interactive Calendar + Time-Slot Meeting Scheduler\ndiv().row().gap(20.0).children([Calendar::new(2026, 12).selected_day(Some(day)).build(arena, theme), slots_panel]).build(arena)",
    "// footer-01: Multi-Column Responsive SaaS Application Footer\nLayoutGrid::responsive(avail_w, 200.0, 4, [brand_col, docs_col, engine_col, ecosystem_col]).build(arena, theme)",
];

impl DocsApp {
    /// Handles all interactive actions originating from `/blocks`.
    pub(crate) fn handle_blocks_actions(&mut self, action_id: ActionId) -> bool {
        let b = &mut self.blocks;
        match action_id {
            id if (ACT_BLOCKS_CAT_BASE..ACT_BLOCKS_CAT_BASE + 6).contains(&id) => {
                b.active_category = (id - ACT_BLOCKS_CAT_BASE) as usize;
                b.copied_block = None;
            }
            id if (ACT_BLOCKS_CODE_BASE..ACT_BLOCKS_CODE_BASE + 9).contains(&id) => {
                let idx = (id - ACT_BLOCKS_CODE_BASE) as usize;
                b.show_code[idx] = !b.show_code[idx];
            }
            id if (ACT_BLOCKS_VIEWPORT_BASE..ACT_BLOCKS_VIEWPORT_BASE + 27).contains(&id) => {
                let offset = (id - ACT_BLOCKS_VIEWPORT_BASE) as usize;
                let block_idx = offset / 3;
                let mode = (offset % 3) as u8;
                if block_idx < b.viewport_mode.len() {
                    b.viewport_mode[block_idx] = mode;
                    b.show_code[block_idx] = false;
                }
            }
            id if (ACT_BLOCKS_COPY_BASE..ACT_BLOCKS_COPY_BASE + 9).contains(&id) => {
                let idx = (id - ACT_BLOCKS_COPY_BASE) as usize;
                b.copied_block = Some(idx);
                if let Some(snippet) = BLOCK_SNIPPETS.get(idx) {
                    copy_to_clipboard(snippet);
                }
            }
            id if (ACT_BLOCKS_DASH_NAV_BASE..ACT_BLOCKS_DASH_NAV_BASE + 7).contains(&id) => {
                b.dash_nav = (id - ACT_BLOCKS_DASH_NAV_BASE) as usize;
            }
            ACT_BLOCKS_DASH_COLLAPSE => {
                b.dash_sidebar_collapsed = !b.dash_sidebar_collapsed;
            }
            id if (ACT_BLOCKS_DASH_RANGE_BASE..ACT_BLOCKS_DASH_RANGE_BASE + 3).contains(&id) => {
                b.dash_range = (id - ACT_BLOCKS_DASH_RANGE_BASE) as usize;
            }
            id if (ACT_BLOCKS_DASH_FILTER_BASE..ACT_BLOCKS_DASH_FILTER_BASE + 3).contains(&id) => {
                b.dash_status_filter = (id - ACT_BLOCKS_DASH_FILTER_BASE) as usize;
            }
            ACT_BLOCKS_DASH_QUICK_CREATE => {
                b.dash_quick_created = b.dash_quick_created.saturating_add(1);
            }
            ACT_BLOCKS_S07_COLLAPSE => {
                b.side07_collapsed = !b.side07_collapsed;
            }
            ACT_BLOCKS_S07_TOGGLE_PLAYGROUND => {
                b.side07_playground_open = !b.side07_playground_open;
            }
            id if (ACT_BLOCKS_S07_ITEM_BASE..ACT_BLOCKS_S07_ITEM_BASE + 8).contains(&id) => {
                b.side07_active_item = (id - ACT_BLOCKS_S07_ITEM_BASE) as usize;
            }
            id if (ACT_BLOCKS_AUTH_MODE_BASE..ACT_BLOCKS_AUTH_MODE_BASE + 3).contains(&id) => {
                b.auth_mode = (id - ACT_BLOCKS_AUTH_MODE_BASE) as usize;
                b.auth_submitted = None;
            }
            ACT_BLOCKS_AUTH_REMEMBER => {
                b.auth_remember = !b.auth_remember;
            }
            ACT_BLOCKS_AUTH_SHOW_PW => {
                b.auth_show_pw = !b.auth_show_pw;
            }
            ACT_BLOCKS_AUTH_SUBMIT => {
                b.auth_submitted = Some(match b.auth_mode {
                    1 => "Account provisioned — verification email dispatched to ada@eay.core.",
                    2 => "2FA code 482-910 verified. Hardware session active for 30 days.",
                    _ => "Signed in as ada@eay.core via WebGPU Hardware Session.",
                });
            }
            ACT_BLOCKS_AUTH_OAUTH => {
                b.auth_submitted = Some("Connected with GitHub OAuth (@eay-core).");
            }
            id if (ACT_BLOCKS_SET_TAB_BASE..ACT_BLOCKS_SET_TAB_BASE + 4).contains(&id) => {
                b.settings_tab = (id - ACT_BLOCKS_SET_TAB_BASE) as usize;
            }
            ACT_BLOCKS_SET_VSYNC => {
                b.settings_vsync = !b.settings_vsync;
            }
            id if (ACT_BLOCKS_SET_BACKEND_BASE..ACT_BLOCKS_SET_BACKEND_BASE + 3).contains(&id) => {
                b.settings_backend = (id - ACT_BLOCKS_SET_BACKEND_BASE) as usize;
            }
            ACT_BLOCKS_SET_VIM => {
                b.settings_vim_mode = !b.settings_vim_mode;
            }
            id if (ACT_BLOCKS_SET_ALERT_BASE..ACT_BLOCKS_SET_ALERT_BASE + 3).contains(&id) => {
                let idx = (id - ACT_BLOCKS_SET_ALERT_BASE) as usize;
                b.settings_alerts[idx] = !b.settings_alerts[idx];
            }
            ACT_BLOCKS_SET_SAVE => {
                b.settings_saved_count = b.settings_saved_count.saturating_add(1);
            }
            id if (ACT_BLOCKS_CHAT_THREAD_BASE..ACT_BLOCKS_CHAT_THREAD_BASE + 3).contains(&id) => {
                b.chat_thread = (id - ACT_BLOCKS_CHAT_THREAD_BASE) as usize;
            }
            ACT_BLOCKS_CHAT_ATTACH => {
                b.chat_has_attachment = !b.chat_has_attachment;
            }
            id if (ACT_BLOCKS_CHAT_PROMPT_BASE..ACT_BLOCKS_CHAT_PROMPT_BASE + 3).contains(&id) => {
                let p_idx = (id - ACT_BLOCKS_CHAT_PROMPT_BASE) as usize;
                let (q, a) = CHAT_QUICK_PROMPTS[p_idx];
                if b.chat_replies.len() >= 6 {
                    b.chat_replies.remove(0);
                }
                b.chat_replies.push((b.chat_thread, q, a));
            }
            ACT_BLOCKS_CHAT_NEW => {
                let active = b.chat_thread;
                b.chat_replies.retain(|(t, _, _)| *t != active);
                b.chat_has_attachment = true;
            }
            id if (ACT_BLOCKS_KANBAN_LEFT_BASE..ACT_BLOCKS_KANBAN_LEFT_BASE + 16).contains(&id) => {
                let idx = (id - ACT_BLOCKS_KANBAN_LEFT_BASE) as usize;
                if let Some(task) = b.kanban_tasks.get_mut(idx)
                    && task.col > 0
                {
                    task.col -= 1;
                    task.progress = match task.col {
                        0 => 0.25,
                        1 => 0.65,
                        _ => 1.0,
                    };
                }
            }
            id if (ACT_BLOCKS_KANBAN_RIGHT_BASE..ACT_BLOCKS_KANBAN_RIGHT_BASE + 16)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_KANBAN_RIGHT_BASE) as usize;
                if let Some(task) = b.kanban_tasks.get_mut(idx)
                    && task.col < 2
                {
                    task.col += 1;
                    task.progress = match task.col {
                        0 => 0.25,
                        1 => 0.65,
                        _ => 1.0,
                    };
                }
            }
            ACT_BLOCKS_KANBAN_ADD => {
                if b.kanban_tasks.len() < 12 {
                    let (title, tag, assignee) =
                        EXTRA_KANBAN_SEEDS[b.kanban_next_seed % EXTRA_KANBAN_SEEDS.len()];
                    b.kanban_next_seed += 1;
                    b.kanban_tasks.push(KanbanTask {
                        title,
                        tag,
                        assignee,
                        col: 0,
                        progress: 0.15,
                    });
                }
            }
            ACT_BLOCKS_PRICING_BILLING => {
                b.pricing_annual = !b.pricing_annual;
            }
            id if (ACT_BLOCKS_PRICING_TIER_BASE..ACT_BLOCKS_PRICING_TIER_BASE + 3)
                .contains(&id) =>
            {
                b.pricing_selected_tier = (id - ACT_BLOCKS_PRICING_TIER_BASE) as usize;
            }
            ACT_BLOCKS_BOOK_PREV_MONTH => {
                if b.booking_month <= 1 {
                    b.booking_month = 12;
                    b.booking_year -= 1;
                } else {
                    b.booking_month -= 1;
                }
                b.booking_confirmed = false;
            }
            ACT_BLOCKS_BOOK_NEXT_MONTH => {
                if b.booking_month >= 12 {
                    b.booking_month = 1;
                    b.booking_year += 1;
                } else {
                    b.booking_month += 1;
                }
                b.booking_confirmed = false;
            }
            id if (ACT_BLOCKS_BOOK_DAY_BASE..ACT_BLOCKS_BOOK_DAY_BASE + 31).contains(&id) => {
                b.booking_day = (id - ACT_BLOCKS_BOOK_DAY_BASE + 1).clamp(1, 31) as u32;
                b.booking_confirmed = false;
            }
            id if (ACT_BLOCKS_BOOK_SLOT_BASE..ACT_BLOCKS_BOOK_SLOT_BASE + 5).contains(&id) => {
                b.booking_slot = (id - ACT_BLOCKS_BOOK_SLOT_BASE) as usize;
                b.booking_confirmed = false;
            }
            ACT_BLOCKS_BOOK_CONFIRM => {
                b.booking_confirmed = !b.booking_confirmed;
            }
            _ => return false,
        }
        true
    }
}
