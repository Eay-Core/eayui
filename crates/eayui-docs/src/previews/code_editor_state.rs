//! Interactive state, sample files, and action handlers (`11_600..11_700`) for `CodeEditor`.

use crate::{DocsApp, FocusedField, copy_to_clipboard};
use eayui_components::CodeEditorBuffer;
use eayui_core::ActionId;

/// Focuses the main interactive `CodeEditor` preview.
pub const ACT_CE_FOCUS: ActionId = 11_600;
/// Switches active file tab (`11_601..11_604`).
pub const ACT_CE_TAB_BASE: ActionId = 11_601;
/// Copies the active `CodeEditor` buffer to the clipboard.
pub const ACT_CE_COPY: ActionId = 11_605;
/// Toggles line numbers in the main `CodeEditor` preview.
pub const ACT_CE_TOGGLE_LINES: ActionId = 11_606;
/// Resets the active file tab back to its initial sample code.
pub const ACT_CE_RESET: ActionId = 11_607;
/// Clicks a specific line inside the main `CodeEditor` (`11_610..11_674`).
pub const ACT_CE_LINE_BASE: ActionId = 11_610;
/// Clicks a line inside the Diagnostics example (`11_680..11_694`).
pub const ACT_CE_DIAG_LINE_BASE: ActionId = 11_680;
/// Copies the Diagnostics example snippet.
pub const ACT_CE_DIAG_COPY: ActionId = 11_695;

/// Vertical scroll ID for the main `CodeEditor` stage.
pub const SCROLL_CE_MAIN: u64 = 98_601;
/// Vertical scroll ID for the Diagnostics `CodeEditor` example.
pub const SCROLL_CE_DIAG: u64 = 98_602;
/// Vertical scroll ID for the scrollable `CodeBlock` example.
pub const SCROLL_CB_LONG: u64 = 98_603;

/// Metadata for the 3 multi-file IDE tabs in the `CodeEditor` preview.
pub const CE_TAB_SPECS: [(&str, &str); 3] = [
    ("main.rs", "rust"),
    ("shader.wgsl", "wgsl"),
    ("theme.toml", "toml"),
];

const SAMPLE_MAIN_RS: &str = "\
use eayui_components::{Button, ButtonVariant, CodeEditor, ui};
use eayui_core::{EayTheme, NodeId, UiArena};

/// Renders the primary deployment action bar.
pub fn toolbar(arena: &mut UiArena, theme: &EayTheme, ready: bool) -> NodeId {
    let label = if ready { \"Deploy WASM\" } else { \"Building...\" };
    ui!(arena, theme =>
        Row(gap: 8.0, items_center) {
            Button(label, variant: ButtonVariant::Primary)
        }
    )
}";

const SAMPLE_SHADER_WGSL: &str = "\
// Instanced SDF rounded-rectangle fragment shader
struct FsIn {
    @location(0) local: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) color: vec4<f32>,
};

@fragment
fn fs_main(in: FsIn) -> @location(0) vec4<f32> {
    let dist = length(max(abs(in.local) - in.half_size, vec2<f32>(0.0)));
    let alpha = clamp(0.5 - dist, 0.0, 1.0);
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}";

const SAMPLE_THEME_TOML: &str = "\
# eayui design token preset
[theme]
name = \"Zinc Dark\"
mode = \"dark\"
radius_px = 8.0

[colors]
canvas = \"#09090B\"
surface = \"#121215\"
accent = \"#3B82F6\"
success = \"#22C55E\"";

/// Persistent interactive state for the `CodeEditor` component preview and examples.
#[derive(Debug, Clone)]
pub struct CodeEditorDemoState {
    /// Editable buffers for the 3 file tabs.
    pub buffers: [CodeEditorBuffer; 3],
    /// Active tab index (`0..3`).
    pub active_tab: usize,
    /// Whether the main `CodeEditor` currently owns keyboard focus.
    pub focused: bool,
    /// Whether line numbers are visible in the main `CodeEditor`.
    pub line_numbers: bool,
    /// Copy confirmation flag for the main `CodeEditor`.
    pub copied: bool,
    /// Active 0-based line in the Diagnostics example card.
    pub diag_line: usize,
    /// Copy confirmation flag for the Diagnostics example card.
    pub diag_copied: bool,
}

