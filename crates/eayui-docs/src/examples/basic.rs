use crate::previews::{ACT_PREVIEW_PRIMARY, ACT_PREVIEW_SECONDARY};
use crate::DocsApp;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonStyle, ButtonVariant, Card, ControlSize,
    FormField, IconKind, InputGroup, Kbd, ProgressBar, Spinner, Switch, TextInput,
};
use eayui_core::{NodeId, Rgba, UiArena, div};

impl DocsApp {
    pub(super) fn examples_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let variants_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Outline")
                    .variant(ButtonVariant::Outline)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Link")
                    .variant(ButtonVariant::Link)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Destructive")
                    .variant(ButtonVariant::Danger)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let icons_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("New Project")
                    .variant(ButtonVariant::Primary)
                    .leading_icon(IconKind::Plus)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Copy Link")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Copy)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Continue")
                    .variant(ButtonVariant::Secondary)
                    .trailing_icon(IconKind::ChevronRight)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Search)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let loading_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Please wait")
                    .variant(ButtonVariant::Primary)
                    .loading(true)
                    .build(arena, t),
                Button::new("Syncing...")
                    .variant(ButtonVariant::Outline)
                    .loading(true)
                    .build(arena, t),
                Button::new("Disabled")
                    .variant(ButtonVariant::Secondary)
                    .disabled(true)
                    .build(arena, t),
            ])
            .build(arena);

        let sizes_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Small")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Default (Md)")
                    .size(ControlSize::Md)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Large")
                    .size(ControlSize::Lg)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Custom Pill")
                    .style(ButtonStyle {
                        bg: Some(Rgba::hex(0x8B5CF6)),
                        fg: Some(Rgba::hex(0xFFFFFF)),
                        radius: Some(99.0),
                        ..Default::default()
                    })
                    .build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "All Variants",
                "Primary, Secondary, Outline, Ghost, Link, and Destructive weights.",
                variants_row,
            ),
            self.example_frame(
                arena,
                "With Icons & Icon-Only",
                "Compose GPU IconKind glyphs at leading or trailing positions.",
                icons_row,
            ),
            self.example_frame(
                arena,
                "Loading & Disabled States",
                "Composes animated GPU Spinner + automatic click suppression.",
                loading_row,
            ),
            self.example_frame(
                arena,
                "Sizes & Per-Instance Style Override",
                "ControlSize tiers (Sm, Md, Lg) plus custom ButtonStyle overrides.",
                sizes_row,
            ),
        ]
    }

    pub(super) fn examples_badge(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tones = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new("Neutral")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new("Accent").tone(BadgeTone::Accent).build(arena, t),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, t),
                Badge::new("Danger").tone(BadgeTone::Danger).build(arena, t),
            ])
            .build(arena);

        let kbds = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Kbd::new("Cmd+K").build(arena, t),
                Kbd::new("Shift").build(arena, t),
                Kbd::new("Esc").build(arena, t),
                Kbd::new("Enter").build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Semantic Tones",
                "Status badges derived from theme semantic color roles.",
                tones,
            ),
            self.example_frame(
                arena,
                "Keyboard Shortcut Keycaps (Kbd)",
                "Monospace shortcut indicators for command palettes and toolbars.",
                kbds,
            ),
        ]
    }

    pub(super) fn examples_alert(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let stack = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                AlertBanner::new(
                    "Heads up!",
                    "You can add components with cargo add eayui-components.",
                )
                .tone(BadgeTone::Accent)
                .build(arena, t),
                AlertBanner::new(
                    "Build Passed",
                    "All 151 workspace tests passed with 0 clippy warnings.",
                )
                .tone(BadgeTone::Success)
                .build(arena, t),
                AlertBanner::new(
                    "Deprecation Notice",
                    "Legacy raw action hover is replaced by per-NodeId tracking.",
                )
                .tone(BadgeTone::Warning)
                .build(arena, t),
                AlertBanner::new(
                    "Error",
                    "Your session expired. Please re-authenticate to continue.",
                )
                .tone(BadgeTone::Danger)
                .build(arena, t),
            ])
            .build(arena);

        vec![self.example_frame(
            arena,
            "All Semantic Callout Variants",
            "Accent, Success, Warning, and Danger alert banners.",
            stack,
        )]
    }


    pub(super) fn examples_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let url_in = TextInput::new("eayui.dev")
            .placeholder("example.com")
            .build(arena, t);
        let url_grp = InputGroup::new(url_in)
            .leading_text("https://")
            .trailing(Kbd::new("Enter").build(arena, t))
            .width(360.0)
            .build(arena, t);

        let search_in = TextInput::new("")
            .placeholder("Search 49 components...")
            .build(arena, t);
        let search_grp = InputGroup::new(search_in)
            .leading_icon(IconKind::Search)
            .trailing(
                Button::new("Go")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Primary)
                    .build(arena, t),
            )
            .width(360.0)
            .build(arena, t);

        let invalid_in = TextInput::new("invalid-email")
            .invalid(true)
            .build(arena, t);
        let field = FormField::new("Workspace Email", invalid_in)
            .required(true)
            .error("Please enter a valid email address.")
            .build(arena, t);

        let field_wrap = div().w(360.0).child(field).build(arena);

        vec![
            self.example_frame(
                arena,
                "InputGroup with Prefix & Kbd Addon",
                "Leading text addon and trailing keyboard hint.",
                url_grp,
            ),
            self.example_frame(
                arena,
                "InputGroup with Icon & Inline Action Button",
                "Search icon + embedded primary action button.",
                search_grp,
            ),
            self.example_frame(
                arena,
                "FormField Validation Error State",
                "Structured label, required indicator, invalid input, and error message.",
                field_wrap,
            ),
        ]
    }


    pub(super) fn examples_generic(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let row = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Spinner::new().size(18.0).build(arena, t),
                Switch::new("Enabled", true).build(arena, t),
                Kbd::new("Cmd+K").build(arena, t),
                ProgressBar::new(140.0, 0.65).build(arena, t),
            ])
            .build(arena);

        let card = Card::new("Composable Rust Primitives")
            .subtitle("Every component accepts theme tokens and per-instance *Style overrides.")
            .children([row])
            .build(arena, t);

        vec![self.example_frame(
            arena,
            "Composition & Theme Integration",
            "Combines cleanly with Spinner, Switch, Kbd, and ProgressBar.",
            card,
        )]
    }
}
