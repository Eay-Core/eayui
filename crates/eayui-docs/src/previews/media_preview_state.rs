//! Interactive demo state, action IDs, drag handlers, and CLI command interpreter
//! for the 10 Media, File Preview, Terminal, QR Code, and Image Cropper doc pages.

use std::collections::HashSet;

use crate::{DocsApp, FocusedField, copy_to_clipboard};
use eayui_components::{
    CropAspect, CsvSort, FilePreviewKind, JsonViewer, SortDirection, TerminalLine, TerminalTone,
};
use eayui_core::{ActionId, EayTheme};

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

// ── Action ID block `13_000..13_199` ─────────────────────────────────────────
pub(crate) const ACT_MP_AUDIO_PLAY: ActionId = 13_001;
pub(crate) const ACT_MP_AUDIO_SEEK: ActionId = 13_002;
pub(crate) const ACT_MP_AUDIO_MUTE: ActionId = 13_003;
pub(crate) const ACT_MP_AUDIO_VOL: ActionId = 13_004;
pub(crate) const ACT_MP_AUDIO_SPEED: ActionId = 13_005;
pub(crate) const ACT_MP_AUDIO_COMPACT_PLAY: ActionId = 13_006;

pub(crate) const ACT_MP_VIDEO_PLAY: ActionId = 13_010;
pub(crate) const ACT_MP_VIDEO_SEEK: ActionId = 13_011;
pub(crate) const ACT_MP_VIDEO_MUTE: ActionId = 13_012;
pub(crate) const ACT_MP_VIDEO_SPEED: ActionId = 13_013;
pub(crate) const ACT_MP_VIDEO_CC: ActionId = 13_014;
pub(crate) const ACT_MP_VIDEO_PIP: ActionId = 13_015;
pub(crate) const ACT_MP_VIDEO_FS: ActionId = 13_016;
pub(crate) const ACT_MP_VIDEO_CHAPTER_BASE: ActionId = 13_020; // +0..3

pub(crate) const ACT_MP_COMPARE_DRAG: ActionId = 13_030;
pub(crate) const ACT_MP_COMPARE_ORIENT: ActionId = 13_031;
pub(crate) const ACT_MP_COMPARE_PRESET_BASE: ActionId = 13_032; // +0..2

pub(crate) const ACT_MP_FILE_TAB_BASE: ActionId = 13_040; // +0..8
pub(crate) const ACT_MP_FILE_COPY: ActionId = 13_050;
pub(crate) const ACT_MP_FILE_DOWNLOAD: ActionId = 13_051;

pub(crate) const ACT_MP_CSV_SORT_BASE: ActionId = 13_060; // +0..7
pub(crate) const ACT_MP_CSV_ROW_BASE: ActionId = 13_070; // +0..19
pub(crate) const ACT_MP_CSV_DELIM: ActionId = 13_090;
pub(crate) const ACT_MP_CSV_COPY: ActionId = 13_091;
pub(crate) const ACT_MP_CSV_FILTER_BASE: ActionId = 13_092; // +0..3

pub(crate) const ACT_MP_JSON_ROW_BASE: ActionId = 13_100; // +0..47
pub(crate) const ACT_MP_JSON_EXPAND: ActionId = 13_150;
pub(crate) const ACT_MP_JSON_COLLAPSE: ActionId = 13_151;
pub(crate) const ACT_MP_JSON_COPY: ActionId = 13_152;
pub(crate) const ACT_MP_JSON_FILTER_BASE: ActionId = 13_153; // +0..2
pub(crate) const ACT_MP_JSON_COPY_PATH: ActionId = 13_156;
pub(crate) const ACT_MP_JSON_SEARCH_FOCUS: ActionId = 13_157;
pub(crate) const ACT_MP_JSON_SEARCH_CLEAR: ActionId = 13_158;

