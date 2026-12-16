//! Pure Rust GPU typographic rhythm & Markdown rendering system inspired by `shadcn/typeset`.

mod inline;
mod parser;
mod render;
#[cfg(test)]
mod tests;

pub use parser::{TypesetBlock, clean_inline_markdown, parse_markdown};
pub use render::{ResolvedTypesetStyle, Typeset, TypesetStyle, resolve_typeset_style};

use eayui_core::FontFamily;

/// Built-in typographic rhythm presets for common reading contexts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TypesetPreset {
    /// Balanced documentation rhythm (`15px`, `1.75` leading, `1.25em` flow).
    #[default]
    Docs,
    /// Tight, append-stable rhythm tailored for streaming chat bubbles.
    Chat,
    /// Roomy editorial rhythm for long-form articles and blog posts.
    Reading,
    /// Compact technical prose for dense dashboards and side panels.
    Compact,
    /// Accessibility-friendly large-print preset with generous vertical rhythm.
    Large,
}

impl TypesetPreset {
    /// All built-in presets in display order.
    pub const ALL: [Self; 5] = [
        Self::Docs,
        Self::Chat,
        Self::Reading,
        Self::Compact,
        Self::Large,
    ];

    /// Human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Docs => "Docs",
            Self::Chat => "Chat",
            Self::Reading => "Reading",
            Self::Compact => "Compact",
            Self::Large => "Large",
        }
    }

    /// Preset identifier slug (e.g. `"docs"`, `"chat"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Docs => "docs",
            Self::Chat => "chat",
            Self::Reading => "reading",
            Self::Compact => "compact",
            Self::Large => "large",
        }
    }

    /// Resolves this preset into a concrete [`TypesetConfig`].
    #[must_use]
    pub const fn config(self) -> TypesetConfig {
        match self {
            Self::Docs => TypesetConfig::docs(),
            Self::Chat => TypesetConfig::chat(),
            Self::Reading => TypesetConfig::reading(),
            Self::Compact => TypesetConfig::compact(),
            Self::Large => TypesetConfig::large(),
        }
    }
}

/// Core typographic rhythm configuration driven by three primary controls:
/// `size` (base font size), `leading` (line-height rhythm), and `flow` (block spacing in `em`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypesetConfig {
    /// Base body font size in logical pixels (`11.0..=26.0`).
    pub size: f32,
    /// Line-height rhythm multiplier (`1.2..=2.4`).
    pub leading: f32,
    /// Space between blocks in `em` relative to `size` (`0.6..=2.5`).
    pub flow: f32,
    /// Font family for body paragraphs, lists, and tables.
    pub body_family: FontFamily,
    /// Font family for `H1`–`H4` headings.
    pub heading_family: FontFamily,
    /// Font family for fenced code blocks.
    pub mono_family: FontFamily,
    /// Optional reading measure (`max_w`) in logical pixels (`None` = fluid container width).
    pub measure: Option<f32>,
}

impl Default for TypesetConfig {
    fn default() -> Self {
        Self::docs()
    }
}

