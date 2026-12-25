use crate::DocsApp;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, BadgeVariant, Button, ButtonVariant, ControlSize, FormField,
    IconKind, InputGroup, Kbd, TextInput, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_badge(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tones = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    Badge("Neutral", tone: BadgeTone::Neutral),
                    Badge("Accent", tone: BadgeTone::Accent),
                    Badge("Success", tone: BadgeTone::Success),
                    Badge("Warning", tone: BadgeTone::Warning),
                    Badge("Danger", tone: BadgeTone::Danger),
                ],
            )
        );

        let variants = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    Badge("Solid", tone: BadgeTone::Accent, variant: BadgeVariant::Solid),
                    Badge("Soft", tone: BadgeTone::Accent, variant: BadgeVariant::Soft),
                    Badge("Outline", tone: BadgeTone::Accent, variant: BadgeVariant::Outline),
                    Badge("Soft", tone: BadgeTone::Success, variant: BadgeVariant::Soft),
                    Badge("Outline", tone: BadgeTone::Danger, variant: BadgeVariant::Outline),
                ],
            )
        );

        let kbds = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    Kbd("Cmd+K"),
                    Kbd("Shift"),
                    Kbd("Esc"),
                    Kbd("Enter"),
                ],
            )
        );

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
        let stack = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    AlertBanner(
                        "Heads up!",
                        "You can add components with cargo add eayui-components.",
                        tone: BadgeTone::Accent,
                    ),
                    AlertBanner(
                        "Build Passed",
                        "All 151 workspace tests passed with 0 clippy warnings.",
                        tone: BadgeTone::Success,
                    ),
                    AlertBanner(
                        "Deprecation Notice",
                        "Legacy raw action hover is replaced by per-NodeId tracking.",
                        tone: BadgeTone::Warning,
                    ),
                    AlertBanner(
                        "Error",
                        "Your session expired. Please re-authenticate to continue.",
                        tone: BadgeTone::Danger,
                    ),
                ],
            )
        );

        vec![self.example_frame(
            arena,
            "All Semantic Callout Variants",
            "Accent, Success, Warning, and Danger alert banners.",
            stack,
        )]
    }

    pub(super) fn examples_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let url_grp = ui!(arena, t =>
            InputGroup(
                TextInput("github.com/Eay-Core/eayui", placeholder: "example.com"),
                leading_text: "https://",
                trailing: Kbd("Enter"),
                width: 360.0,
            )
        );
        let search_grp = ui!(arena, t =>
            InputGroup(
                TextInput("", placeholder: "Search 49 components..."),
                leading_icon: IconKind::Search,
                trailing: Button("Go", size: ControlSize::Sm, variant: ButtonVariant::Primary),
                width: 360.0,
            )
        );

        let field_wrap = ui!(arena, t =>
            Container(
                w: 360.0,
                child: FormField(
                    "Workspace Email",
                    TextInput("invalid-email", invalid: true),
                    required: true,
                    error: "Please enter a valid email address.",
                ),
            )
        );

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