impl Default for CodeEditorDemoState {
    fn default() -> Self {
        Self {
            buffers: [
                CodeEditorBuffer::new(SAMPLE_MAIN_RS).with_cursor(5, 36),
                CodeEditorBuffer::new(SAMPLE_SHADER_WGSL).with_cursor(9, 14),
                CodeEditorBuffer::new(SAMPLE_THEME_TOML).with_cursor(3, 14),
            ],
            active_tab: 0,
            focused: false,
            line_numbers: true,
            copied: false,
            diag_line: 3,
            diag_copied: false,
        }
    }
}

impl CodeEditorDemoState {
    /// Returns a reference to the currently active file buffer.
    #[must_use]
    pub fn active_buffer(&self) -> &CodeEditorBuffer {
        &self.buffers[self.active_tab.min(2)]
    }

    /// Returns a mutable reference to the currently active file buffer.
    pub fn active_buffer_mut(&mut self) -> &mut CodeEditorBuffer {
        &mut self.buffers[self.active_tab.min(2)]
    }

    /// Resets the currently active tab back to its default sample source.
    pub fn reset_active_tab(&mut self) {
        let idx = self.active_tab.min(2);
        self.buffers[idx] = match idx {
            1 => CodeEditorBuffer::new(SAMPLE_SHADER_WGSL).with_cursor(9, 14),
            2 => CodeEditorBuffer::new(SAMPLE_THEME_TOML).with_cursor(3, 14),
            _ => CodeEditorBuffer::new(SAMPLE_MAIN_RS).with_cursor(5, 36),
        };
        self.copied = false;
    }
}

impl DocsApp {
    /// Handles all `CodeEditor` interactive actions (`11_600..11_700`).
    pub(crate) fn handle_code_editor_action(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_CE_FOCUS => {
                self.focused_field = Some(FocusedField::CodeEditor);
                self.preview.code_editor.focused = true;
            }
            id if (ACT_CE_TAB_BASE..ACT_CE_TAB_BASE + 3).contains(&id) => {
                self.preview.code_editor.active_tab = (id - ACT_CE_TAB_BASE) as usize;
                self.preview.code_editor.copied = false;
            }
            ACT_CE_COPY => {
                let text = self.preview.code_editor.active_buffer().source.clone();
                copy_to_clipboard(&text);
                self.preview.code_editor.copied = true;
            }
            ACT_CE_TOGGLE_LINES => {
                self.preview.code_editor.line_numbers = !self.preview.code_editor.line_numbers;
            }
            ACT_CE_RESET => {
                self.preview.code_editor.reset_active_tab();
            }
            id if (ACT_CE_LINE_BASE..ACT_CE_LINE_BASE + 64).contains(&id) => {
                let line = (id - ACT_CE_LINE_BASE) as usize;
                self.preview
                    .code_editor
                    .active_buffer_mut()
                    .select_line(line);
                self.focused_field = Some(FocusedField::CodeEditor);
                self.preview.code_editor.focused = true;
            }
            id if (ACT_CE_DIAG_LINE_BASE..ACT_CE_DIAG_LINE_BASE + 14).contains(&id) => {
                self.preview.code_editor.diag_line = (id - ACT_CE_DIAG_LINE_BASE) as usize;
            }
            ACT_CE_DIAG_COPY => {
                copy_to_clipboard(crate::examples::code_editor::DIAG_SAMPLE_TS);
                self.preview.code_editor.diag_copied = true;
            }
            _ => return false,
        }
        true
    }
}