pub(crate) const ACT_MP_DOC_PREV: ActionId = 13_160;
pub(crate) const ACT_MP_DOC_NEXT: ActionId = 13_161;
pub(crate) const ACT_MP_DOC_ZOOM_OUT: ActionId = 13_162;
pub(crate) const ACT_MP_DOC_ZOOM_IN: ActionId = 13_163;
pub(crate) const ACT_MP_DOC_ZOOM_RESET: ActionId = 13_164;
pub(crate) const ACT_MP_DOC_ROTATE: ActionId = 13_165;
pub(crate) const ACT_MP_DOC_THUMBS: ActionId = 13_166;
pub(crate) const ACT_MP_DOC_PAGE_BASE: ActionId = 13_170; // +0..3

pub(crate) const ACT_MP_TERM_FOCUS: ActionId = 13_180;
pub(crate) const ACT_MP_TERM_CLEAR: ActionId = 13_181;
pub(crate) const ACT_MP_TERM_COPY: ActionId = 13_182;
pub(crate) const ACT_MP_TERM_QUICK_BASE: ActionId = 13_184; // +0..4

pub(crate) const ACT_MP_QR_PRESET_BASE: ActionId = 13_190; // +0..3
pub(crate) const ACT_MP_QR_ROUNDED: ActionId = 13_194;
pub(crate) const ACT_MP_QR_COPY: ActionId = 13_195;

pub(crate) const ACT_MP_CROP_DRAG: ActionId = 13_200;
pub(crate) const ACT_MP_CROP_ASPECT_BASE: ActionId = 13_201; // +0..4
pub(crate) const ACT_MP_CROP_ZOOM_OUT: ActionId = 13_206;
pub(crate) const ACT_MP_CROP_ZOOM_IN: ActionId = 13_207;
pub(crate) const ACT_MP_CROP_ROTATE: ActionId = 13_208;
pub(crate) const ACT_MP_CROP_RESET: ActionId = 13_209;
pub(crate) const ACT_MP_CROP_APPLY: ActionId = 13_210;
pub(crate) const ACT_MP_CROP_GRID: ActionId = 13_211;

pub(crate) const SAMPLE_CSV_COMMA: &str = "\
service,region,p99_ms,rps,healthy
gpu-renderer,us-east-1,4.2,18400,true
text-shaper,eu-west-1,6.8,14250,true
layout-taffy,ap-east-1,2.1,26900,true
image-cache,us-west-2,9.4,8120,true
asset-cdn,eu-central-1,18.7,5430,false
wasm-bridge,ap-south-1,3.5,21300,true";

pub(crate) const SAMPLE_CSV_SEMI: &str = "\
service;region;p99_ms;rps;healthy
gpu-renderer;us-east-1;4.2;18400;true
layout-taffy;ap-east-1;2.1;26900;true
wasm-bridge;ap-south-1;3.5;21300;true";

pub(crate) const SAMPLE_JSON: &str = r#"{
  "engine": "eayui",
  "version": "0.74.0",
  "renderer": {
    "backend": "wgpu",
    "zero_dom": true,
    "target_fps": 120
  },
  "widgets": ["AudioPlayer", "VideoPlayer", "CsvViewer", "JsonViewer", "QrCode"],
  "metrics": {
    "draw_calls": 4,
    "memory_mb": 14.8,
    "last_error": null
  }
}"#;

pub(crate) const QR_PRESETS: [(&str, &str); 4] = [
    ("Docs URL", "https://github.com/Eay-Core/eayui"),
    (
        "2FA TOTP",
        "otpauth://totp/eayui:dev@eay.io?secret=JBSWY3DPEHPK3PXP",
    ),
    ("Wi-Fi", "WIFI:T:WPA;S:EayStudio-5G;P:rustgpu2026;;"),
    ("Invoice", "eaypay://inv/2026-0491?amount=49.00&ccy=USD"),
];

pub(crate) const TERM_QUICK_CMDS: [&str; 4] = ["help", "status", "cargo check", "clear"];

/// Owned terminal line persisted inside [`MediaPreviewDemoState`].
#[derive(Debug, Clone)]
pub(crate) struct OwnedTerminalLine {
    pub(crate) prefix: Option<String>,
    pub(crate) text: String,
    pub(crate) tone: TerminalTone,
}

