//! Examples & Variants for `CodeEditor` (`/docs/components/code-editor`).

use crate::DocsApp;
use crate::previews::SCROLL_CE_DIAG;
use eayui_components::{CodeDiagnostic, CodeEditor, ui};
use eayui_core::{NodeId, UiArena};

/// TypeScript snippet showcasing inline error and warning diagnostics.
pub(crate) const DIAG_SAMPLE_TS: &str = "\
export async function syncWorkspace(token: string) {
  const endpoint = \"https://api.eayui.dev/v2/deploy\";
  const retries = 3;
  const res = await fetch(endpoint, { headers: { Authorization: token } });
  if (!res.ok) {
    throw new Error(`Sync failed: ${res.status}`);
  }
  return res.json();
}";

const READONLY_TOML: &str = "\
[package]
name = \"eayui-studio\"
version = \"0.70.0\"
edition = \"2024\"

[dependencies]
eayui-core = \"0.70\"
eayui-components = { version = \"0.70\", features = [\"macros\"] }";

impl DocsApp {
    /// Renders the Examples & Variants cards for `/docs/components/code-editor`.
    pub(super) fn examples_code_editor(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let ce = &self.preview.code_editor;
        let diag_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeEditor(
                    DIAG_SAMPLE_TS,
                    filename: "src/sync.ts",
                    language: "ts",
                    cursor: (ce.diag_line, 2),
                    height: 205.0,
                    scroll_id: SCROLL_CE_DIAG,
                    diagnostics: [
                        CodeDiagnostic::warning(3, "`retries` is declared but never read"),
                        CodeDiagnostic::error(
                            4,
                            "Missing `Bearer ` prefix on Authorization header",
                        ),
                    ],
                    on_line_click: |i| crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::DiagLine(i))),
                    on_copy: crate::Msg::Demo(crate::DemoMsg::Ce(crate::CeMsg::DiagCopy)),
                    copied: ce.diag_copied,
                ),
            )
        );
        let ro_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeEditor(
                    READONLY_TOML,
                    filename: "Cargo.toml",
                    language: "toml",
                    read_only: true,
                    height: 190.0,
                ),
            )
        );

        let minimal_src =
            "pub fn lerp(a: f32, b: f32, t: f32) -> f32 {\n    a + (b - a) * t.clamp(0.0, 1.0)\n}";
        let minimal_wrap = ui!(arena, t =>
            Column(
                w_full,
                max_w: 640.0,
                child: CodeEditor(
                    minimal_src,
                    filename: "math.rs",
                    language: "rust",
                    line_numbers: false,
                    read_only: true,
                    height: 106.0,
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Inline Diagnostics & Gutter Markers",
                "Click line 3 or line 4 to inspect warning and error diagnostics directly in the gutter and strip.",
                diag_wrap,
            ),
            self.example_frame(
                arena,
                "Read-Only Config Viewer",
                "Lock editing with .read_only(true) for build manifests, generated files, and inspection panels.",
                ro_wrap,
            ),
            self.example_frame(
                arena,
                "Compact Gutterless Snippet",
                "Hide line numbers with .line_numbers(false) for compact embedded inline code panels.",
                minimal_wrap,
            ),
        ]
    }
}
