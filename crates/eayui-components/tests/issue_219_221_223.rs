//! Integration tests for:
//! - #219: Locale, built-in UI strings, Bahasa Indonesia, date/number formatting, and RTL
//! - #221: `Form` and `FormState` with validation, focus-on-error, submit progress, and reset
//! - #223: File dialog requests, `DropzoneLimits`, and `Dropzone` with `Attachment` file list

use eayui_components::{
    AttachmentState, Dropzone, DropzoneFile, DropzoneLimits, Form, FormRule, FormState, Toast,
    ToastManager, ToastSpec,
};
use eayui_core::element::NodeKind;
use eayui_core::{
    AccessRole, Action, DateOrder, DroppedFile, EayTheme, FileDialogKind, FileDialogRequest,
    Locale, NodeId, UiArena, UiDirection, UiMount,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Msg {
    Submit,
    FocusEmail,
    FocusAge,
    Browse,
    RemoveFile(usize),
    DismissToast(u64),
}

impl eayui_core::Message for Msg {}

fn collect_text(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

fn find_role(arena: &UiArena, root: NodeId, role: AccessRole) -> Option<String> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &arena.nodes[id];
        if let Some(info) = &node.accessible
            && info.role == role
        {
            return Some(info.label.clone());
        }
        stack.extend(node.children.iter().rev().copied());
    }
    None
}

// ---- #219: Locale, i18n, date/number formatting, RTL ---------------------

#[test]
fn locale_en_and_id_format_dates_numbers_and_weekdays() {
    let en = Locale::en();
    assert_eq!(en.month_name(12), "December");
    assert_eq!(en.weekday_short(0), "Su");
    assert_eq!(en.first_day_of_week, 0);
    assert_eq!(en.format_date(2026, 12, 22), "Dec 22, 2026");
    assert_eq!(en.format_int(1_234_567), "1,234,567");
    assert_eq!(en.format_number(12_345.67, 2), "12,345.67");
    assert!(!en.is_rtl());

    let id = Locale::id();
    assert_eq!(id.month_name(12), "Desember");
    assert_eq!(id.month_short(8), "Agu");
    assert_eq!(id.weekday_short(1), "Sen");
    assert_eq!(id.first_day_of_week, 1);
    assert_eq!(id.format_date(2026, 12, 22), "22 Des 2026");
    assert_eq!(id.format_int(1_234_567), "1.234.567");
    assert_eq!(id.format_number(12_345.67, 2), "12.345,67");

    let mut ymd = Locale::en();
    ymd.date_order = DateOrder::Ymd;
    assert_eq!(ymd.format_date(2026, 3, 5), "2026-03-05");

    let rtl = Locale::en().with_direction(UiDirection::Rtl);
    assert!(rtl.is_rtl());
}

#[test]
fn indonesian_locale_replaces_builtin_strings_without_english_leakage() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.locale = Locale::id();

    let dz = Dropzone::new("Unggah", Msg::Browse).build(&mut arena, &theme);
    assert_eq!(
        find_role(&arena, dz, AccessRole::Button).as_deref(),
        Some("Unggah")
    );
    let texts = collect_text(&arena);
    assert!(texts.iter().any(|t| t == "Pilih Berkas"));
    assert!(!texts.iter().any(|t| t == "Browse Files"));

    let mut arena = UiArena::default();
    arena.locale = Locale::id();
    let _ = Form::new(Msg::Submit).build(&mut arena, &theme);
    let form_texts = collect_text(&arena);
    assert!(form_texts.iter().any(|t| t == "Kirim"));
    assert!(!form_texts.iter().any(|t| t == "Submit"));

    let mut arena = UiArena::default();
    arena.locale = Locale::id();
    let toast = Toast::new("Tersimpan", "Perubahan disimpan")
        .on_dismiss(Msg::DismissToast(1))
        .build(&mut arena, &theme);
    assert_eq!(
        find_role(&arena, toast, AccessRole::Button).as_deref(),
        Some("Tutup")
    );

    let mut arena = UiArena::default();
    arena.locale = Locale::id();
    let mut mgr = ToastManager::default();
    mgr.push(ToastSpec::new("Halo"));
    let layer = mgr
        .view(&mut arena, &theme, Msg::DismissToast)
        .expect("layer");
    assert_eq!(
        find_role(&arena, layer, AccessRole::Region).as_deref(),
        Some("Notifikasi")
    );
}

// ---- #221: Form & FormState ----------------------------------------------