impl OwnedTerminalLine {
    pub(crate) fn as_borrowed(&self) -> TerminalLine<'_> {
        let mut line = TerminalLine::toned(self.text.as_str(), self.tone);
        if let Some(ref p) = self.prefix {
            line = line.prefix(p.as_str());
        }
        line
    }
}

/// Persistent interactive demo state for all 10 new media & preview components.
#[derive(Debug, Clone)]
pub(crate) struct MediaPreviewDemoState {
    // AudioPlayer
    pub(crate) audio_playing: bool,
    pub(crate) audio_compact_playing: bool,
    pub(crate) audio_pos: f32,
    pub(crate) audio_vol: f32,
    pub(crate) audio_muted: bool,
    pub(crate) audio_speed: f32,
    // VideoPlayer
    pub(crate) video_playing: bool,
    pub(crate) video_pos: f32,
    pub(crate) video_muted: bool,
    pub(crate) video_speed: f32,
    pub(crate) video_cc: bool,
    pub(crate) video_pip: bool,
    pub(crate) video_fs: bool,
    // ImageCompare
    pub(crate) compare_split: f32,
    pub(crate) compare_vertical: bool,
    // FilePreview
    pub(crate) file_tab: usize,
    pub(crate) file_status: &'static str,
    // CsvViewer
    pub(crate) csv_sort: Option<CsvSort>,
    pub(crate) csv_selected_row: Option<usize>,
    pub(crate) csv_use_semicolon: bool,
    pub(crate) csv_filter: String,
    // JsonViewer
    pub(crate) json_collapsed: HashSet<String>,
    pub(crate) json_selected_path: Option<String>,
    pub(crate) json_filter: String,
    pub(crate) json_copied: bool,
    pub(crate) json_path_copied: bool,
    pub(crate) json_search_focused: bool,
    // DocumentViewer
    pub(crate) doc_page: usize,
    pub(crate) doc_zoom: f32,
    pub(crate) doc_rotation: u16,
    pub(crate) doc_thumbs: bool,
    // Terminal
    pub(crate) term_lines: Vec<OwnedTerminalLine>,
    pub(crate) term_input: String,
    pub(crate) term_focused: bool,
    pub(crate) term_history: Vec<String>,
    pub(crate) term_hist_idx: Option<usize>,
    // QrCode
    pub(crate) qr_preset: usize,
    pub(crate) qr_rounded: bool,
    pub(crate) qr_copied: bool,
    // ImageCropper
    pub(crate) crop_aspect: CropAspect,
    pub(crate) crop_zoom: f32,
    pub(crate) crop_rot: u16,
    pub(crate) crop_cx: f32,
    pub(crate) crop_cy: f32,
    pub(crate) crop_grid: bool,
    pub(crate) crop_applied: bool,
}

fn default_terminal_lines() -> Vec<OwnedTerminalLine> {
    vec![
        OwnedTerminalLine {
            prefix: Some("$".into()),
            text: "eayui info --renderer".into(),
            tone: TerminalTone::Command,
        },
        OwnedTerminalLine {
            prefix: Some("[OK]".into()),
            text: "wgpu instanced pipeline active · 130 GPU widgets ready".into(),
            tone: TerminalTone::Success,
        },
        OwnedTerminalLine {
            prefix: None,
            text: "Type 'help', 'status', 'cargo check', or 'clear' and press Enter.".into(),
            tone: TerminalTone::Muted,
        },
    ]
}

