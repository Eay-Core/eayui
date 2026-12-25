//! Playgrounds for text fields, pickers and dates.

use super::forms::SIZES;
use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{NodeId, Rgba};

const WEEK_STARTS: [FirstDayOfWeek; 3] = [
    FirstDayOfWeek::Monday,
    FirstDayOfWeek::Sunday,
    FirstDayOfWeek::Saturday,
];

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::TextInput => {
            let value = k.text("value", "june@example.com");
            play!(k, TextInput::new(value);
                label: text("Email"),
                placeholder: text("you@example.com"),
                hint: text("We only use it to sign you in."),
                width: num(320.0, 160.0, 480.0),
                size: pick(&SIZES),
                max_length: int(40, 5, 80),
                show_counter: flag(true),
                clearable: flag(false),
                password: flag(false),
                read_only: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::TextArea => {
            let value = k.text(
                "value",
                "The export stops at row 500. It worked last week, and nothing else changed here.",
            );
            play!(k, TextArea::new(value);
                label: text("What happened?"),
                hint: text("A few lines are enough."),
                width: num(360.0, 200.0, 520.0),
                min_rows: int(1, 1, 8),
                max_length: int(200, 20, 400),
                size: pick(&SIZES),
                show_counter: flag(true),
                auto_grow: flag(false),
                clearable: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::InputGroup => input_group(k),
        Id::FormField => {
            let label = k.text("label", "Team name");
            let input = TextInput::new("")
                .placeholder("Northwind")
                .width(300.0)
                .build(k.arena, k.theme);
            k.note("input: TextInput::new(..).build(arena, theme)");
            play!(k, FormField::new(label, input);
                description: text("Shown on every invoice."),
                error: named(&[
                    ("None", "\"\"", ""),
                    ("Taken", "\"This name is taken.\"", "This name is taken."),
                ]),
                required: flag(true),
                disabled: flag(false))
        }
        Id::InputOtp => {
            let value = k.text("value", "4821");
            let slots = k.int("slots", 6, 4, 8);
            let after = k.int("after", 2, 0, 5);
            play!(k, InputOtp::new(value, slots).separator_after(Some(after));
                size: pick(&SIZES))
        }
        Id::InputPrompt => {
            let value = k.text("value", "");
            play!(k, InputPrompt::new(value, Msg::Press).on_attach(Msg::Press);
                placeholder: text("Ask about this file"),
                model_badge: text("Fast"))
        }
        Id::NumberInput => {
            play!(k, NumberInput::new(1250.0).range(0.0, 5000.0);
                label: text("Budget"),
                prefix: text("$"),
                suffix: text("per month"),
                decimals: int(2, 0, 4),
                grouping: flag(true),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::TimePicker => {
            let hour = k.int("hour", 14, 0, 23);
            let minute = k.int("minute", 30, 0, 59);
            play!(k, TimePicker::new(hour, minute)
                    .on_hour(Msg::Press, Msg::Press)
                    .on_minute(Msg::Press, Msg::Press);
                label: text("Starts at"),
                hour_12: flag(false),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::PasswordInput => {
            let value = k.text("value", "tide-Lantern-42");
            let revealed = k.flag("revealed", false);
            play!(k, PasswordInput::new(&value)
                    .revealed(revealed)
                    .on_toggle_reveal(k.toggle("revealed"));
                label: text("New password"),
                show_rules: flag(true),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::PhoneInput => {
            let digits = k.text("digits", "4155550134");
            let country = k.index("country", 4);
            let open = k.flag("open", false);
            play!(k, PhoneInput::new(&digits, country)
                    .dropdown_open(open)
                    .on_toggle_dropdown(k.toggle("open"))
                    .on_select_country(k.choose("country"));
                label: text("Mobile"),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::CurrencyInput => {
            let amount = k.text("amount", "1840.50");
            let currency = k.index("currency", 4);
            play!(k, CurrencyInput::new(&amount, currency).on_currency(k.choose("currency"));
                label: text("Transfer"),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::MentionInput => {
            let value = k.text("value", "Ask @ma");
            play!(k, MentionInput::new(&value, &[
                    MentionCandidate::user("mara", "Mara Lind", "Design"),
                    MentionCandidate::user("matteo", "Matteo Rey", "Backend"),
                    MentionCandidate::channel("marketing", "marketing", "12 people"),
                ]);
                focused: flag(true),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::EmojiPicker => {
            let query = k.text("query", "");
            let category = k.pick(
                "category",
                &[
                    EmojiCategory::All,
                    EmojiCategory::Reactions,
                    EmojiCategory::Status,
                    EmojiCategory::Symbols,
                    EmojiCategory::Arrows,
                    EmojiCategory::Shapes,
                ],
            );
            play!(k, EmojiPicker::new(&query)
                .category(category)
                .on_category(k.choose("category"));
            tone: pick(&[
                EmojiTone::Vibrant,
                EmojiTone::Warm,
                EmojiTone::Ocean,
                EmojiTone::Emerald,
                EmojiTone::Rose,
            ]))
        }
        Id::TagInput => {
            let tags = ["rust", "gpu", "wasm"].map(String::from);
            let draft = k.text("draft", "");
            play!(k, TagInput::new(&tags, &draft, Msg::Press, Msg::Pick);
                placeholder: named(&[
                    ("Add a tag", "\"Add a tag\"", "Add a tag"),
                    ("Type and press Enter", "\"Type and press Enter\"", "Type and press Enter"),
                ]),
                max_tags: int(5, 3, 8),
                width: num(340.0, 220.0, 480.0),
                focused: flag(false))
        }
        Id::Select => {
            let selected = k.index("selected", 3);
            let open = k.flag("open", false);
            play!(k, Select::new([
                    SelectOption::new("Frankfurt", k.set("selected", 0)).detail("18 ms"),
                    SelectOption::new("Singapore", k.set("selected", 1)).detail("42 ms"),
                    SelectOption::new("Virginia", k.set("selected", 2)).detail("96 ms"),
                ], Some(selected))
                    .open(open)
                    .on_toggle(k.toggle("open"));
                label: text("Region"),
                width: num(260.0, 180.0, 420.0),
                size: pick(&SIZES),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::MultiSelect => {
            let rust = k.flag("rust", true);
            let swift = k.flag("swift", true);
            let kotlin = k.flag("kotlin", true);
            let open = k.flag("open", false);
            play!(k, MultiSelect::new([
                    MultiSelectOption::new("Rust", rust, k.toggle("rust")),
                    MultiSelectOption::new("Swift", swift, k.toggle("swift")),
                    MultiSelectOption::new("Kotlin", kotlin, k.toggle("kotlin")),
                ], open, k.toggle("open"));
                label: text("Languages"),
                hint: text("Pick as many as you like."),
                max_visible_chips: int(2, 1, 4),
                width: num(320.0, 220.0, 460.0),
                size: pick(&SIZES),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::Combobox => {
            let query = k.text("query", "");
            let selected = k.index("selected", 3);
            let open = k.flag("open", true);
            play!(k, Combobox::new([
                    ComboboxOption::new("Ada Moreno", k.set("selected", 0))
                        .description("Design"),
                    ComboboxOption::new("Ilya Brandt", k.set("selected", 1))
                        .description("Backend"),
                    ComboboxOption::new("June Park", k.set("selected", 2)).badge("New"),
                ], Some(selected), query)
                    .open(open)
                    .on_toggle(k.toggle("open"));
                placeholder: text("Assign to"),
                leading_icon: pick(&[IconKind::User, IconKind::Search, IconKind::Star]),
                width: num(280.0, 200.0, 420.0),
                invalid: flag(false),
                disabled: flag(false))
        }
        Id::ColorPicker => {
            let selected = k.index("selected", 4);
            play!(k, ColorPicker::new([
                    ColorSwatch::new("Coral", Rgba::rgba8(244, 114, 92, 255)),
                    ColorSwatch::new("Amber", Rgba::rgba8(245, 170, 60, 255)),
                    ColorSwatch::new("Fern", Rgba::rgba8(72, 170, 110, 255)),
                    ColorSwatch::new("Lake", Rgba::rgba8(70, 130, 220, 255)),
                ], selected, k.choose("selected"));
                label: text("Cover colour"))
        }
        Id::Calendar => calendar(k),
        Id::DatePicker => {
            let month = k.int("month", 5, 1, 12);
            let day = k.int("day", 14, 1, 28);
            let open = k.flag("open", true);
            play!(k, DatePicker::new(2026, month)
                    .selected_day(Some(day))
                    .open(open)
                    .on_toggle(k.toggle("open"));
                trigger_width: num(240.0, 160.0, 360.0),
                two_months: flag(false))
        }
        Id::DateRangePicker => {
            let month = k.int("month", 5, 1, 12);
            let start = k.int("start", 9, 1, 14);
            let end = k.int("end", 17, 15, 28);
            play!(k, DateRangePicker::new(2026, month, Msg::Pick, Msg::Press, Msg::Press)
                    .range(Some(start), Some(end));
                two_months: flag(true))
        }
        Id::Dropzone => {
            let title = k.text("title", "Drop your receipts");
            let progress = k.num("progress", 0.6, 0.0, 1.0);
            play!(k, Dropzone::new(title, Msg::Press).files([
                DropzoneFile::new("june.pdf", "240 KB").state(AttachmentState::Done),
                DropzoneFile::new("july.pdf", "1.1 MB")
                    .state(AttachmentState::Uploading)
                    .progress(progress),
            ]);
            subtitle: text("PDF or PNG, up to 10 MB"),
            error: named(&[
                ("None", "None::<&str>", None::<&str>),
                ("Too large", "Some(\"video.mov is too large.\")", Some("video.mov is too large.")),
            ]))
        }
        Id::ShortcutInput => {
            let recording = k.flag("recording", false);
            play!(k, ShortcutInput::new(&["⌘", "Shift", "K"])
                    .recording(recording)
                    .on_toggle_record(k.toggle("recording"));
                label: text("Quick search"),
                hint: text("Press the keys you want to use."),
                conflict: named(&[
                    ("None", "None::<&str>", None::<&str>),
                    ("In use", "Some(\"Already used by Find\")", Some("Already used by Find")),
                ]),
                width: num(340.0, 240.0, 460.0),
                disabled: flag(false))
        }
        Id::Questionnaire => questionnaire(k),
        _ => return None,
    })
}

fn input_group(k: &mut Knobs) -> NodeId {
    let value = k.text("value", "");
    let input = InputGroupInput::new(value)
        .placeholder("my-site")
        .build(k.arena, k.theme);
    k.given(
        "input",
        "InputGroupInput::new(value).placeholder(\"my-site\").build(arena, theme)",
    );
    play!(k, InputGroup::new(input);
        leading_text: text("https://"),
        leading_icon: pick(&[IconKind::Globe, IconKind::Link, IconKind::Lock]),
        width: num(340.0, 220.0, 480.0),
        focused: flag(false),
        invalid: flag(false),
        disabled: flag(false))
}

fn calendar(k: &mut Knobs) -> NodeId {
    let month = k.int("month", 5, 1, 12);
    let day = k.int("day", 14, 1, 28);
    let booked = k.flag("booked", false);
    let days: &[u32] = if booked { &[6, 7, 20, 21] } else { &[] };
    k.given("days", if booked { "[6, 7, 20, 21]" } else { "[0; 0]" });
    play!(k, Calendar::new(2026, month)
            .selected_day(Some(day))
            .booked_days(days.iter().copied());
        cell_size: num(36.0, 28.0, 52.0),
        first_day_of_week: named(&[
            ("Monday", "Some(FirstDayOfWeek::Monday)", Some(WEEK_STARTS[0])),
            ("Sunday", "Some(FirstDayOfWeek::Sunday)", Some(WEEK_STARTS[1])),
            ("Saturday", "Some(FirstDayOfWeek::Saturday)", Some(WEEK_STARTS[2])),
        ]),
        calendar_system: pick(&[CalendarSystem::Gregorian, CalendarSystem::Persian]),
        show_week_numbers: flag(false))
}

fn questionnaire(k: &mut Knobs) -> NodeId {
    let step = k.index("step", 3);
    let answer = k.index("answer", 3);
    let multiple = k.flag("multiple", false);
    let actions = [0, 1, 2].map(|i| k.set("answer", i));
    let next = k.step("step", 1);
    let (arena, theme) = (&mut *k.arena, k.theme);
    let progress = QuestionnaireProgress::new(step + 1, 3).build(arena, theme);
    let title = QuestionnaireTitle::new("How big is your team?").build(arena, theme);
    let choices = ["Just me", "2 to 10", "More than 10"];
    let choices: Vec<NodeId> = (0..choices.len())
        .map(|i| {
            QuestionnaireChoice::new(choices[i], answer == i, actions[i])
                .multiple(multiple)
                .build(arena, theme)
        })
        .collect();
    let choices = QuestionnaireChoices::new(choices).build(arena);
    let next = QuestionnaireNext::new(next).build(arena, theme);
    k.given("current", "step + 1");
    k.given(
        "progress",
        "QuestionnaireProgress::new(current, 3).build(arena, theme)",
    );
    k.given(
        "choice",
        "QuestionnaireChoice::new(\"Just me\", answer == 0, Msg::Pick(0)).multiple(multiple)",
    );
    k.note("title, choices, next: QuestionnaireTitle, QuestionnaireChoices, QuestionnaireNext");
    play!(k, Questionnaire::new([progress, title, choices, next]);
        width: num(380.0, 280.0, 520.0),
        bordered: flag(true))
}
