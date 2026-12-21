use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, UiArena, div,
    text_medium,
};

use crate::{BORDER_W, Icon, IconKind};

/// Returns the chevron glyph for an [`AccordionItem`] (`"v"` expanded, `">"` collapsed).
#[must_use]
pub const fn accordion_chevron(expanded: bool) -> &'static str {
    if expanded { "v" } else { ">" }
}

/// A single collapsible section in an [`Accordion`].
#[derive(Debug, Clone)]
pub struct AccordionItem<'a> {
    /// Section header title.
    pub title: Cow<'a, str>,
    /// Whether this section is currently expanded.
    pub expanded: bool,
    /// Action dispatched when the header trigger is clicked.
    pub on_toggle: ActionId,
    /// Body content node displayed when `expanded == true`.
    pub body: Option<NodeId>,
}

impl<'a> AccordionItem<'a> {
    /// Creates a new [`AccordionItem`].
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        expanded: bool,
        on_toggle: impl Into<Action>,
    ) -> Self {
        Self {
            title: title.into(),
            expanded,
            on_toggle: on_toggle.into().id(),
            body: None,
        }
    }

    /// Attaches the body [`NodeId`] displayed when expanded.
    #[must_use]
    pub fn body(mut self, body: NodeId) -> Self {
        self.body = Some(body);
        self
    }
}

/// Per-instance style overrides for [`Accordion`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AccordionStyle {
    /// Override section background fill colour.
    pub bg: Option<Rgba>,
    /// Override header hover background colour.
    pub header_hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override header title text colour.
    pub header_fg: Option<Rgba>,
    /// Override chevron indicator colour.
    pub chevron_fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override gap between sections in logical pixels.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Accordion`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAccordionStyle {
    /// Section surface background colour.
    pub bg: Rgba,
    /// Header hover background colour.
    pub header_hover_bg: Rgba,
    /// Section border colour.
    pub border: Rgba,
    /// Header title colour.
    pub header_fg: Rgba,
    /// Chevron glyph colour.
    pub chevron_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Gap between sections in logical pixels.
    pub gap: f32,
}

/// Pure style-resolution function for [`Accordion`].
#[must_use]
pub fn resolve_accordion_style(
    theme: &EayTheme,
    overrides: AccordionStyle,
) -> ResolvedAccordionStyle {
    let c = &theme.colors;
    ResolvedAccordionStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_hover_bg: overrides.header_hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        header_fg: overrides.header_fg.unwrap_or(c.text),
        chevron_fg: overrides.chevron_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
        gap: overrides.gap.unwrap_or(theme.space.sm),
    }
}

/// Collapsible accordion container composed of [`AccordionItem`] sections.
#[derive(Debug, Clone)]
pub struct Accordion<'a> {
    items: Vec<AccordionItem<'a>>,
    anim_id: u64,
    style: AccordionStyle,
}

impl<'a> Accordion<'a> {
    /// Creates a new [`Accordion`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = AccordionItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            anim_id: 0,
            style: AccordionStyle::default(),
        }
    }

    /// Sets an explicit animation namespace ID so multiple accordions on the same
    /// page never collide on collapsible height/spring state.
    #[must_use]
    pub fn id(mut self, id: u64) -> Self {
        self.anim_id = id;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AccordionStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the accordion node tree into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        for item in &mut self.items {
            let seed = ("accordion", self.anim_id, item.title.to_string());
            crate::auto::bool_req(arena, &mut item.on_toggle, &mut item.expanded, seed);
        }
        let s = resolve_accordion_style(theme, self.style);
        let base_key = 0xACC0_0000_0000_0000 ^ (self.anim_id.wrapping_mul(0x9E37_79B9));
        let mut sections = Vec::with_capacity(self.items.len() * 2);

        for (idx, item) in self.items.into_iter().enumerate() {
            let title_node = div()
                .grow(1.0)
                .min_w(0.0)
                .child(text_medium(
                    arena,
                    item.title.as_ref(),
                    s.header_fg,
                    theme.type_scale.body,
                ))
                .build(arena);
            let chev = div()
                .shrink_0()
                .child(
                    Icon::new(if item.expanded {
                        IconKind::ChevronDown
                    } else {
                        IconKind::ChevronRight
                    })
                    .size(12.0)
                    .color(s.chevron_fg)
                    .build(arena, theme),
                )
                .build(arena);

            let header = div()
                .row()
                .w_full()
                .items_center()
                .gap(theme.space.sm)
                .px(theme.space.sm)
                .py(s.padding)
                .hover_bg(s.header_hover_bg)
                .rounded(s.radius)
                .on_click(Action::from_id(item.on_toggle))
                .accessible(
                    Accessible::new(AccessRole::Button, item.title.as_ref())
                        .expanded(item.expanded),
                )
                .children([title_node, chev])
                .build(arena);

            let mut section_children = vec![header];
            let item_key = base_key ^ item.on_toggle ^ ((idx as u64 + 1) << 24);
            if let Some(body_id) = item.body
                && let Some(body_wrap) = arena.collapsible_box(item_key, item.expanded, |arena| {
                    div()
                        .col()
                        .w_full()
                        .px(theme.space.sm)
                        .py(theme.space.sm)
                        .child(body_id)
                        .build(arena)
                })
            {
                section_children.push(body_wrap);
            }

            let divider = div().w_full().h(BORDER_W).bg(s.border).build(arena);
            section_children.push(divider);

            let section = div().col().w_full().children(section_children).build(arena);
            sections.push(section);
        }

        let mut root = div()
            .col()
            .w_full()
            .focus_nav(FocusNav::Vertical)
            .children(sections);
        if self.style.bg.is_some() {
            root = root.bg(s.bg).rounded(s.radius);
        }
        root.build(arena)
    }
}
