//! Continuation of `media_preview_state.rs` (split to stay under 600 lines).

use super::*;

impl Default for MediaPreviewDemoState {
    fn default() -> Self {
        Self {
            audio_playing: false,
            audio_compact_playing: false,
            audio_pos: 62.0,
            audio_vol: 0.78,
            audio_muted: false,
            audio_speed: 1.0,
            video_playing: false,
            video_pos: 68.0,
            video_muted: false,
            video_speed: 1.0,
            video_cc: true,
            video_pip: false,
            video_fs: false,
            compare_split: 0.52,
            compare_vertical: false,
            file_tab: 0,
            file_status: "Auto-detected via filename extension",
            csv_sort: Some(CsvSort {
                column: 2,
                direction: SortDirection::Asc,
            }),
            csv_selected_row: Some(0),
            csv_use_semicolon: false,
            csv_filter: String::new(),
            json_collapsed: HashSet::new(),
            json_selected_path: Some("$.renderer.backend".to_string()),
            json_filter: String::new(),
            json_copied: false,
            json_path_copied: false,
            json_search_focused: false,
            doc_page: 0,
            doc_zoom: 1.0,
            doc_rotation: 0,
            doc_thumbs: true,
            term_lines: default_terminal_lines(),
            term_input: String::new(),
            term_focused: false,
            term_history: vec!["status".to_string(), "cargo check".to_string()],
            term_hist_idx: None,
            qr_preset: 0,
            qr_rounded: false,
            qr_copied: false,
            crop_aspect: CropAspect::Ratio16x9,
            crop_zoom: 1.0,
            crop_rot: 0,
            crop_cx: 0.5,
            crop_cy: 0.5,
            crop_grid: true,
            crop_applied: false,
        }
    }
}
