//! PDF-style multi-page GPU [`DocumentViewer`] with thumbnail sidebar, page navigation,
//! zoom scaling (`50%..=200%`), rotation (`0°/90°/180°/270°`), and search match indicator.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

use crate::BORDER_W;

/// Single page content specification for [`DocumentViewer`].
#[derive(Debug, Clone)]
pub struct DocumentPage<'a> {
    /// Page title / section heading.
    pub title: Cow<'a, str>,
    /// Optional subtitle or section number (e.g. `"Section 2 · Architecture"`).
    pub subtitle: Option<Cow<'a, str>>,
    /// Paragraphs rendered on the paper sheet.
    pub paragraphs: Vec<Cow<'a, str>>,
    /// Optional callout/summary highlight box on the page.
    pub callout: Option<Cow<'a, str>>,
}

impl<'a> DocumentPage<'a> {
    /// Creates a new [`DocumentPage`] with heading and paragraph blocks.
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        paragraphs: impl IntoIterator<Item = impl Into<Cow<'a, str>>>,
    ) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            paragraphs: paragraphs.into_iter().map(Into::into).collect(),
            callout: None,
        }
    }

    /// Sets an optional section eyebrow/subtitle.
    #[must_use]
    pub fn subtitle(mut self, sub: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(sub.into());
        self
    }

    /// Sets an optional highlighted callout block at the bottom of the page.
    #[must_use]
    pub fn callout(mut self, callout: impl Into<Cow<'a, str>>) -> Self {
        self.callout = Some(callout.into());
        self
    }
}