impl MediaPreviewDemoState {
    /// Executes a command string inside the interactive GPU terminal demo.
    pub(crate) fn run_terminal_command(&mut self, raw: &str) {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return;
        }
        self.term_history.push(cmd.to_string());
        self.term_hist_idx = None;
        if cmd.eq_ignore_ascii_case("clear") {
            self.term_lines.clear();
            return;
        }
        self.term_lines.push(OwnedTerminalLine {
            prefix: Some("$".into()),
            text: cmd.to_string(),
            tone: TerminalTone::Command,
        });
        match cmd {
            "help" => {
                self.term_lines.push(OwnedTerminalLine {
                    prefix: Some("[INFO]".into()),
                    text: "Commands: help · status · cargo check · ls · clear".into(),
                    tone: TerminalTone::Info,
                });
            }
            "status" => {
                self.term_lines.push(OwnedTerminalLine {
                    prefix: Some("[OK]".into()),
                    text: "eayui v0.74.0 · 130 components · zero DOM · 120 FPS target".into(),
                    tone: TerminalTone::Success,
                });
            }
            "cargo check" => {
                self.term_lines.push(OwnedTerminalLine {
                    prefix: None,
                    text: "Checking eayui-core, eayui-components, eayui-docs...".into(),
                    tone: TerminalTone::Muted,
                });
                self.term_lines.push(OwnedTerminalLine {
                    prefix: Some("[OK]".into()),
                    text: "Finished wasm32-unknown-unknown target in 0.42s (0 warnings)".into(),
                    tone: TerminalTone::Success,
                });
            }
            "ls" => {
                self.term_lines.push(OwnedTerminalLine {
                    prefix: None,
                    text: "Cargo.toml  crates/  landing/  scripts/  skills/".into(),
                    tone: TerminalTone::Default,
                });
            }
            other => {
                self.term_lines.push(OwnedTerminalLine {
                    prefix: Some("[WARN]".into()),
                    text: format!("Unknown command '{other}'. Try 'help' or 'status'."),
                    tone: TerminalTone::Warning,
                });
            }
        }
    }

    pub(crate) fn terminal_hist_prev(&mut self) {
        if self.term_history.is_empty() {
            return;
        }
        let next = match self.term_hist_idx {
            None => self.term_history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.term_hist_idx = Some(next);
        self.term_input = self.term_history[next].clone();
    }

    pub(crate) fn terminal_hist_next(&mut self) {
        let Some(cur) = self.term_hist_idx else {
            return;
        };
        if cur + 1 >= self.term_history.len() {
            self.term_hist_idx = None;
            self.term_input.clear();
        } else {
            self.term_hist_idx = Some(cur + 1);
            self.term_input = self.term_history[cur + 1].clone();
        }
    }

    /// Returns the active [`FilePreviewKind`] tab for the universal preview demo.
    pub(crate) const fn active_file_kind(&self) -> FilePreviewKind {
        match self.file_tab % 8 {
            0 => FilePreviewKind::Image,
            1 => FilePreviewKind::Video,
            2 => FilePreviewKind::Audio,
            3 => FilePreviewKind::Csv,
            4 => FilePreviewKind::Json,
            5 => FilePreviewKind::Markdown,
            6 => FilePreviewKind::Document,
            _ => FilePreviewKind::Binary,
        }
    }
}

fn cycle_speed(cur: f32) -> f32 {
    const SPEEDS: [f32; 5] = [0.75, 1.0, 1.25, 1.5, 2.0];
    let idx = SPEEDS
        .iter()
        .position(|&s| (s - cur).abs() < 0.05)
        .unwrap_or(1);
    SPEEDS[(idx + 1) % SPEEDS.len()]
}

