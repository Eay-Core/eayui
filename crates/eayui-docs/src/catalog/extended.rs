use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[
    // --- Extended Form & Date ---
    ComponentDoc {
        id: ComponentId::Calendar,
        slug: "calendar",
        name: "Calendar",
        category: Category::FormControls,
        summary: "A calendar component supporting single dates, ranges, Month/Year dropdowns, Persian/Jalali mode, booked dates, custom cell sizes, week numbers, timezones, and RTL.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Calendar, CalendarDirection, CalendarSystem};",
        code_example: "Calendar::new(2026, 6)\n    .selected_day(Some(13))\n    .today(Some(13))\n    .show_week_numbers(true)\n    .on_navigate(ACT_PREV, ACT_NEXT)\n    .on_select_day_base(ACT_DAY_BASE)\n    .build(arena, theme)",
        props: &[
            (
                "year / month",
                "i32 / u32",
                "Displayed calendar year and 1..=12 month",
            ),
            (
                "selected_day",
                "Option<u32>",
                "Highlighted single selected day",
            ),
            (
                "selected_range",
                "Option<(u32, u32)>",
                "Inclusive start-to-end range highlight",
            ),
            (
                "calendar_system",
                "CalendarSystem",
                "Gregorian or Persian / Jalali calendar",
            ),
            (
                "caption_dropdowns",
                "(ActionId, ActionId)",
                "Interactive Month & Year caption selectors",
            ),
            (
                "booked_days",
                "IntoIterator<Item = u32>",
                "Strikethrough non-clickable unavailable dates",
            ),
            (
                "cell_size / cell_subtitles",
                "f32 / (u32, String)",
                "Custom day cell sizing and per-day labels",
            ),
            (
                "show_week_numbers",
                "bool",
                "Display Wk column alongside each row",
            ),
            (
                "time_zone",
                "impl Into<String>",
                "Optional timezone label anchored below grid",
            ),
            (
                "direction",
                "CalendarDirection",
                "Ltr or Rtl mirrored navigation and columns",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Combobox,
        slug: "combobox",
        name: "Combobox",
        category: Category::FormControls,
        summary: "Autocomplete input with a spring-animated list of suggestions, multi-select chips, groups, custom items, clear button, auto-highlight, popup mode, input-group addons, and RTL.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Combobox, ComboboxDirection, ComboboxOption};",
        code_example: "Combobox::new(options, selected, &query)\n    .field_id(FIELD_QUERY) // query edits -> EayApp::on_field_change\n    .placeholder(\"Select a framework\")\n    .show_clear(true)\n    .auto_highlight(true)\n    .open(is_open)\n    .on_toggle(ACT_TOGGLE)\n    .on_clear(ACT_CLEAR)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        props: &[
            (
                "options",
                "IntoIterator<Item = ComboboxOption>",
                "Filterable options with optional .description(), .group(), .badge(), .disabled()",
            ),
            (
                "selected / selected_indices",
                "Option<usize> / IntoIterator<Item = usize>",
                "Single selection or multi-select ComboboxChips indices",
            ),
            (
                "query / placeholder / empty_message",
                "Cow<str>",
                "Live filter text, placeholder, and empty-state copy",
            ),
            (
                "show_clear / on_clear",
                "bool / ActionId",
                "Smoothly fading inline clear button",
            ),
            (
                "auto_highlight / highlighted",
                "bool / Option<usize>",
                "Auto-highlight first match and keyboard arrow focus",
            ),
            (
                "popup / trigger_label",
                "bool / Cow<str>",
                "Button trigger with search input embedded inside popup",
            ),
            (
                "leading_icon / leading_addon",
                "IconKind / Cow<str>",
                "InputGroup icon or badge addon inside input",
            ),
            (
                "invalid / error / disabled",
                "bool / Cow<str>",
                "Validation border/error message and non-interactive state",
            ),
            (
                "direction",
                "ComboboxDirection",
                "Ltr (default) or Rtl mirrored layout",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DatePicker,
        slug: "date-picker",
        name: "DatePicker",
        category: Category::FormControls,
        summary: "A date picker component composed of Popover and Calendar with ranges, presets, dropdown captions, natural-language parsing, and RTL support.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CalendarDirection, DatePicker, DatePreset};",
        code_example: "DatePicker::new(2026, 6)\n    .selected_day(selected_day)\n    .placeholder(\"Pick a date\")\n    .open(is_open)\n    .presets([DatePreset::new(\"Today\", ACT_TODAY)])\n    .on_toggle(ACT_TOGGLE)\n    .on_navigate(ACT_PREV, ACT_NEXT)\n    .on_select_day_base(ACT_DAY_BASE)\n    .build(arena, theme)",
        props: &[
            ("year / month", "i32 / u32", "Calendar month context"),
            (
                "selected_day",
                "Option<u32>",
                "Selected single day formatted on trigger",
            ),
            (
                "selected_range",
                "Option<(u32, u32)>",
                "Inclusive start-to-end day range highlight",
            ),
            (
                "presets",
                "IntoIterator<Item = DatePreset>",
                "Optional quick-select preset column inside the popover",
            ),
            (
                "caption_dropdowns",
                "(ActionId, ActionId)",
                "Interactive Month & Year caption controls for Date of Birth",
            ),
            (
                "direction",
                "CalendarDirection",
                "Ltr or Rtl mirrored trigger and calendar grid",
            ),
            ("open", "bool", "Shows or hides the Calendar popover"),
            (
                "parse_natural_date",
                "(&str, i32, u32, u32) -> Option<(i32, u32, u32)>",
                "Pure-Rust parser for ISO, Month Day, and phrases like \"In 2 days\"",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::FormField,
        slug: "form-field",
        name: "Field",
        category: Category::FormControls,
        summary: "Combine labels, controls, descriptions, choice cards, fieldsets, separators, and multi-error validation into accessible form fields.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSeparator, FieldSet, FieldTitle};",
        code_example: "FieldSet::new([\n    FieldLegend::new(\"Profile\").build(arena, theme),\n    FieldGroup::new([\n        Field::new([\n            FieldLabel::new(\"Full name\").required(true).build(arena, theme),\n            TextInput::new(name).build(arena, theme),\n            FieldDescription::new(\"Shown on invoices and emails.\").build(arena, theme),\n        ]).build(arena, theme),\n    ]).build(arena, theme),\n]).build(arena, theme)",
        props: &[
            (
                "Field::orientation",
                "FieldOrientation",
                "Vertical, Horizontal, or container-aware Responsive layout",
            ),
            (
                "FieldLabel::choice_card",
                "(NodeId, bool, ActionId)",
                "Wraps an entire Field into a clickable Choice Card",
            ),
            (
                "FieldLegend::variant",
                "FieldLegendVariant",
                "Legend section heading or compact Label sizing",
            ),
            (
                "FieldSeparator",
                "new() | with_label(str)",
                "Hairline divider with optional centered inline text",
            ),
            (
                "FieldError",
                "new(str) | list(iter)",
                "Single validation message or deduplicated multi-error list",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::InputOtp,
        slug: "input-otp",
        name: "InputOtp",
        category: Category::FormControls,
        summary: "Multi-slot one-time passcode input with active slot focus ring and group separator.",
        supports_control_matrix: true,
        import_path: "use eayui_components::InputOtp;",
        code_example: "InputOtp::new(\"482910\", 6)\n    .separator_after(Some(3))\n    .size(ControlSize::Md)\n    .build(arena, theme)",
        props: &[
            (
                "value / slots",
                "Cow<str> / usize",
                "Current digits and slot count",
            ),
            (
                "separator_after",
                "Option<usize>",
                "Optional `-` divider position",
            ),
            (
                "size / state",
                "ControlSize / ControlState",
                "Slot size and focus/disabled state",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Label,
        slug: "label",
        name: "Label",
        category: Category::FormControls,
        summary: "Renders an accessible label associated with controls — supporting html_for click forwarding, Field/FieldLabel composition, states, icons, and RTL.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Field, FieldDescription, FieldError, FieldLabel, Label, LabelDirection};",
        code_example: "Label::new(\"Your email address\")\n    .html_for(ACT_FOCUS_EMAIL)\n    .required(true)\n    .build(arena, theme)\n\n// Composed inside Field:\nField::new([\n    FieldLabel::new(\"Your email address\").html_for(ACT_FOCUS_EMAIL).build(arena, theme),\n    TextInput::new(&email).on_click(ACT_FOCUS_EMAIL).build(arena, theme),\n    FieldDescription::new(\"We'll never share your email.\").build(arena, theme),\n])\n.build(arena, theme)",
        props: &[
            ("text", "Cow<str>", "Accessible label text"),
            (
                "html_for / on_click",
                "ActionId",
                "Forwards label clicks to focus/toggle the associated control",
            ),
            (
                "required / optional",
                "bool",
                "Appends semantic danger `*` or muted `(optional)` cue",
            ),
            (
                "disabled / invalid",
                "bool",
                "Mutes & suppresses clicks when disabled; danger tint when invalid",
            ),
            (
                "leading_icon / no_wrap",
                "IconKind / bool",
                "Optional GPU glyph and single-line non-wrapping mode",
            ),
            (
                "direction",
                "LabelDirection",
                "Ltr or Rtl (mirrors icon/indicator order and right-aligns Field)",
            ),
        ],
    },
    // --- Extended Menus & Overlays ---
    ComponentDoc {
        id: ComponentId::AlertDialog,
        slug: "alert-dialog",
        name: "AlertDialog",
        category: Category::Overlays,
        summary: "High-emphasis confirmation dialog requiring an explicit Cancel or destructive Confirm action.",
        supports_control_matrix: false,
        import_path: "use eayui_components::AlertDialog;",
        code_example: "AlertDialog::new(\n    \"Delete workspace?\",\n    \"This action cannot be undone.\",\n    ACT_CANCEL,\n    ACT_CONFIRM,\n)\n.build(arena, theme)",
        props: &[
            (
                "title / description",
                "Cow<str>",
                "Confirmation heading and warning text",
            ),
            ("destructive", "bool", "Styles confirm button as Danger"),
            (
                "on_cancel / on_confirm",
                "ActionId",
                "Cancel and confirm actions",
            ),
        ],
    },
];
