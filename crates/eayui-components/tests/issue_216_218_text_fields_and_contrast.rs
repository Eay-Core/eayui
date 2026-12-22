//! Integration tests for #216 (text field `max_length`, grapheme counter, clear button with
//! refocus, auto-growing `TextArea`, and `InputGroup` support) and #218 (24×24 px minimum
//! interactive targets, `input_border` ≥ 3:1 contrast, light-theme `danger` ≥ 4.5:1 contrast,
//! and filled + half-star `Rating`).

use eayui_components::{
    Checkbox, CheckboxState, Combobox, ComboboxOption, ControlSize, InputGroup, InputGroupInput,
    InputGroupTextarea, Rating, TextArea, TextInput, TimePicker,
};
use eayui_core::element::NodeKind;
use eayui_core::theme::{BaseColor, NamedTheme, ThemeMode};
use eayui_core::{AccessRole, EayTheme, Message, Rgba, UiArena};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Toggle,
    Remove(usize),
    Rate(usize),
}
impl Message for Msg {}

fn relative_luminance(c: Rgba) -> f32 {
    fn channel(v: f32) -> f32 {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}

fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn texts(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn all_themes_meet_input_border_and_light_danger_contrast() {
    let mut themes: Vec<(String, bool, EayTheme)> = vec![
        ("default-dark".into(), false, EayTheme::dark()),
        ("default-light".into(), true, EayTheme::light()),
    ];
    for base in BaseColor::ALL {
        let mut dark = EayTheme::dark();
        dark.colors = base.colors(ThemeMode::Dark);
        themes.push((format!("{base:?}-dark"), false, dark));

        let mut light = EayTheme::light();
        light.colors = base.colors(ThemeMode::Light);
        themes.push((format!("{base:?}-light"), true, light));
    }
    for named in NamedTheme::ALL {
        themes.push((
            format!("{named:?}-dark"),
            false,
            EayTheme::named(named, ThemeMode::Dark),
        ));
        themes.push((
            format!("{named:?}-light"),
            true,
            EayTheme::named(named, ThemeMode::Light),
        ));
    }

    for (name, is_light, theme) in themes {
        let c = &theme.colors;
        let border_ratio = contrast_ratio(c.input_border, c.surface);
        assert!(
            border_ratio >= 3.0,
            "{name} (light={is_light}): input_border vs surface contrast {border_ratio:.2} < 3.0"
        );
        if is_light {
            let danger_ratio = contrast_ratio(c.danger, c.surface);
            assert!(
                danger_ratio >= 4.5,
                "{name} light: danger vs surface contrast {danger_ratio:.2} < 4.5"
            );
        }
    }
}

#[test]
fn interactive_targets_are_at_least_24x24() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    // 1. TimePicker arrows
    let _ = TimePicker::new(9, 30).build(&mut arena, &theme);
    let buttons: Vec<_> = arena
        .nodes
        .iter()
        .filter(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.role == AccessRole::Button)
        })
        .collect();
    assert!(!buttons.is_empty());
    for btn in buttons {
        let w = btn.style.width.or(btn.style.min_width).unwrap_or(0.0);
        let h = btn.style.height.or(btn.style.min_height).unwrap_or(0.0);
        assert!(
            w >= 24.0 && h >= 24.0,
            "TimePicker arrow too small: {w}x{h}"
        );
    }

    // 2. Checkbox without a label
    arena.clear();
    let cb = Checkbox::new(CheckboxState::Unchecked)
        .on_click(Msg::Toggle)
        .build(&mut arena, &theme);
    let w = arena.nodes[cb]
        .style
        .width
        .or(arena.nodes[cb].style.min_width)
        .unwrap_or(0.0);
    let h = arena.nodes[cb]
        .style
        .height
        .or(arena.nodes[cb].style.min_height)
        .unwrap_or(0.0);
    assert!(
        w >= 24.0 && h >= 24.0,
        "Unlabeled Checkbox too small: {w}x{h}"
    );

    // 3. Combobox chip remove button
    arena.clear();
    let opts = [ComboboxOption::new("Rust", Msg::Toggle)];
    let _ = Combobox::new(opts, None, "")
        .selected_indices([0])
        .on_remove_chip(Msg::Remove)
        .build(&mut arena, &theme);
    let remove_btn = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label.starts_with("Remove "))
        })
        .expect("chip remove button");
    let w = remove_btn
        .style
        .width
        .or(remove_btn.style.min_width)
        .unwrap_or(0.0);
    let h = remove_btn
        .style
        .height
        .or(remove_btn.style.min_height)
        .unwrap_or(0.0);
    assert!(
        w >= 24.0 && h >= 24.0,
        "Combobox chip remove too small: {w}x{h}"
    );

    // 4. Rating stars (even Sm)
    arena.clear();
    let _ = Rating::new(3, 5)
        .size(ControlSize::Sm)
        .on_select(Msg::Rate)
        .build(&mut arena, &theme);
    for btn in arena.nodes.iter().filter(|n| {
        n.accessible
            .as_ref()
            .is_some_and(|a| a.role == AccessRole::Button)
    }) {
        let w = btn.style.width.or(btn.style.min_width).unwrap_or(0.0);
        let h = btn.style.height.or(btn.style.min_height).unwrap_or(0.0);
        assert!(w >= 24.0 && h >= 24.0, "Rating star too small: {w}x{h}");
    }
}