impl DocsApp {
    /// Handles click actions for all 10 media & preview demo pages.
    pub(crate) fn handle_media_preview_action(&mut self, id: ActionId) -> bool {
        if !(13_000..=13_220).contains(&id) {
            return false;
        }
        let mp = &mut self.preview.media_preview;
        match id {
            ACT_MP_AUDIO_PLAY => {
                mp.audio_playing = !mp.audio_playing;
                crate::browser_interop::set_demo_audio_playing(
                    mp.audio_playing && !mp.audio_muted,
                    mp.audio_vol,
                    mp.audio_speed,
                );
            }
            ACT_MP_AUDIO_COMPACT_PLAY => {
                mp.audio_compact_playing = !mp.audio_compact_playing;
                crate::browser_interop::set_demo_audio_playing(
                    mp.audio_compact_playing && !mp.audio_muted,
                    mp.audio_vol,
                    mp.audio_speed,
                );
            }
            ACT_MP_AUDIO_MUTE => {
                mp.audio_muted = !mp.audio_muted;
                crate::browser_interop::set_demo_audio_playing(
                    (mp.audio_playing || mp.audio_compact_playing) && !mp.audio_muted,
                    mp.audio_vol,
                    mp.audio_speed,
                );
            }
            ACT_MP_AUDIO_SPEED => {
                mp.audio_speed = cycle_speed(mp.audio_speed);
                if mp.audio_playing && !mp.audio_muted {
                    crate::browser_interop::set_demo_audio_playing(
                        true,
                        mp.audio_vol,
                        mp.audio_speed,
                    );
                }
            }
            ACT_MP_VIDEO_PLAY => mp.video_playing = !mp.video_playing,
            ACT_MP_VIDEO_MUTE => mp.video_muted = !mp.video_muted,
            ACT_MP_VIDEO_SPEED => mp.video_speed = cycle_speed(mp.video_speed),
            ACT_MP_VIDEO_CC => mp.video_cc = !mp.video_cc,
            ACT_MP_VIDEO_PIP => mp.video_pip = !mp.video_pip,
            ACT_MP_VIDEO_FS => mp.video_fs = !mp.video_fs,
            id if (ACT_MP_VIDEO_CHAPTER_BASE..ACT_MP_VIDEO_CHAPTER_BASE + 4).contains(&id) => {
                const TIMES: [f32; 4] = [0.0, 58.0, 128.0, 192.0];
                mp.video_pos = TIMES[(id - ACT_MP_VIDEO_CHAPTER_BASE) as usize];
            }
            ACT_MP_COMPARE_ORIENT => mp.compare_vertical = !mp.compare_vertical,
            id if (ACT_MP_COMPARE_PRESET_BASE..ACT_MP_COMPARE_PRESET_BASE + 3).contains(&id) => {
                const SPLITS: [f32; 3] = [0.25, 0.5, 0.78];
                mp.compare_split = SPLITS[(id - ACT_MP_COMPARE_PRESET_BASE) as usize];
            }
            id if (ACT_MP_FILE_TAB_BASE..ACT_MP_FILE_TAB_BASE + 8).contains(&id) => {
                mp.file_tab = (id - ACT_MP_FILE_TAB_BASE) as usize;
                mp.file_status = "Auto-detected via filename extension";
            }
            ACT_MP_FILE_COPY => {
                mp.file_status = "Copied file metadata to clipboard";
                copy_to_clipboard(SAMPLE_JSON);
            }
            ACT_MP_FILE_DOWNLOAD => {
                mp.file_status = "Download event triggered (on_download)";
            }
            id if (ACT_MP_CSV_SORT_BASE..ACT_MP_CSV_SORT_BASE + 8).contains(&id) => {
                let col = (id - ACT_MP_CSV_SORT_BASE) as usize;
                mp.csv_sort = match mp.csv_sort {
                    Some(s) if s.column == col && s.direction == SortDirection::Asc => {
                        Some(CsvSort {
                            column: col,
                            direction: SortDirection::Desc,
                        })
                    }
                    _ => Some(CsvSort {
                        column: col,
                        direction: SortDirection::Asc,
                    }),
                };
            }
            id if (ACT_MP_CSV_ROW_BASE..ACT_MP_CSV_ROW_BASE + 20).contains(&id) => {
                mp.csv_selected_row = Some((id - ACT_MP_CSV_ROW_BASE) as usize);
            }
            ACT_MP_CSV_DELIM => {
                mp.csv_use_semicolon = !mp.csv_use_semicolon;
                mp.csv_selected_row = Some(0);
            }
            ACT_MP_CSV_COPY => {
                let raw = if mp.csv_use_semicolon {
                    SAMPLE_CSV_SEMI
                } else {
                    SAMPLE_CSV_COMMA
                };
                copy_to_clipboard(raw);
            }
            id if (ACT_MP_CSV_FILTER_BASE..ACT_MP_CSV_FILTER_BASE + 4).contains(&id) => {
                const FILTERS: [&str; 4] = ["", "true", "false", "east"];
                mp.csv_filter = FILTERS[(id - ACT_MP_CSV_FILTER_BASE) as usize].to_string();
                mp.csv_selected_row = Some(0);
            }
            id if (ACT_MP_JSON_ROW_BASE..ACT_MP_JSON_ROW_BASE + 48).contains(&id) => {
                let idx = (id - ACT_MP_JSON_ROW_BASE) as usize;
                let viewer = JsonViewer::new(SAMPLE_JSON)
                    .collapsed_paths(mp.json_collapsed.iter().cloned())
                    .search_query(mp.json_filter.as_str());
                let paths = viewer.visible_paths(&EayTheme::dark());
                if let Some((path, is_container)) = paths.get(idx) {
                    mp.json_selected_path = Some(path.clone());
                    if *is_container && !mp.json_collapsed.remove(path) {
                        mp.json_collapsed.insert(path.clone());
                    }
                }
                mp.json_copied = false;
                mp.json_path_copied = false;
            }
            ACT_MP_JSON_EXPAND => {
                mp.json_collapsed.clear();
                mp.json_copied = false;
                mp.json_path_copied = false;
            }
            ACT_MP_JSON_COLLAPSE => {
                mp.json_collapsed = JsonViewer::new(SAMPLE_JSON)
                    .all_container_paths()
                    .into_iter()
                    .collect();
                mp.json_copied = false;
                mp.json_path_copied = false;
            }
            ACT_MP_JSON_COPY => {
                copy_to_clipboard(SAMPLE_JSON);
                mp.json_copied = true;
                mp.json_path_copied = false;
            }
            ACT_MP_JSON_COPY_PATH => {
                let out = mp.json_selected_path.as_deref().unwrap_or("$");
                copy_to_clipboard(out);
                mp.json_path_copied = true;
                mp.json_copied = false;
            }
            ACT_MP_JSON_SEARCH_FOCUS => {
                mp.json_search_focused = true;
                self.focused_field = Some(FocusedField::JsonSearch);
            }
            ACT_MP_JSON_SEARCH_CLEAR => {
                mp.json_filter.clear();
                mp.json_copied = false;
                mp.json_path_copied = false;
            }
            id if (ACT_MP_JSON_FILTER_BASE..ACT_MP_JSON_FILTER_BASE + 3).contains(&id) => {
                const Q: [&str; 3] = ["", "gpu", "fps"];
                mp.json_filter = Q[(id - ACT_MP_JSON_FILTER_BASE) as usize].to_string();
                mp.json_copied = false;
                mp.json_path_copied = false;
            }
            ACT_MP_DOC_PREV => mp.doc_page = mp.doc_page.saturating_sub(1),
            ACT_MP_DOC_NEXT => mp.doc_page = (mp.doc_page + 1).min(2),
            ACT_MP_DOC_ZOOM_OUT => mp.doc_zoom = (mp.doc_zoom - 0.15).clamp(0.65, 1.5),
            ACT_MP_DOC_ZOOM_IN => mp.doc_zoom = (mp.doc_zoom + 0.15).clamp(0.65, 1.5),
            ACT_MP_DOC_ZOOM_RESET => mp.doc_zoom = 1.0,
            ACT_MP_DOC_ROTATE => mp.doc_rotation = (mp.doc_rotation + 90) % 360,
            ACT_MP_DOC_THUMBS => mp.doc_thumbs = !mp.doc_thumbs,
            id if (ACT_MP_DOC_PAGE_BASE..ACT_MP_DOC_PAGE_BASE + 4).contains(&id) => {
                mp.doc_page = ((id - ACT_MP_DOC_PAGE_BASE) as usize).min(2);
            }
            ACT_MP_TERM_FOCUS => {
                mp.term_focused = true;
                self.focused_field = Some(FocusedField::TerminalInput);
            }
            ACT_MP_TERM_CLEAR => mp.term_lines.clear(),
            ACT_MP_TERM_COPY => {
                let txt: String = mp
                    .term_lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                copy_to_clipboard(&txt);
            }
            id if (ACT_MP_TERM_QUICK_BASE..ACT_MP_TERM_QUICK_BASE + 4).contains(&id) => {
                let cmd = TERM_QUICK_CMDS[(id - ACT_MP_TERM_QUICK_BASE) as usize];
                mp.run_terminal_command(cmd);
            }
            id if (ACT_MP_QR_PRESET_BASE..ACT_MP_QR_PRESET_BASE + 4).contains(&id) => {
                mp.qr_preset = (id - ACT_MP_QR_PRESET_BASE) as usize;
                mp.qr_copied = false;
            }
            ACT_MP_QR_ROUNDED => mp.qr_rounded = !mp.qr_rounded,
            ACT_MP_QR_COPY => {
                mp.qr_copied = true;
                copy_to_clipboard(QR_PRESETS[mp.qr_preset % QR_PRESETS.len()].1);
            }
            id if (ACT_MP_CROP_ASPECT_BASE..ACT_MP_CROP_ASPECT_BASE + 5).contains(&id) => {
                mp.crop_aspect = CropAspect::ALL[(id - ACT_MP_CROP_ASPECT_BASE) as usize];
                mp.crop_applied = false;
            }
            ACT_MP_CROP_ZOOM_OUT => {
                mp.crop_zoom = (mp.crop_zoom - 0.2).clamp(1.0, 2.4);
                mp.crop_applied = false;
            }
            ACT_MP_CROP_ZOOM_IN => {
                mp.crop_zoom = (mp.crop_zoom + 0.2).clamp(1.0, 2.4);
                mp.crop_applied = false;
            }
            ACT_MP_CROP_ROTATE => {
                mp.crop_rot = (mp.crop_rot + 90) % 360;
                mp.crop_applied = false;
            }
            ACT_MP_CROP_RESET => {
                mp.crop_zoom = 1.0;
                mp.crop_rot = 0;
                mp.crop_cx = 0.5;
                mp.crop_cy = 0.5;
                mp.crop_applied = false;
            }
            ACT_MP_CROP_APPLY => mp.crop_applied = true,
            ACT_MP_CROP_GRID => mp.crop_grid = !mp.crop_grid,
            _ => return false,
        }
        true
    }

