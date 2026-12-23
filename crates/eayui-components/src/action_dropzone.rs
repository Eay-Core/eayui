//! Interactive drag-and-drop file [`Dropzone`] card with validation limits and
//! [`Attachment`]-based selected file list.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, DroppedFile, EayTheme, NodeId, UiArena, div, text,
    text_semibold,
};

use crate::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentState, AttachmentTitle, BORDER_W, Button, ButtonVariant,
    ControlSize, Icon, IconKind, ProgressBar,
};

/// File type, size, and count limits shared between drag-and-drop and file-dialog picks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DropzoneLimits {
    /// Allowed lowercase extensions without leading dot (empty = allow all).
    pub allowed_extensions: Vec<String>,
    /// Maximum file size in bytes (`None` = unlimited).
    pub max_bytes: Option<u64>,
    /// Maximum number of files (`None` = unlimited).
    pub max_files: Option<usize>,
}

impl DropzoneLimits {
    /// Creates an unconstrained [`DropzoneLimits`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Restricts accepted files to `extensions` (e.g. `["png", "jpg"]`).
    #[must_use]
    pub fn extensions(mut self, extensions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_extensions = extensions
            .into_iter()
            .map(|e| e.into().trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        self
    }

    /// Sets the maximum file size in bytes.
    #[must_use]
    pub const fn max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = Some(max_bytes);
        self
    }

    /// Sets the maximum total number of files.
    #[must_use]
    pub const fn max_files(mut self, max_files: usize) -> Self {
        self.max_files = Some(max_files);
        self
    }

    /// Validates one [`DroppedFile`] (from drag-and-drop or a file dialog) against the limits.
    ///
    /// # Errors
    /// Returns a human-readable error message when count, extension, or size exceeds limits.
    pub fn validate(&self, existing_count: usize, file: &DroppedFile) -> Result<(), String> {
        if let Some(max) = self.max_files
            && existing_count >= max
        {
            return Err(format!("Maximum of {max} file(s) allowed."));
        }
        if !self.allowed_extensions.is_empty() {
            let ext = file.extension().unwrap_or_default();
            if !self
                .allowed_extensions
                .iter()
                .any(|allowed| allowed == &ext)
            {
                return Err(format!(
                    "File type '.{ext}' is not supported (allowed: {}).",
                    self.allowed_extensions.join(", ")
                ));
            }
        }
        if let (Some(max), Some(size)) = (self.max_bytes, file.size_bytes())
            && size > max
        {
            return Err(format!(
                "'{}' exceeds the maximum size of {max} bytes.",
                file.name()
            ));
        }
        Ok(())
    }
}

/// One selected file rendered inside [`Dropzone`] using [`Attachment`].
#[derive(Debug, Clone)]
pub struct DropzoneFile<'a> {
    /// Display filename.
    pub name: Cow<'a, str>,
    /// Supporting size or status label.
    pub description: Cow<'a, str>,
    /// Upload lifecycle state.
    pub state: AttachmentState,
    /// Optional upload progress (`0.0..=1.0`).
    pub progress: Option<f32>,
    /// Optional remove button action.
    pub on_remove: Option<ActionId>,
}

impl<'a> DropzoneFile<'a> {
    /// Creates a new [`DropzoneFile`] entry.
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>, description: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            state: AttachmentState::Done,
            progress: None,
            on_remove: None,
        }
    }

    /// Sets the upload lifecycle [`AttachmentState`].
    #[must_use]
    pub const fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Sets an upload progress ratio (`0.0..=1.0`).
    #[must_use]
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress.clamp(0.0, 1.0));
        self
    }

    /// Attaches a remove button action.
    #[must_use]
    pub fn on_remove(mut self, action: impl Into<Action>) -> Self {
        self.on_remove = Some(action.into().id());
        self
    }
}

/// Interactive drag-and-drop file dropzone card with dashed-look border, keyboard-accessible
/// browse trigger (click, Enter, and Space), error banner, and [`Attachment`] file list.
#[derive(Debug, Clone)]
pub struct Dropzone<'a> {
    title: Cow<'a, str>,
    subtitle: Cow<'a, str>,
    on_browse: ActionId,
    error: Option<Cow<'a, str>>,
    files: Vec<DropzoneFile<'a>>,
    zone: Option<u64>,
}

