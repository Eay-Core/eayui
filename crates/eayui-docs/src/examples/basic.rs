use crate::DocsApp;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, BadgeVariant, Button, ButtonVariant, ControlSize, FormField,
    IconKind, InputGroup, Kbd, TextInput,
};
use eayui_core::{NodeId, UiArena, div};

impl DocsApp {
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

        let variants = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new("Solid")
                    .tone(BadgeTone::Accent)
                    .variant(BadgeVariant::Solid)
                    .build(arena, t),
                Badge::new("Soft")
                    .tone(BadgeTone::Accent)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
                Badge::new("Outline")
                    .tone(BadgeTone::Accent)
                    .variant(BadgeVariant::Outline)
                    .build(arena, t),
                Badge::new("Soft")
                    .tone(BadgeTone::Success)
                    .variant(BadgeVariant::Soft)
                    .build(arena, t),
                Badge::new("Outline")
                    .tone(BadgeTone::Danger)
                    .variant(BadgeVariant::Outline)
                    .build(arena, t),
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
                "Solid / Soft / Outline",
                "BadgeVariant controls fill treatment while BadgeTone keeps the color role.",
                variants,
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
        let url_in = TextInput::new("github.com/Eay-Core/eayui")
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
}