    /// Handles continuous drag interactions for AudioPlayer, VideoPlayer, ImageCompare, and ImageCropper.
    pub(crate) fn handle_media_preview_drag(&mut self, id: ActionId, rx: f32, ry: f32) -> bool {
        let mp = &mut self.preview.media_preview;
        match id {
            ACT_MP_AUDIO_SEEK => {
                mp.audio_pos = (rx.clamp(0.0, 1.0) * 214.0).round();
                true
            }
            ACT_MP_AUDIO_VOL => {
                mp.audio_vol = rx.clamp(0.0, 1.0);
                mp.audio_muted = mp.audio_vol < 0.02;
                if mp.audio_playing {
                    crate::browser_interop::set_demo_audio_playing(
                        !mp.audio_muted,
                        mp.audio_vol,
                        mp.audio_speed,
                    );
                }
                true
            }
            ACT_MP_VIDEO_SEEK => {
                mp.video_pos = (rx.clamp(0.0, 1.0) * 240.0).round();
                true
            }
            ACT_MP_COMPARE_DRAG => {
                mp.compare_split = if mp.compare_vertical { ry } else { rx }.clamp(0.06, 0.94);
                true
            }
            ACT_MP_CROP_DRAG => {
                mp.crop_cx = rx.clamp(0.08, 0.92);
                mp.crop_cy = ry.clamp(0.08, 0.92);
                mp.crop_applied = false;
                true
            }
            _ => false,
        }
    }
}
