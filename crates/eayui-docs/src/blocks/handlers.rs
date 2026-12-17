use super::mobile_views::ONBOARD_SUGGESTIONS;
use super::state::*;
use crate::{DocsApp, copy_to_clipboard};
use eayui_components::add_unique_tag;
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

impl DocsApp {
    /// Handles all interactive actions originating from `/blocks`.
    pub(crate) fn handle_blocks_actions(&mut self, action_id: ActionId) -> bool {
        let b = &mut self.blocks;
        match action_id {
            id if (ACT_BLOCKS_CAT_BASE..ACT_BLOCKS_CAT_BASE + 11).contains(&id) => {
                b.active_category = (id - ACT_BLOCKS_CAT_BASE) as usize;
                b.copied_block = None;
            }
            id if (ACT_BLOCKS_CODE_BASE..ACT_BLOCKS_CODE_BASE + BLOCK_COUNT as u64)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_CODE_BASE) as usize;
                b.show_code[idx] = !b.show_code[idx];
            }
            id if (ACT_BLOCKS_VIEWPORT_BASE
                ..ACT_BLOCKS_VIEWPORT_BASE + (BLOCK_COUNT * 3) as u64)
                .contains(&id) =>
            {
                let offset = (id - ACT_BLOCKS_VIEWPORT_BASE) as usize;
                let block_idx = offset / 3;
                let mode = (offset % 3) as u8;
                if block_idx < b.viewport_mode.len() {
                    b.viewport_mode[block_idx] = mode;
                    b.show_code[block_idx] = false;
                }
            }
            id if (ACT_BLOCKS_COPY_BASE..ACT_BLOCKS_COPY_BASE + BLOCK_COUNT as u64)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_COPY_BASE) as usize;
                b.copied_block = Some(idx);
                let snippet = super::snippets::block_snippet(idx, self.code_syntax);
                copy_to_clipboard(snippet);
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
            ACT_BLOCKS_AUTH_GEN_PW => {
                b.auth_pw = eayui_components::generate_strong_password(
                    0xE470 ^ (b.settings_saved_count as u64) ^ (b.auth_pw.len() as u64),
                );
                b.auth_show_pw = true;
            }
            ACT_BLOCKS_AUTH_PHONE_COUNTRY => {
                b.auth_phone_country = (b.auth_phone_country + 1) % 5;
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
            id if (ACT_BLOCKS_SET_ACCENT_BASE..ACT_BLOCKS_SET_ACCENT_BASE + 4).contains(&id) => {
                b.settings_accent_idx = (id - ACT_BLOCKS_SET_ACCENT_BASE) as usize;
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
            id if (ACT_BLOCKS_MEDIA_FILTER_BASE..ACT_BLOCKS_MEDIA_FILTER_BASE + 4)
                .contains(&id) =>
            {
                b.media_filter = (id - ACT_BLOCKS_MEDIA_FILTER_BASE) as usize;
            }
            id if (ACT_BLOCKS_MEDIA_LIKE_BASE..ACT_BLOCKS_MEDIA_LIKE_BASE + 6).contains(&id) => {
                let idx = (id - ACT_BLOCKS_MEDIA_LIKE_BASE) as usize;
                b.media_saved[idx] = !b.media_saved[idx];
            }
            id if (ACT_BLOCKS_INBOX_TAB_BASE..ACT_BLOCKS_INBOX_TAB_BASE + 4).contains(&id) => {
                b.inbox_tab = (id - ACT_BLOCKS_INBOX_TAB_BASE) as usize;
            }
            ACT_BLOCKS_INBOX_REFRESH => {
                b.inbox_refresh_stage = (b.inbox_refresh_stage + 1) % 3;
            }
            id if (ACT_BLOCKS_INBOX_ARCHIVE_BASE..ACT_BLOCKS_INBOX_ARCHIVE_BASE + 4)
                .contains(&id) =>
            {
                b.inbox_status[(id - ACT_BLOCKS_INBOX_ARCHIVE_BASE) as usize] = 1;
            }
            id if (ACT_BLOCKS_INBOX_DELETE_BASE..ACT_BLOCKS_INBOX_DELETE_BASE + 4)
                .contains(&id) =>
            {
                b.inbox_status[(id - ACT_BLOCKS_INBOX_DELETE_BASE) as usize] = 2;
            }
            ACT_BLOCKS_INBOX_RESET => {
                b.inbox_status = [0, 0, 0, 0];
                b.inbox_tab = 0;
            }
            ACT_BLOCKS_ONBOARD_PREV => {
                b.onboard_step = b.onboard_step.saturating_sub(1);
            }
            ACT_BLOCKS_ONBOARD_NEXT => {
                b.onboard_step = (b.onboard_step + 1).min(2);
            }
            id if (ACT_BLOCKS_ONBOARD_DOT_BASE..ACT_BLOCKS_ONBOARD_DOT_BASE + 3).contains(&id) => {
                b.onboard_step = (id - ACT_BLOCKS_ONBOARD_DOT_BASE) as usize;
                b.onboard_fab_open = false;
            }
            id if (ACT_BLOCKS_ONBOARD_TAG_RM_BASE..ACT_BLOCKS_ONBOARD_TAG_RM_BASE + 8)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_ONBOARD_TAG_RM_BASE) as usize;
                if idx < b.onboard_tags.len() {
                    b.onboard_tags.remove(idx);
                }
            }
            id if (ACT_BLOCKS_ONBOARD_TAG_SUG_BASE..ACT_BLOCKS_ONBOARD_TAG_SUG_BASE + 4)
                .contains(&id) =>
            {
                let idx = (id - ACT_BLOCKS_ONBOARD_TAG_SUG_BASE) as usize;
                if let Some(&tag) = ONBOARD_SUGGESTIONS.get(idx) {
                    let _ = add_unique_tag(&mut b.onboard_tags, tag, 6);
                }
            }
            ACT_BLOCKS_ONBOARD_FAB => {
                b.onboard_fab_open = !b.onboard_fab_open;
            }
            id if (ACT_BLOCKS_PRIO_RAIL_BASE..ACT_BLOCKS_PRIO_RAIL_BASE + 3).contains(&id) => {
                b.prio_rail_sel = (id - ACT_BLOCKS_PRIO_RAIL_BASE) as usize;
            }
            ACT_BLOCKS_PRIO_RAIL_EXT => {
                b.prio_rail_ext = !b.prio_rail_ext;
            }
            id if (ACT_BLOCKS_PRIO_UP_BASE..ACT_BLOCKS_PRIO_UP_BASE + 4).contains(&id) => {
                let vis = (id - ACT_BLOCKS_PRIO_UP_BASE) as usize;
                if vis > 0 && vis < b.prio_order.len() {
                    b.prio_order.swap(vis, vis - 1);
                }
            }
            id if (ACT_BLOCKS_PRIO_DOWN_BASE..ACT_BLOCKS_PRIO_DOWN_BASE + 4).contains(&id) => {
                let vis = (id - ACT_BLOCKS_PRIO_DOWN_BASE) as usize;
                if vis + 1 < b.prio_order.len() {
                    b.prio_order.swap(vis, vis + 1);
                }
            }
            id if (ACT_BLOCKS_PRIO_EXP_BASE..ACT_BLOCKS_PRIO_EXP_BASE + 4).contains(&id) => {
                let idx = (id - ACT_BLOCKS_PRIO_EXP_BASE) as usize;
                b.prio_expanded[idx] = !b.prio_expanded[idx];
            }
            id if (ACT_BLOCKS_IDE_TAB_BASE..ACT_BLOCKS_IDE_TAB_BASE + 3).contains(&id) => {
                b.ide_tab = (id - ACT_BLOCKS_IDE_TAB_BASE) as usize;
                b.ide_copied = false;
            }
            ACT_BLOCKS_IDE_RUN => {
                b.ide_runs = b.ide_runs.saturating_add(1);
            }
            ACT_BLOCKS_IDE_COPY => {
                b.ide_copied = true;
                copy_to_clipboard(r#"{"status":200,"engine":"eayui","fps":120}"#);
            }
            id if (ACT_BLOCKS_WF_NODE_BASE..ACT_BLOCKS_WF_NODE_BASE + 4).contains(&id) => {
                b.wf_selected_node = (id - ACT_BLOCKS_WF_NODE_BASE) as usize;
            }
            ACT_BLOCKS_WF_TRACE_TOGGLE => {
                b.wf_trace_open = !b.wf_trace_open;
            }
            ACT_BLOCKS_WF_ZOOM_OUT => {
                b.wf_zoom = (b.wf_zoom - 0.15).clamp(0.7, 1.4);
            }
            ACT_BLOCKS_WF_ZOOM_IN => {
                b.wf_zoom = (b.wf_zoom + 0.15).clamp(0.7, 1.4);
            }
            ACT_BLOCKS_STUDIO_PLAY => {
                b.studio_playing = !b.studio_playing;
            }
            id if (ACT_BLOCKS_STUDIO_SPLIT_BASE..ACT_BLOCKS_STUDIO_SPLIT_BASE + 3)
                .contains(&id) =>
            {
                const SPLITS: [f32; 3] = [0.25, 0.5, 0.75];
                b.studio_split = SPLITS[(id - ACT_BLOCKS_STUDIO_SPLIT_BASE) as usize];
            }
            id if (ACT_BLOCKS_STUDIO_ASPECT_BASE..ACT_BLOCKS_STUDIO_ASPECT_BASE + 3)
                .contains(&id) =>
            {
                b.studio_aspect = (id - ACT_BLOCKS_STUDIO_ASPECT_BASE) as usize;
            }
            id if (ACT_BLOCKS_CHK_CCY_BASE..ACT_BLOCKS_CHK_CCY_BASE + 4).contains(&id) => {
                b.chk_ccy_idx = (id - ACT_BLOCKS_CHK_CCY_BASE) as usize;
                b.chk_submitted = false;
            }
            id if (ACT_BLOCKS_CHK_QUICK_BASE..ACT_BLOCKS_CHK_QUICK_BASE + 3).contains(&id) => {
                const AMTS: [&str; 3] = ["49.00", "199.00", "999.00"];
                b.chk_amount = AMTS[(id - ACT_BLOCKS_CHK_QUICK_BASE) as usize].to_string();
                b.chk_submitted = false;
            }
            ACT_BLOCKS_CHK_SIGN_SAMPLE => {
                b.chk_signed = true;
            }
            ACT_BLOCKS_CHK_SIGN_CLEAR => {
                b.chk_signed = false;
                b.chk_submitted = false;
            }
            ACT_BLOCKS_CHK_SUBMIT => {
                b.chk_submitted = b.chk_signed;
            }
            id if (ACT_BLOCKS_OPS_VIEW_BASE..ACT_BLOCKS_OPS_VIEW_BASE + 3).contains(&id) => {
                b.ops_view = (id - ACT_BLOCKS_OPS_VIEW_BASE) as usize;
            }
            id if (ACT_BLOCKS_OPS_CELL_BASE..ACT_BLOCKS_OPS_CELL_BASE + 16).contains(&id) => {
                let flat = (id - ACT_BLOCKS_OPS_CELL_BASE) as usize;
                b.ops_cell_row = flat / 4;
                b.ops_cell_col = flat % 4;
            }
            id if (ACT_BLOCKS_OPS_GANTT_SEL_BASE..ACT_BLOCKS_OPS_GANTT_SEL_BASE + 5)
                .contains(&id) =>
            {
                b.ops_gantt_sel = (id - ACT_BLOCKS_OPS_GANTT_SEL_BASE) as usize;
            }
            ACT_BLOCKS_OPS_GANTT_ADVANCE => {
                let idx = b.ops_gantt_sel.min(4);
                let next = b.ops_gantt_progress[idx] + 0.15;
                b.ops_gantt_progress[idx] = if next > 1.05 { 0.15 } else { next.min(1.0) };
            }
            _ => return false,
        }
        true
    }
}