impl<'a> Dropzone<'a> {
    /// Creates a new [`Dropzone`] card.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_browse: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            subtitle: Cow::Borrowed("PNG, JPG, WGSL, or JSON up to 25 MB"),
            on_browse: on_browse.into().id(),
            error: None,
            files: Vec::new(),
            zone: None,
        }
    }

    /// Sets the supported-formats hint below `title`.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// Displays a validation error below the dropzone.
    #[must_use]
    pub fn error(mut self, error: Option<impl Into<Cow<'a, str>>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Lists selected files with optional progress bars and remove buttons using [`Attachment`].
    #[must_use]
    pub fn files(mut self, files: impl IntoIterator<Item = DropzoneFile<'a>>) -> Self {
        self.files = files.into_iter().collect();
        self
    }

    /// Names this area, so that `EayApp::on_file_drop_in` can tell which one received a file.
    ///
    /// Without a name it is the id of the browse action, so areas that share that action also
    /// share their name and highlight together.
    #[must_use]
    pub const fn zone(mut self, zone: u64) -> Self {
        self.zone = Some(zone);
        self
    }

    /// Emits the dropzone card (and optional error + file list) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let browse_label = arena.locale.strings.browse_files.clone();
        let remove_label = arena.locale.strings.remove.clone();

        let emblem = div()
            .row()
            .w(40.0)
            .h(40.0)
            .items_center()
            .justify_center()
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.full)
            .child(
                Icon::new(IconKind::Plus)
                    .size(16.0)
                    .color(c.text_secondary)
                    .build(arena, theme),
            )
            .build(arena);
        let btn = Button::new(browse_label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_browse))
            .build(arena, theme);

        // Highlight while files dragged from the OS hover over this card.
        let zone = self.zone.unwrap_or(self.on_browse);
        let (bg, border) = if self.error.is_some() {
            (c.danger.with_alpha(0.06), c.danger)
        } else if arena.files_over(zone) {
            (c.accent.with_alpha(0.08), c.accent)
        } else {
            (c.surface, c.border_strong)
        };
        // Role Button + on_click activates on click, Enter, and Space.
        let card = div()
            .col()
            .w_full()
            .items_center()
            .justify_center()
            .gap(theme.space.xs)
            .p(theme.space.xl)
            .bg(bg)
            .hover_bg(c.elevated)
            .border(BORDER_W, border)
            .rounded(theme.radius.lg)
            .on_click(Action::from_id(self.on_browse))
            .accessible(Accessible::new(AccessRole::Button, self.title.as_ref()))
            .children([
                emblem,
                text_semibold(arena, self.title, c.text, theme.type_scale.small),
                text(arena, self.subtitle, c.text_muted, theme.type_scale.caption),
                btn,
            ])
            .build(arena);
        arena.file_zone(zone, card);

        if self.error.is_none() && self.files.is_empty() {
            return card;
        }

        let mut parts = vec![card];
        if let Some(err) = self.error {
            parts.push(
                div()
                    .row()
                    .w_full()
                    .accessible(Accessible::new(AccessRole::Alert, err.as_ref()).live(true))
                    .child(text(arena, err, c.danger, theme.type_scale.small))
                    .build(arena),
            );
        }
        for file in self.files {
            let media = AttachmentMedia::icon(IconKind::File).build(arena, theme);
            let title = AttachmentTitle::new(file.name.clone()).build(arena, theme);
            let desc = AttachmentDescription::new(file.description).build(arena, theme);
            let mut content_nodes = vec![title, desc];
            if let Some(p) = file.progress {
                content_nodes.push(ProgressBar::new(160.0, p).build(arena, theme));
            }
            let content = AttachmentContent::new()
                .children(content_nodes)
                .build(arena, theme);
            let mut att = Attachment::new(file.name)
                .state(file.state)
                .media(media)
                .content(content);
            if let Some(rm) = file.on_remove {
                let rm_btn = AttachmentAction::icon(IconKind::Close, Action::from_id(rm))
                    .aria_label(remove_label.clone())
                    .build(arena, theme);
                let actions = AttachmentActions::new([rm_btn]).build(arena, theme);
                att = att.actions(actions);
            }
            parts.push(att.build(arena, theme));
        }

        div()
            .col()
            .w_full()
            .gap(theme.space.sm)
            .children(parts)
            .build(arena)
    }
}