#[test]
fn form_state_tracks_rules_blur_live_updates_cross_rules_async_and_reset() {
    let mut form = FormState::new()
        .field(
            "email",
            "",
            vec![
                FormRule::required("Email is required"),
                FormRule::email("Invalid email"),
            ],
        )
        .field(
            "age",
            "20",
            vec![FormRule::range(18.0, 99.0, "Age must be 18..99")],
        )
        .field(
            "password",
            "",
            vec![FormRule::min_len(6, "At least 6 chars")],
        )
        .field("confirm", "", vec![])
        .cross_rule(|f| {
            if f.value("password") != f.value("confirm") {
                Some(("confirm".into(), "Passwords must match".into()))
            } else {
                None
            }
        });

    form.bind_focus("email", Msg::FocusEmail);
    form.bind_focus("age", Msg::FocusAge);

    // Before blur or submit, errors are hidden.
    assert_eq!(form.error("email"), None);
    assert!(!form.has_unsaved_changes());

    // Blur reveals the error; typing updates it live.
    form.blur("email");
    assert_eq!(form.error("email"), Some("Email is required"));
    form.set_value("email", "bad");
    assert!(form.has_unsaved_changes());
    assert_eq!(form.error("email"), Some("Invalid email"));
    form.set_value("email", "ada@example.com");
    assert_eq!(form.error("email"), None);

    // Async validation error appears immediately and clears on edit.
    form.set_async_error("email", Some("Email already taken".into()));
    assert_eq!(form.error("email"), Some("Email already taken"));
    form.set_value("email", "ada2@example.com");
    assert_eq!(form.error("email"), None);

    // Invalid submit focuses the first errored field.
    let mut arena = UiArena::default();
    form.set_value("age", "12");
    assert!(!form.submit(&mut arena));
    assert_eq!(
        arena.keyboard_focus_action,
        Some(Action::from(Msg::FocusAge).id())
    );
    assert!(!form.is_submitting());

    // Fix remaining fields and submit -> blocks double-submit until finish_submit.
    form.set_value("age", "25");
    form.set_value("password", "secret123");
    form.set_value("confirm", "secret123");
    assert!(form.submit(&mut arena));
    assert!(form.is_submitting());
    assert!(
        !form.submit(&mut arena),
        "second submit is blocked while in flight"
    );

    form.finish_submit();
    assert!(!form.is_submitting());

    // Reset restores initial values and clears dirty/touched/errors.
    form.reset();
    assert_eq!(form.value("email"), "");
    assert_eq!(form.value("age"), "20");
    assert!(!form.has_unsaved_changes());
    assert!(!form.touched("email"));
}

#[test]
fn form_widget_mounts_and_shows_progress_while_submitting() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let _ = Form::new(Msg::Submit)
        .submitting(true)
        .mount(&mut arena, &theme);
    let texts = collect_text(&arena);
    assert!(texts.iter().any(|t| t == "Submitting…"));
}

// ---- #223: File dialogs & Dropzone ---------------------------------------

#[test]
fn file_dialog_requests_and_dropzone_limits_validate_consistently() {
    let req = FileDialogRequest::open_files()
        .title("Pick images")
        .filter("Images", ["PNG", ".jpg"]);
    assert_eq!(req.kind, FileDialogKind::OpenFiles);
    assert_eq!(req.filters[0].extensions, vec!["png", "jpg"]);

    let save = FileDialogRequest::save_file(Some("out.txt"), b"hello".to_vec());
    assert!(matches!(save.kind, FileDialogKind::SaveFile { .. }));

    let limits = DropzoneLimits::new()
        .extensions(["png", "jpg"])
        .max_bytes(1024)
        .max_files(2);

    let ok_file = DroppedFile::from_bytes_raw("photo.png", vec![0u8; 512]);
    assert!(limits.validate(0, &ok_file).is_ok());

    let bad_ext = DroppedFile::from_bytes_raw("script.sh", vec![0u8; 10]);
    assert!(limits.validate(0, &bad_ext).is_err());

    let too_big = DroppedFile::from_bytes_raw("huge.jpg", vec![0u8; 2048]);
    assert!(limits.validate(0, &too_big).is_err());

    assert!(limits.validate(2, &ok_file).is_err(), "exceeds max_files");
}

#[test]
fn dropzone_renders_error_and_attachment_files_with_progress_and_remove() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let root = Dropzone::new("Upload assets", Msg::Browse)
        .error(Some("File type '.sh' is not supported."))
        .files([DropzoneFile::new("logo.png", "512 B")
            .state(AttachmentState::Uploading)
            .progress(0.5)
            .on_remove(Msg::RemoveFile(0))])
        .build(&mut arena, &theme);

    assert_eq!(
        find_role(&arena, root, AccessRole::Alert).as_deref(),
        Some("File type '.sh' is not supported.")
    );
    let texts = collect_text(&arena);
    assert!(texts.iter().any(|t| t == "logo.png"));
    assert!(texts.iter().any(|t| t == "512 B"));
}