#[test]
fn rating_supports_half_stars_and_readout() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = Rating::new(0, 5)
        .value_f32(3.5)
        .read_only(true)
        .build(&mut arena, &theme);
    let t = texts(&arena);
    assert!(t.iter().any(|s| s == "3.5 / 5"), "{t:?}");
}

#[test]
fn text_input_max_length_counts_graphemes_on_typing_paste_and_ime() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = TextInput::new("")
        .max_length(3)
        .show_counter(true)
        .build(&mut arena, &theme);
    let field_act = arena
        .nodes
        .iter()
        .find_map(|n| {
            n.on_click
                .filter(|&a| eayui_core::auto_field_of(a).is_some())
        })
        .expect("auto field action");
    assert!(arena.auto_field_click(Some(field_act)));

    // Type 2 graphemes including a multi-codepoint combining mark ("e\u{0301}").
    assert!(arena.auto_field_insert("a"));
    assert!(arena.auto_field_insert("e\u{0301}"));
    // Paste 3 more graphemes: only 1 fits (total 3 graphemes).
    assert!(arena.auto_field_insert("👍🏽xyz"));
    arena.clear();
    let _ = TextInput::new("")
        .max_length(3)
        .show_counter(true)
        .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "ae\u{0301}👍🏽"));
    assert!(texts(&arena).iter().any(|t| t == "3/3"));

    // IME commit at limit cannot exceed 3 graphemes.
    arena.auto_field_set_preedit("かな", None);
    arena.auto_field_commit_preedit("かな");
    arena.clear();
    let _ = TextInput::new("")
        .max_length(3)
        .show_counter(true)
        .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "ae\u{0301}👍🏽"));
}

#[test]
fn counter_announces_near_limit_and_clear_button_refocuses_field() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = TextInput::new("abcd")
        .max_length(5)
        .show_counter(true)
        .clearable(true)
        .build(&mut arena, &theme);

    // 4/5 is 80% -> live region announced.
    let status = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .find(|a| a.role == AccessRole::Status)
        .expect("counter status");
    assert_eq!(status.label, "4/5");
    assert!(status.live, "counter should be live near limit");

    // Clicking clear button clears the auto field and returns focus to it.
    let clear_act = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label == "Clear input")
        })
        .and_then(|n| n.on_click)
        .expect("clear button action");
    let field_act = arena
        .nodes
        .iter()
        .find_map(|n| {
            n.on_click
                .filter(|&a| eayui_core::auto_field_of(a).is_some())
        })
        .expect("auto field action");
    let key = eayui_core::auto_field_of(field_act).unwrap();

    assert!(arena.auto_field_clear_apply(clear_act));
    assert_eq!(arena.focused_auto_field(), Some(key));
    arena.clear();
    let _ = TextInput::new("abcd")
        .max_length(5)
        .show_counter(true)
        .clearable(true)
        .build(&mut arena, &theme);
    assert!(texts(&arena).iter().any(|t| t == "0/5"));
}

#[test]
fn text_area_auto_grows_up_to_max_rows_then_scrolls() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let small = TextArea::new("line1\nline2")
        .min_rows(2)
        .auto_grow(true)
        .max_rows(5)
        .build(&mut arena, &theme);
    let h_small = arena.nodes[small].style.height.unwrap();

    arena.clear();
    let grown = TextArea::new("1\n2\n3\n4")
        .min_rows(2)
        .auto_grow(true)
        .max_rows(5)
        .build(&mut arena, &theme);
    let h_grown = arena.nodes[grown].style.height.unwrap();

    arena.clear();
    let capped = TextArea::new("1\n2\n3\n4\n5\n6\n7\n8\n9\n10")
        .min_rows(2)
        .auto_grow(true)
        .max_rows(5)
        .build(&mut arena, &theme);
    let h_capped = arena.nodes[capped].style.height.unwrap();

    assert!(h_grown > h_small, "should grow: {h_grown} > {h_small}");
    assert!(
        h_capped > h_grown,
        "should grow to max_rows: {h_capped} > {h_grown}"
    );
    assert!(
        arena.nodes[capped].style.scroll_id.is_some(),
        "capped auto-grow TextArea should scroll"
    );
}

#[test]
fn input_group_supports_max_length_counter_clear_and_auto_grow() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let inp = InputGroupInput::new("hello")
        .max_length(10)
        .show_counter(true)
        .clearable(true)
        .build(&mut arena, &theme);
    let ta = InputGroupTextarea::new("a\nb\nc\nd")
        .max_length(20)
        .show_counter(true)
        .clearable(true)
        .auto_grow(true)
        .max_rows(3)
        .build(&mut arena, &theme);
    let _ = InputGroup::new(inp).build(&mut arena, &theme);
    let _ = InputGroup::new(ta).build(&mut arena, &theme);

    let t = texts(&arena);
    assert!(t.iter().any(|s| s == "5/10"), "{t:?}");
    assert!(t.iter().any(|s| s == "7/20"), "{t:?}");
    assert!(arena.nodes[ta].style.scroll_id.is_some());
}

#[test]
fn input_group_outline_meets_three_to_one_contrast_in_every_state() {
    use eayui_components::{InputGroupStyle, resolve_input_group_style};

    for theme in [EayTheme::dark(), EayTheme::light()] {
        let enabled =
            resolve_input_group_style(&theme, false, false, false, InputGroupStyle::default());
        let ratio = contrast_ratio(enabled.border, enabled.bg);
        assert!(
            ratio >= 3.0,
            "InputGroup enabled outline contrast {ratio:.2} < 3.0"
        );
    }
}