impl TypesetConfig {
    /// Balanced documentation preset (`15px` / `1.75` / `1.25em`).
    #[must_use]
    pub const fn docs() -> Self {
        Self {
            size: 15.0,
            leading: 1.75,
            flow: 1.25,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Compact streaming chat preset (`14px` / `1.60` / `0.95em`).
    #[must_use]
    pub const fn chat() -> Self {
        Self {
            size: 14.0,
            leading: 1.6,
            flow: 0.95,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Roomy editorial reading preset (`18px` / `1.90` / `1.75em`).
    #[must_use]
    pub const fn reading() -> Self {
        Self {
            size: 18.0,
            leading: 1.9,
            flow: 1.75,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: Some(680.0),
        }
    }

    /// Dense technical UI prose preset (`13.5px` / `1.55` / `0.90em`).
    #[must_use]
    pub const fn compact() -> Self {
        Self {
            size: 13.5,
            leading: 1.55,
            flow: 0.9,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Accessibility large-print preset (`16.5px` / `2.00` / `1.85em`).
    #[must_use]
    pub const fn large() -> Self {
        Self {
            size: 16.5,
            leading: 2.0,
            flow: 1.85,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: Some(740.0),
        }
    }

    /// Returns a copy with clamped `size`.
    #[must_use]
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size.clamp(11.0, 26.0);
        self
    }

    /// Returns a copy with clamped `leading`.
    #[must_use]
    pub fn with_leading(mut self, leading: f32) -> Self {
        self.leading = leading.clamp(1.2, 2.4);
        self
    }

    /// Returns a copy with clamped `flow`.
    #[must_use]
    pub fn with_flow(mut self, flow: f32) -> Self {
        self.flow = flow.clamp(0.6, 2.5);
        self
    }

    /// Returns a copy with optional maximum measure width in logical pixels.
    #[must_use]
    pub fn with_measure(mut self, measure: Option<f32>) -> Self {
        self.measure = measure.map(|m| m.clamp(280.0, 1200.0));
        self
    }

    /// Returns a copy overriding the body font family.
    #[must_use]
    pub fn with_body_family(mut self, family: FontFamily) -> Self {
        self.body_family = family;
        self
    }

    /// Returns a copy overriding the heading font family.
    #[must_use]
    pub fn with_heading_family(mut self, family: FontFamily) -> Self {
        self.heading_family = family;
        self
    }

    /// Derives heading font size for Markdown heading `level` (`1..=4`) from `size`.
    #[must_use]
    pub fn heading_size(&self, level: u8) -> f32 {
        let base = self.size.clamp(11.0, 26.0);
        match level {
            1 => (base * 1.92).round(),
            2 => (base * 1.42).round(),
            3 => (base * 1.18).round(),
            _ => (base * 1.04).round(),
        }
    }

    /// Derives vertical block rhythm spacing (`size * flow`) in logical pixels.
    #[must_use]
    pub fn block_gap(&self) -> f32 {
        (self.size.clamp(11.0, 26.0) * self.flow.clamp(0.6, 2.5)).max(4.0)
    }

    /// Derives top spacing placed before a heading of `level` (`1..=4`).
    #[must_use]
    pub fn heading_gap_before(&self, level: u8) -> f32 {
        let gap = self.block_gap();
        match level {
            1 => gap * 1.65,
            2 => gap * 1.5,
            3 => gap * 1.22,
            _ => gap,
        }
    }

    /// Derives tighter top spacing for the first block immediately following a heading.
    #[must_use]
    pub fn gap_after_heading(&self) -> f32 {
        (self.block_gap() * 0.45).max(4.0)
    }

    /// Derives vertical breathing padding inside paragraphs and list items from `leading`.
    #[must_use]
    pub fn leading_pad(&self) -> f32 {
        ((self.leading.clamp(1.2, 2.4) - 1.35).max(0.0) * self.size * 0.2).round()
    }

    /// Derives list indentation width in logical pixels from `size`.
    #[must_use]
    pub fn list_indent(&self) -> f32 {
        (self.size * 1.25).clamp(12.0, 28.0)
    }

    /// Formats a copy-ready Rust preset snippet reproducing this [`TypesetConfig`].
    #[must_use]
    pub fn rust_preset_code(&self, preset_fn: &str) -> String {
        let measure_line = match self.measure {
            Some(m) => format!("\n        .with_measure(Some({m:.0}.0))"),
            None => String::new(),
        };
        let family_lines = if self.body_family != FontFamily::Sans
            || self.heading_family != FontFamily::Sans
        {
            format!(
                "\n        .with_body_family(FontFamily::{:?})\n        .with_heading_family(FontFamily::{:?})",
                self.body_family, self.heading_family
            )
        } else {
            String::new()
        };
        format!(
            "use eayui_components::{{Typeset, TypesetConfig}};\n\npub fn {preset_fn}() -> TypesetConfig {{\n    TypesetConfig::docs()\n        .with_size({:.1})\n        .with_leading({:.2})\n        .with_flow({:.2}){family_lines}{measure_line}\n}}\n\n// Wrap rendered Markdown inside your GPU view:\nTypeset::markdown(content)\n    .config({preset_fn}())\n    .build(arena, theme)",
            self.size, self.leading, self.flow
        )
    }
}