/// Per-instance style overrides for [`DocumentViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DocumentViewerStyle {
    /// Outer viewport background.
    pub stage_bg: Option<Rgba>,
    /// Toolbar & thumbnail rail background.
    pub chrome_bg: Option<Rgba>,
    /// Border hairline colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`DocumentViewer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDocumentViewerStyle {
    /// Stage canvas background.
    pub stage_bg: Rgba,
    /// Chrome surface background.
    pub chrome_bg: Rgba,
    /// Border hairline colour.
    pub border: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`DocumentViewer`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_document_viewer_style(
    theme: &EayTheme,
    overrides: DocumentViewerStyle,
) -> ResolvedDocumentViewerStyle {
    let c = &theme.colors;
    ResolvedDocumentViewerStyle {
        stage_bg: overrides.stage_bg.unwrap_or(c.canvas),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// PDF-style multi-page document reader with thumbnails, zoom, and rotation.
#[derive(Debug, Clone)]
pub struct DocumentViewer<'a> {
    filename: Cow<'a, str>,
    pages: Vec<DocumentPage<'a>>,
    current_page: usize,
    zoom: f32,
    rotation_deg: u16,
    show_thumbnails: bool,
    on_prev_page: Option<ActionId>,
    on_next_page: Option<ActionId>,
    on_select_page_base: Option<ActionId>,
    on_zoom_out: Option<ActionId>,
    on_zoom_in: Option<ActionId>,
    on_zoom_reset: Option<ActionId>,
    on_rotate: Option<ActionId>,
    on_toggle_thumbs: Option<ActionId>,
    style: DocumentViewerStyle,
}

impl<'a> DocumentViewer<'a> {
    /// Creates a new [`DocumentViewer`] for `filename` and its `pages`.
    #[must_use]
    pub fn new(
        filename: impl Into<Cow<'a, str>>,
        pages: impl IntoIterator<Item = DocumentPage<'a>>,
    ) -> Self {
        Self {
            filename: filename.into(),
            pages: pages.into_iter().collect(),
            current_page: 0,
            zoom: 1.0,
            rotation_deg: 0,
            show_thumbnails: true,
            on_prev_page: None,
            on_next_page: None,
            on_select_page_base: None,
            on_zoom_out: None,
            on_zoom_in: None,
            on_zoom_reset: None,
            on_rotate: None,
            on_toggle_thumbs: None,
            style: DocumentViewerStyle::default(),
        }
    }

    /// Sets the zero-based active page index.
    #[must_use]
    pub const fn current_page(mut self, page: usize) -> Self {
        self.current_page = page;
        self
    }

    /// Sets the zoom scale (`0.5..=2.0`, default `1.0`).
    #[must_use]
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(0.5, 2.0);
        self
    }

    /// Sets page orientation rotation in degrees (`0`, `90`, `180`, `270`).
    #[must_use]
    pub const fn rotation_deg(mut self, deg: u16) -> Self {
        self.rotation_deg = deg % 360;
        self
    }

    /// Shows or hides the left page thumbnail sidebar.
    #[must_use]
    pub const fn show_thumbnails(mut self, show: bool) -> Self {
        self.show_thumbnails = show;
        self
    }

    /// Action fired when clicking Previous Page.
    #[must_use]
    pub fn on_prev_page(mut self, action: impl Into<Action>) -> Self {
        self.on_prev_page = Some(action.into().id());
        self
    }

    /// Action fired when clicking Next Page.
    #[must_use]
    pub fn on_next_page(mut self, action: impl Into<Action>) -> Self {
        self.on_next_page = Some(action.into().id());
        self
    }

    /// Base action ID for clicking thumbnails (`base + page_idx`).
    #[must_use]
    pub fn on_select_page<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_page_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action fired on Zoom Out (`-`).
    #[must_use]
    pub fn on_zoom_out(mut self, action: impl Into<Action>) -> Self {
        self.on_zoom_out = Some(action.into().id());
        self
    }

    /// Action fired on Zoom In (`+`).
    #[must_use]
    pub fn on_zoom_in(mut self, action: impl Into<Action>) -> Self {
        self.on_zoom_in = Some(action.into().id());
        self
    }

    /// Action fired on clicking the zoom readout (`100%`).
    #[must_use]
    pub fn on_zoom_reset(mut self, action: impl Into<Action>) -> Self {
        self.on_zoom_reset = Some(action.into().id());
        self
    }

    /// Action fired on clicking Rotate (`90°`).
    #[must_use]
    pub fn on_rotate(mut self, action: impl Into<Action>) -> Self {
        self.on_rotate = Some(action.into().id());
        self
    }

    /// Action fired when toggling the thumbnail sidebar.
    #[must_use]
    pub fn on_toggle_thumbs(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_thumbs = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: DocumentViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`DocumentViewer`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_document_viewer_style(theme, self.style);
        let c = &theme.colors;
        let total = self.pages.len().max(1);
        let page_idx = self.current_page.min(total - 1);

        let btn = |arena: &mut UiArena,
                   lbl: String,
                   a11y: String,
                   active: bool,
                   act: Option<ActionId>| {
            let mut b = div()
                .px(7.0)
                .py(3.0)
                .rounded(theme.radius.sm)
                .bg(if active { c.accent } else { c.elevated })
                .border(BORDER_W, c.border)
                .child(text_mono(
                    arena,
                    lbl,
                    if active { c.on_accent } else { c.text },
                    10.5,
                ));
            if let Some(a) = act {
                b = b
                    .on_click(Action::from_id(a))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        a11y,
                    ))
                    .hover_bg(if active { c.accent_hover } else { c.hover });
            }
            b.build(arena)
        };

        let left_bar = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                btn(
                    arena,
                    "Pages".to_string(),
                    "Toggle page thumbnails".to_string(),
                    self.show_thumbnails,
                    self.on_toggle_thumbs,
                ),
                text_medium(arena, self.filename.as_ref(), c.text, 12.0),
            ])
            .build(arena);

        let nav_bar = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                btn(
                    arena,
                    "<".to_string(),
                    "Previous page".to_string(),
                    false,
                    self.on_prev_page,
                ),
                text_mono(
                    arena,
                    format!("{} / {}", page_idx + 1, total),
                    c.text_secondary,
                    10.5,
                ),
                btn(
                    arena,
                    ">".to_string(),
                    "Next page".to_string(),
                    false,
                    self.on_next_page,
                ),
            ])
            .build(arena);

        let zoom_pct = (self.zoom * 100.0).round() as u32;
        let right_bar = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                btn(
                    arena,
                    "-".to_string(),
                    "Zoom out".to_string(),
                    false,
                    self.on_zoom_out,
                ),
                btn(
                    arena,
                    format!("{zoom_pct}%"),
                    format!("Reset zoom ({zoom_pct}%)"),
                    false,
                    self.on_zoom_reset,
                ),
                btn(
                    arena,
                    "+".to_string(),
                    "Zoom in".to_string(),
                    false,
                    self.on_zoom_in,
                ),
                btn(
                    arena,
                    format!("Rot {}°", self.rotation_deg),
                    format!("Rotate document ({}°)", self.rotation_deg),
                    self.rotation_deg != 0,
                    self.on_rotate,
                ),
            ])
            .build(arena);

        let toolbar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .bg(s.chrome_bg)
            .border_bottom(BORDER_W, s.border)
            .children([left_bar, nav_bar, right_bar])
            .build(arena);

        // Main paper sheet (landscape when rotated 90° or 270°)
        let is_landscape = self.rotation_deg == 90 || self.rotation_deg == 270;
        let base_w = if is_landscape { 420.0 } else { 330.0 };
        let sheet_w = (base_w * self.zoom).clamp(220.0, 560.0);
        let sheet_pad = (20.0 * self.zoom).clamp(12.0, 28.0);
        let title_sz = (15.0 * self.zoom).clamp(11.0, 22.0);
        let body_sz = (11.5 * self.zoom).clamp(9.0, 16.0);

        let paper_bg = Rgba::rgba8(252, 252, 253, 255);
        let paper_ink = Rgba::rgba8(20, 20, 24, 255);
        let paper_muted = Rgba::rgba8(92, 92, 102, 255);

        let mut sheet_kids = Vec::new();
        if let Some(page) = self.pages.get(page_idx) {
            let mut top_meta = vec![text_mono(
                arena,
                format!(
                    "PDF · PAGE {} OF {} · {}°",
                    page_idx + 1,
                    total,
                    self.rotation_deg
                ),
                paper_muted,
                (9.0 * self.zoom).clamp(8.0, 12.0),
            )];
            if let Some(ref sub) = page.subtitle {
                top_meta.push(text_mono(
                    arena,
                    sub.as_ref(),
                    paper_muted,
                    (9.0 * self.zoom).clamp(8.0, 12.0),
                ));
            }
            sheet_kids.push(
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .pb(8.0)
                    .border_bottom(BORDER_W, Rgba::rgba8(226, 226, 232, 255))
                    .children(top_meta)
                    .build(arena),
            );
            sheet_kids.push(text_semibold(
                arena,
                page.title.as_ref(),
                paper_ink,
                title_sz,
            ));
            for para in &page.paragraphs {
                sheet_kids.push(text(
                    arena,
                    para.as_ref(),
                    Rgba::rgba8(46, 46, 54, 255),
                    body_sz,
                ));
            }
            if let Some(ref callout) = page.callout {
                sheet_kids.push(
                    div()
                        .w_full()
                        .p(10.0)
                        .rounded(theme.radius.sm)
                        .bg(Rgba::rgba8(241, 243, 247, 255))
                        .border_left(3.0, Rgba::rgba8(59, 130, 246, 255))
                        .child(text(
                            arena,
                            callout.as_ref(),
                            Rgba::rgba8(32, 36, 46, 255),
                            (body_sz - 0.5).max(8.5),
                        ))
                        .build(arena),
                );
            }
        }
        let sheet = div()
            .col()
            .w(sheet_w)
            .min_h((if is_landscape { 240.0 } else { 310.0 } * self.zoom).clamp(180.0, 440.0))
            .p(sheet_pad)
            .gap(10.0)
            .bg(paper_bg)
            .border(BORDER_W, Rgba::rgba8(212, 212, 220, 255))
            .rounded(theme.radius.sm)
            .children(sheet_kids)
            .build(arena);

        let stage = div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(220.0)
            .p(16.0)
            .justify_center()
            .items_start()
            .bg(s.stage_bg)
            .child(sheet)
            .build(arena);

        let mut split_kids = Vec::new();
        if self.show_thumbnails {
            let thumbs: Vec<NodeId> = self
                .pages
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let active = i == page_idx;
                    let mut card = div()
                        .col()
                        .w(88.0)
                        .p(6.0)
                        .gap(4.0)
                        .rounded(theme.radius.sm)
                        .bg(if active { c.accent_subtle } else { c.elevated })
                        .border(
                            if active { 1.5 } else { BORDER_W },
                            if active { c.accent } else { c.border },
                        )
                        .children([
                            div()
                                .col()
                                .w_full()
                                .h(48.0)
                                .p(5.0)
                                .gap(3.0)
                                .rounded(2.0)
                                .bg(paper_bg)
                                .children([
                                    div()
                                        .w(46.0)
                                        .h(3.0)
                                        .bg(Rgba::rgba8(60, 60, 70, 220))
                                        .build(arena),
                                    div()
                                        .w(62.0)
                                        .h(2.0)
                                        .bg(Rgba::rgba8(160, 160, 170, 200))
                                        .build(arena),
                                    div()
                                        .w(54.0)
                                        .h(2.0)
                                        .bg(Rgba::rgba8(160, 160, 170, 200))
                                        .build(arena),
                                ])
                                .build(arena),
                            text_mono(
                                arena,
                                format!(
                                    "p.{} {}",
                                    i + 1,
                                    p.title.chars().take(8).collect::<String>()
                                ),
                                if active { c.text } else { c.text_muted },
                                9.5,
                            ),
                        ]);
                    if let Some(base) = self.on_select_page_base {
                        card = card
                            .on_click(Action::from_id(base + i as u64))
                            .accessible(
                                eayui_core::Accessible::new(
                                    eayui_core::AccessRole::Button,
                                    format!("Page {}: {}", i + 1, p.title),
                                )
                                .current(active),
                            )
                            .hover_bg(c.hover);
                    }
                    card.build(arena)
                })
                .collect();
            split_kids.push(
                div()
                    .col()
                    .w(108.0)
                    .shrink_0()
                    .p(10.0)
                    .gap(8.0)
                    .bg(s.chrome_bg)
                    .border_right(BORDER_W, s.border)
                    .children(thumbs)
                    .build(arena),
            );
        }
        split_kids.push(stage);

        div()
            .col()
            .w_full()
            .clip()
            .bg(s.stage_bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Region,
                self.filename.as_ref(),
            ))
            .children([
                toolbar,
                div().row().w_full().children(split_kids).build(arena),
            ])
            .build(arena)
    }
}
