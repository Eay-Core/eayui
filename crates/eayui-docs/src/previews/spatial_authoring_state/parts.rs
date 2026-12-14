//! Continuation of `spatial_authoring_state.rs` (split to stay under 600 lines).

use super::*;

impl DocsApp {
    /// Handles click actions for all 10 Spatial Tools & Authoring Inputs components.
    pub(crate) fn handle_spatial_authoring_action(&mut self, action_id: ActionId) -> bool {
        let sa = &mut self.preview.spatial_authoring;
        match action_id {
            id if (ACT_SA_FLOW_NODE_BASE..ACT_SA_FLOW_NODE_BASE + 16).contains(&id) => {
                let idx = (id - ACT_SA_FLOW_NODE_BASE) as usize;
                if idx < sa.flow_nodes.len() {
                    sa.flow_selected = Some(idx);
                }
            }
            ACT_SA_FLOW_ZOOM_OUT => sa.flow_zoom = (sa.flow_zoom - 0.1).clamp(0.7, 1.3),
            ACT_SA_FLOW_ZOOM_IN => sa.flow_zoom = (sa.flow_zoom + 0.1).clamp(0.7, 1.3),
            ACT_SA_FLOW_ADD => {
                if sa.flow_nodes.len() < 8 {
                    let n = sa.flow_nodes.len() + 1;
                    sa.flow_nodes.push(DemoFlowNode {
                        id: format!("n-{n}"),
                        title: format!("Stage {n}"),
                        subtitle: "Custom GPU step".into(),
                        kind: "Worker".into(),
                        x: 80.0 + ((n as f32) * 52.0) % 420.0,
                        y: 40.0 + ((n as f32) * 64.0) % 200.0,
                        tone_idx: (n % 5) as u8,
                        inputs: 1,
                        outputs: 1,
                    });
                    sa.flow_selected = Some(sa.flow_nodes.len() - 1);
                }
            }
            ACT_SA_FLOW_RESET => {
                sa.flow_nodes = default_flow_nodes();
                sa.flow_selected = Some(1);
                sa.flow_zoom = 1.0;
            }
            id if (ACT_SA_GANTT_SELECT_BASE..ACT_SA_GANTT_SELECT_BASE + 12).contains(&id) => {
                sa.gantt_selected = Some(((id - ACT_SA_GANTT_SELECT_BASE) as usize).min(5));
            }
            id if (ACT_SA_GANTT_ZOOM_BASE..ACT_SA_GANTT_ZOOM_BASE + 3).contains(&id) => {
                sa.gantt_zoom = match id - ACT_SA_GANTT_ZOOM_BASE {
                    0 => GanttZoom::Sprint,
                    2 => GanttZoom::Detailed,
                    _ => GanttZoom::Days,
                };
            }
            ACT_SA_GANTT_ADVANCE => {
                if let Some(idx) = sa.gantt_selected
                    && let Some(p) = sa.gantt_progress.get_mut(idx)
                {
                    *p = if *p >= 0.99 { 0.1 } else { (*p + 0.1).min(1.0) };
                }
            }
            id if (ACT_SA_SHEET_CELL_BASE..ACT_SA_SHEET_CELL_BASE + 48).contains(&id) => {
                let flat = (id - ACT_SA_SHEET_CELL_BASE) as usize;
                let cols = sa.sheet_rows.first().map_or(5, Vec::len).max(1);
                let r = flat / cols;
                let c = flat % cols;
                if r < sa.sheet_rows.len() && c < cols {
                    sa.sheet_row = r;
                    sa.sheet_col = c;
                    sa.active_slot = Some(SLOT_SPREADSHEET);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_SPREADSHEET));
                }
            }
            ACT_SA_SHEET_FX_FOCUS => {
                sa.active_slot = Some(SLOT_SPREADSHEET);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_SPREADSHEET));
            }
            id if (ACT_SA_SHEET_PRESET_BASE..ACT_SA_SHEET_PRESET_BASE + 3).contains(&id) => {
                let which = id - ACT_SA_SHEET_PRESET_BASE;
                if which == 2 {
                    sa.sheet_rows = default_sheet_rows();
                } else if let Some(cell) = sa
                    .sheet_rows
                    .get_mut(sa.sheet_row)
                    .and_then(|r| r.get_mut(sa.sheet_col))
                {
                    *cell = if which == 0 {
                        "=SUM(D2:D5)".into()
                    } else {
                        "=AVG(C2:C5)".into()
                    };
                }
            }
            id if (ACT_SA_SIG_COLOR_BASE..ACT_SA_SIG_COLOR_BASE + 4).contains(&id) => {
                sa.sig_color = (id - ACT_SA_SIG_COLOR_BASE) as usize;
            }
            id if (ACT_SA_SIG_WIDTH_BASE..ACT_SA_SIG_WIDTH_BASE + 3).contains(&id) => {
                sa.sig_width = match id - ACT_SA_SIG_WIDTH_BASE {
                    0 => 1.8,
                    2 => 4.4,
                    _ => 2.8,
                };
            }
            ACT_SA_SIG_UNDO => {
                sa.sig_strokes.pop();
            }
            ACT_SA_SIG_CLEAR => sa.sig_strokes.clear(),
            ACT_SA_SIG_SAMPLE => sa.sig_strokes = sample_signature_strokes(),
            id if (ACT_SA_RICH_BLK_BASE..ACT_SA_RICH_BLK_BASE + 20).contains(&id) => {
                let idx = (id - ACT_SA_RICH_BLK_BASE) as usize;
                if idx < sa.rich_blocks.len() {
                    sa.rich_active = idx;
                    sa.active_slot = Some(SLOT_RICH_TEXT);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_RICH_TEXT));
                }
            }
            id if (ACT_SA_RICH_CHK_BASE..ACT_SA_RICH_CHK_BASE + 20).contains(&id) => {
                let idx = (id - ACT_SA_RICH_CHK_BASE) as usize;
                if let Some(blk) = sa.rich_blocks.get_mut(idx) {
                    blk.checked = !blk.checked;
                }
            }
            id if (ACT_SA_RICH_FMT_BASE..ACT_SA_RICH_FMT_BASE + 7).contains(&id) => {
                let kind = match id - ACT_SA_RICH_FMT_BASE {
                    0 => RichBlockKind::Heading1,
                    1 => RichBlockKind::Heading2,
                    3 => RichBlockKind::Quote,
                    4 => RichBlockKind::Bullet,
                    5 => RichBlockKind::Checklist,
                    6 => RichBlockKind::Code,
                    _ => RichBlockKind::Paragraph,
                };
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.kind = kind;
                }
                sa.rich_slash_open = false;
            }
            ACT_SA_RICH_BOLD => {
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.bold = !blk.bold;
                }
            }
            ACT_SA_RICH_ADD => {
                if sa.rich_blocks.len() < 12 {
                    sa.rich_blocks
                        .push(RichBlock::new(RichBlockKind::Paragraph, ""));
                    sa.rich_active = sa.rich_blocks.len() - 1;
                    sa.active_slot = Some(SLOT_RICH_TEXT);
                    self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_RICH_TEXT));
                }
            }
            ACT_SA_RICH_SLASH => sa.rich_slash_open = !sa.rich_slash_open,
            ACT_SA_PW_FOCUS => {
                sa.active_slot = Some(SLOT_PASSWORD);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_PASSWORD));
            }
            ACT_SA_PW_REVEAL => sa.pw_revealed = !sa.pw_revealed,
            ACT_SA_PW_GEN => {
                sa.pw_seed = sa.pw_seed.wrapping_add(13);
                sa.pw_value = generate_strong_password(sa.pw_seed);
                sa.pw_revealed = true;
            }
            ACT_SA_PHONE_FOCUS => {
                sa.phone_dropdown = false;
                sa.active_slot = Some(SLOT_PHONE);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_PHONE));
            }
            ACT_SA_PHONE_DROPDOWN => sa.phone_dropdown = !sa.phone_dropdown,
            id if (ACT_SA_PHONE_COUNTRY_BASE..ACT_SA_PHONE_COUNTRY_BASE + 10).contains(&id) => {
                sa.phone_country =
                    ((id - ACT_SA_PHONE_COUNTRY_BASE) as usize) % PHONE_COUNTRIES.len();
                sa.phone_dropdown = false;
            }
            ACT_SA_PHONE_CLEAR => sa.phone_digits.clear(),
            ACT_SA_CURR_FOCUS => {
                sa.active_slot = Some(SLOT_CURRENCY);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_CURRENCY));
            }
            id if (ACT_SA_CURR_CODE_BASE..ACT_SA_CURR_CODE_BASE + 6).contains(&id) => {
                sa.curr_idx = ((id - ACT_SA_CURR_CODE_BASE) as usize) % CURRENCIES.len();
            }
            id if (ACT_SA_CURR_QUICK_BASE..ACT_SA_CURR_QUICK_BASE + 4).contains(&id) => {
                let cur: f64 = sa.curr_amount.parse().unwrap_or(0.0);
                let next = match id - ACT_SA_CURR_QUICK_BASE {
                    0 => cur + 100.0,
                    1 => cur + 1000.0,
                    2 => (cur * 2.0).min(999_999_999.0),
                    _ => 0.0,
                };
                sa.curr_amount = if next <= 0.0 {
                    String::new()
                } else {
                    format!("{:.0}", next)
                };
            }
            ACT_SA_MENTION_FOCUS => {
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_AT => {
                if !sa.mention_value.is_empty() && !sa.mention_value.ends_with(' ') {
                    sa.mention_value.push(' ');
                }
                sa.mention_value.push('@');
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_HASH => {
                if !sa.mention_value.is_empty() && !sa.mention_value.ends_with(' ') {
                    sa.mention_value.push(' ');
                }
                sa.mention_value.push('#');
                sa.active_slot = Some(SLOT_MENTION);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_MENTION));
            }
            ACT_SA_MENTION_CLEAR => sa.mention_value.clear(),
            id if (ACT_SA_MENTION_PICK_BASE..ACT_SA_MENTION_PICK_BASE + 10).contains(&id) => {
                let idx = (id - ACT_SA_MENTION_PICK_BASE) as usize;
                let handles = [
                    "@nadia",
                    "@rafi",
                    "@siti",
                    "@alex",
                    "#design-systems",
                    "#gpu-core",
                    "#releases",
                ];
                if let Some(tok) = handles.get(idx) {
                    if let Some(pos) = sa.mention_value.rfind(['@', '#']) {
                        sa.mention_value.truncate(pos);
                    }
                    sa.mention_value.push_str(tok);
                    sa.mention_value.push(' ');
                }
            }
            ACT_SA_EMOJI_SEARCH => {
                sa.active_slot = Some(SLOT_EMOJI_SEARCH);
                self.focused_field = Some(FocusedField::SpatialAuthoring(SLOT_EMOJI_SEARCH));
            }
            id if (ACT_SA_EMOJI_CAT_BASE..ACT_SA_EMOJI_CAT_BASE + 6).contains(&id) => {
                sa.emoji_cat = match id - ACT_SA_EMOJI_CAT_BASE {
                    1 => EmojiCategory::Reactions,
                    2 => EmojiCategory::Status,
                    3 => EmojiCategory::Symbols,
                    4 => EmojiCategory::Arrows,
                    5 => EmojiCategory::Shapes,
                    _ => EmojiCategory::All,
                };
            }
            id if (ACT_SA_EMOJI_TONE_BASE..ACT_SA_EMOJI_TONE_BASE + 5).contains(&id) => {
                sa.emoji_tone = match id - ACT_SA_EMOJI_TONE_BASE {
                    1 => EmojiTone::Warm,
                    2 => EmojiTone::Ocean,
                    3 => EmojiTone::Emerald,
                    4 => EmojiTone::Rose,
                    _ => EmojiTone::Vibrant,
                };
            }
            id if (ACT_SA_EMOJI_PICK_BASE..ACT_SA_EMOJI_PICK_BASE + 40).contains(&id) => {
                let idx = (id - ACT_SA_EMOJI_PICK_BASE) as usize;
                if idx < EMOJI_CATALOG.len() {
                    sa.emoji_selected = Some(idx);
                    sa.emoji_recent.retain(|&r| r != idx);
                    sa.emoji_recent.insert(0, idx);
                    sa.emoji_recent.truncate(6);
                }
            }
            _ => return false,
        }
        true
    }

    /// Handles continuous drag interactions for `FlowEditor` and `SignaturePad`.
    pub(crate) fn handle_spatial_authoring_drag(
        &mut self,
        action_id: ActionId,
        rx: f32,
        ry: f32,
    ) -> bool {
        let sa = &mut self.preview.spatial_authoring;
        match action_id {
            ACT_SA_FLOW_DRAG => {
                let z = sa.flow_zoom.clamp(0.6, 1.5);
                let cx = (rx * 680.0) / z;
                let cy = (ry * 340.0) / z;
                let idx = sa.flow_selected.unwrap_or(0);
                if let Some(node) = sa.flow_nodes.get_mut(idx) {
                    node.x = (cx - 83.0).clamp(8.0, 500.0);
                    node.y = (cy - 38.0).clamp(8.0, 250.0);
                }
                true
            }
            ACT_SA_SIG_DRAG => {
                let pt = (rx.clamp(0.01, 0.99), ry.clamp(0.02, 0.98));
                if !sa.sig_drawing {
                    sa.sig_drawing = true;
                    sa.sig_strokes.push(SignatureStroke {
                        points: vec![pt],
                        color_idx: sa.sig_color,
                        width: sa.sig_width,
                    });
                } else if let Some(last) = sa.sig_strokes.last_mut() {
                    let push = last
                        .points
                        .last()
                        .is_none_or(|&(px, py)| (px - pt.0).hypot(py - pt.1) > 0.008);
                    if push && last.points.len() < 240 {
                        last.points.push(pt);
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Ends freehand stroke capture for `SignaturePad`.
    pub(crate) fn handle_spatial_authoring_drag_end(&mut self, action_id: ActionId) -> bool {
        if action_id == ACT_SA_SIG_DRAG {
            self.preview.spatial_authoring.sig_drawing = false;
            return true;
        }
        false
    }

    /// Handles text input for the focused spatial/authoring widget slot.
    pub(crate) fn handle_spatial_authoring_text(&mut self, slot: u8, text_str: &str) {
        let sa = &mut self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => {
                if let Some(cell) = sa
                    .sheet_rows
                    .get_mut(sa.sheet_row)
                    .and_then(|r| r.get_mut(sa.sheet_col))
                {
                    cell.push_str(text_str);
                }
            }
            SLOT_RICH_TEXT => {
                if text_str == "/" {
                    sa.rich_slash_open = true;
                }
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.text.push_str(text_str);
                }
            }
            SLOT_PASSWORD => sa.pw_value.push_str(text_str),
            SLOT_PHONE => {
                for ch in text_str.chars().filter(char::is_ascii_digit) {
                    if sa.phone_digits.len() < 13 {
                        sa.phone_digits.push(ch);
                    }
                }
            }
            SLOT_CURRENCY => {
                for ch in text_str.chars() {
                    if (ch.is_ascii_digit() || (ch == '.' && !sa.curr_amount.contains('.')))
                        && sa.curr_amount.len() < 14
                    {
                        sa.curr_amount.push(ch);
                    }
                }
            }
            SLOT_MENTION => sa.mention_value.push_str(text_str),
            SLOT_EMOJI_SEARCH => sa.emoji_query.push_str(text_str),
            _ => {}
        }
    }

    /// Handles Backspace for the focused spatial/authoring widget slot.
    pub(crate) fn handle_spatial_authoring_backspace(&mut self, slot: u8) {
        let sa = &mut self.preview.spatial_authoring;
        match slot {
            SLOT_SPREADSHEET => {
                if let Some(cell) = sa
                    .sheet_rows
                    .get_mut(sa.sheet_row)
                    .and_then(|r| r.get_mut(sa.sheet_col))
                {
                    cell.pop();
                }
            }
            SLOT_RICH_TEXT => {
                if let Some(blk) = sa.rich_blocks.get_mut(sa.rich_active) {
                    blk.text.pop();
                }
            }
            SLOT_PASSWORD => {
                sa.pw_value.pop();
            }
            SLOT_PHONE => {
                sa.phone_digits.pop();
            }
            SLOT_CURRENCY => {
                sa.curr_amount.pop();
            }
            SLOT_MENTION => {
                sa.mention_value.pop();
            }
            SLOT_EMOJI_SEARCH => {
                sa.emoji_query.pop();
            }
            _ => {}
        }
    }

    /// Handles Enter key for Spreadsheet (moves to next row) & RichTextEditor (creates next block).
    pub(crate) fn handle_spatial_authoring_enter(&mut self, slot: u8) {
        let sa = &mut self.preview.spatial_authoring;
        if slot == SLOT_SPREADSHEET && sa.sheet_row + 1 < sa.sheet_rows.len() {
            sa.sheet_row += 1;
        } else if slot == SLOT_RICH_TEXT && sa.rich_blocks.len() < 12 {
            let insert_at = (sa.rich_active + 1).min(sa.rich_blocks.len());
            sa.rich_blocks
                .insert(insert_at, RichBlock::new(RichBlockKind::Paragraph, ""));
            sa.rich_active = insert_at;
        }
    }
}
