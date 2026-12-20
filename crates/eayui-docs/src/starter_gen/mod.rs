//! Interactive Starter App Generator embedded on `/docs` (`ANCHOR_DOCS_STARTER`).
//!
//! Lets developers configure a starter template, `NamedTheme` recipe, Dark/Light
//! mode, `Density`, `ui!` vs Builder syntax, and optional features (`eayui-icons`,
//! Liquid Glass, Motion, WASM Target), then preview and copy `Cargo.toml`,
//! `src/main.rs`, `index.html`, or a one-command shell scaffold.

mod templates;

use crate::{ANCHOR_DOCS_STARTER, DocsApp, SCROLL_MAIN, copy_to_clipboard};
use eayui_components::{
    Badge, BadgeTone, BadgeVariant, Button, ButtonSize, ButtonVariant, CodeBlock, ControlSize,
    IconKind, Separator,
};
use eayui_core::{
    ActionId, Density, NamedTheme, NodeId, ScrollId, UiArena, div, text, text_bold, text_medium,
    text_no_wrap,
};

pub(crate) const SCROLL_STARTER_CODE: ScrollId = SCROLL_MAIN + 112;

pub(crate) const ACT_SG_TEMPLATE_BASE: ActionId = 18_900; // 18_900..18_903
pub(crate) const ACT_SG_THEME_BASE: ActionId = 18_904; // 18_904..18_909
pub(crate) const ACT_SG_MODE_TOGGLE: ActionId = 18_910;
pub(crate) const ACT_SG_DENSITY_BASE: ActionId = 18_912; // 18_912..18_914
pub(crate) const ACT_SG_SYNTAX_UI: ActionId = 18_916;
pub(crate) const ACT_SG_SYNTAX_BUILDER: ActionId = 18_917;
pub(crate) const ACT_SG_FEAT_ICONS: ActionId = 18_918;
pub(crate) const ACT_SG_FEAT_GLASS: ActionId = 18_919;
pub(crate) const ACT_SG_FEAT_MOTION: ActionId = 18_920;
pub(crate) const ACT_SG_FEAT_WASM: ActionId = 18_921;
pub(crate) const ACT_SG_FILE_TAB_BASE: ActionId = 18_924; // 18_924..18_926
pub(crate) const ACT_SG_COPY_FILE: ActionId = 18_928;
pub(crate) const ACT_SG_COPY_SCAFFOLD: ActionId = 18_929;

/// Curated starter app archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum StarterTemplate {
    #[default]
    MinimalAppShell,
    SaasDashboard,
    LiquidGlassWorkspace,
    AiAgentChat,
}

impl StarterTemplate {
    pub(super) const ALL: [Self; 4] = [
        Self::MinimalAppShell,
        Self::SaasDashboard,
        Self::LiquidGlassWorkspace,
        Self::AiAgentChat,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::MinimalAppShell => "Minimal AppShell",
            Self::SaasDashboard => "SaaS Dashboard",
            Self::LiquidGlassWorkspace => "Liquid Glass",
            Self::AiAgentChat => "AI Agent Chat",
        }
    }

    pub(super) const fn crate_name(self) -> &'static str {
        match self {
            Self::MinimalAppShell => "eayui-starter",
            Self::SaasDashboard => "eayui-dashboard",
            Self::LiquidGlassWorkspace => "eayui-glass-workspace",
            Self::AiAgentChat => "eayui-agent-chat",
        }
    }

    pub(super) const fn struct_name(self) -> &'static str {
        match self {
            Self::MinimalAppShell => "StarterApp",
            Self::SaasDashboard => "DashboardApp",
            Self::LiquidGlassWorkspace => "GlassWorkspaceApp",
            Self::AiAgentChat => "AgentChatApp",
        }
    }

    pub(super) const fn window_title(self) -> &'static str {
        match self {
            Self::MinimalAppShell => "eayui Starter App",
            Self::SaasDashboard => "eayui SaaS Dashboard",
            Self::LiquidGlassWorkspace => "eayui Liquid Glass Workspace",
            Self::AiAgentChat => "eayui AI Agent Chat",
        }
    }
}

/// Interactive configuration state for the Starter App Generator.
#[derive(Debug, Clone)]
pub(crate) struct StarterGenState {
    pub(crate) template: StarterTemplate,
    pub(crate) named_theme: NamedTheme,
    pub(crate) dark_mode: bool,
    pub(crate) density: Density,
    pub(crate) use_ui_macro: bool,
    pub(crate) feat_icons: bool,
    pub(crate) feat_glass: bool,
    pub(crate) feat_motion: bool,
    pub(crate) feat_wasm: bool,
    /// `0` = `Cargo.toml`, `1` = `src/main.rs`, `2` = `index.html`.
    pub(crate) file_tab: usize,
    /// `Some(0)` = active file copied, `Some(1)` = shell scaffold copied.
    pub(crate) copied_kind: Option<u8>,
}

impl Default for StarterGenState {
    fn default() -> Self {
        Self {
            template: StarterTemplate::SaasDashboard,
            named_theme: NamedTheme::Ocean,
            dark_mode: true,
            density: Density::Default,
            use_ui_macro: true,
            feat_icons: true,
            feat_glass: true,
            feat_motion: true,
            feat_wasm: true,
            file_tab: 1,
            copied_kind: None,
        }
    }
}

impl StarterGenState {
    fn active_file_source(&self) -> (&'static str, &'static str, String) {
        match self.file_tab {
            0 => ("Cargo.toml", "toml", templates::generate_cargo_toml(self)),
            2 => ("index.html", "html", templates::generate_index_html(self)),
            _ => ("src/main.rs", "rust", templates::generate_main_rs(self)),
        }
    }
}

impl DocsApp {
    /// Handles clicks originating from the Interactive Starter App Generator.
    pub(crate) fn handle_starter_gen_action(&mut self, action_id: ActionId) -> bool {
        match action_id {
            id if (ACT_SG_TEMPLATE_BASE..ACT_SG_TEMPLATE_BASE + 4).contains(&id) => {
                let idx = (id - ACT_SG_TEMPLATE_BASE) as usize;
                self.starter_gen.template = StarterTemplate::ALL[idx];
                if self.starter_gen.template == StarterTemplate::LiquidGlassWorkspace {
                    self.starter_gen.feat_glass = true;
                }
                self.starter_gen.copied_kind = None;
            }
            id if (ACT_SG_THEME_BASE..ACT_SG_THEME_BASE + 6).contains(&id) => {
                let idx = (id - ACT_SG_THEME_BASE) as usize;
                self.starter_gen.named_theme = NamedTheme::ALL[idx];
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_MODE_TOGGLE => {
                self.starter_gen.dark_mode = !self.starter_gen.dark_mode;
                self.starter_gen.copied_kind = None;
            }
            id if (ACT_SG_DENSITY_BASE..ACT_SG_DENSITY_BASE + 3).contains(&id) => {
                let idx = (id - ACT_SG_DENSITY_BASE) as usize;
                self.starter_gen.density = Density::ALL[idx];
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_SYNTAX_UI => {
                self.starter_gen.use_ui_macro = true;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_SYNTAX_BUILDER => {
                self.starter_gen.use_ui_macro = false;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_FEAT_ICONS => {
                self.starter_gen.feat_icons = !self.starter_gen.feat_icons;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_FEAT_GLASS => {
                self.starter_gen.feat_glass = !self.starter_gen.feat_glass;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_FEAT_MOTION => {
                self.starter_gen.feat_motion = !self.starter_gen.feat_motion;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_FEAT_WASM => {
                self.starter_gen.feat_wasm = !self.starter_gen.feat_wasm;
                if !self.starter_gen.feat_wasm && self.starter_gen.file_tab == 2 {
                    self.starter_gen.file_tab = 1;
                }
                self.starter_gen.copied_kind = None;
            }
            id if (ACT_SG_FILE_TAB_BASE..ACT_SG_FILE_TAB_BASE + 3).contains(&id) => {
                let idx = (id - ACT_SG_FILE_TAB_BASE) as usize;
                if idx == 2 && !self.starter_gen.feat_wasm {
                    self.starter_gen.feat_wasm = true;
                }
                self.starter_gen.file_tab = idx;
                self.starter_gen.copied_kind = None;
            }
            ACT_SG_COPY_FILE => {
                let (_, _, src) = self.starter_gen.active_file_source();
                copy_to_clipboard(&src);
                self.starter_gen.copied_kind = Some(0);
            }
            ACT_SG_COPY_SCAFFOLD => {
                let script = templates::generate_scaffold_script(&self.starter_gen);
                copy_to_clipboard(&script);
                self.starter_gen.copied_kind = Some(1);
            }
            _ => return false,
        }
        true
    }

    /// Renders the Interactive Starter App Generator card on `/docs`.
    pub(crate) fn render_starter_generator_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sg = &self.starter_gen;

        let hdr = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_bold(arena, "Interactive Starter App Generator", c.text, 19.0),
                        Badge::new("v0.18 Ready")
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                Button::new(if sg.copied_kind == Some(1) {
                    "Scaffold Script Copied!"
                } else {
                    "Copy Shell Scaffold"
                })
                .leading_icon(if sg.copied_kind == Some(1) {
                    IconKind::Check
                } else {
                    IconKind::Terminal
                })
                .variant(if sg.copied_kind == Some(1) {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(
                    crate::page_msg::MiscPageMsg::SgCopyScaffold,
                ))
                .build(arena, t),
            ])
            .build(arena);

        let desc = text(
            arena,
            "Pick an app archetype, NamedTheme recipe, spacing density, and optional GPU features to generate copy-ready Cargo.toml, src/main.rs, and WASM host files.",
            c.text_muted,
            t.type_scale.small,
        );

        let tpl_btns: Vec<NodeId> = StarterTemplate::ALL
            .iter()
            .enumerate()
            .map(|(i, tpl)| {
                Button::new(tpl.label())
                    .variant(if sg.template == *tpl {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::SgTemplateBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let mut theme_btns: Vec<NodeId> = NamedTheme::ALL
            .iter()
            .enumerate()
            .map(|(i, nt)| {
                Button::new(nt.label())
                    .variant(if sg.named_theme == *nt {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::SgThemeBase(
                        (i as ActionId) as usize,
                    )))
                    .build(arena, t)
            })
            .collect();
        theme_btns.push(
            Button::new(if sg.dark_mode { "Dark" } else { "Light" })
                .leading_icon(if sg.dark_mode {
                    IconKind::Moon
                } else {
                    IconKind::Sun
                })
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::SgModeToggle))
                .build(arena, t),
        );

        let mut density_syntax_btns: Vec<NodeId> = Density::ALL
            .iter()
            .enumerate()
            .map(|(i, d)| {
                Button::new(d.label())
                    .variant(if sg.density == *d {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::SgDensityBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        density_syntax_btns.push(
            Button::new("ui! Macro")
                .variant(if sg.use_ui_macro {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::SgSyntaxUi))
                .build(arena, t),
        );
        density_syntax_btns.push(
            Button::new("Builder API")
                .variant(if !sg.use_ui_macro {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .on_click(crate::Msg::from(
                    crate::page_msg::MiscPageMsg::SgSyntaxBuilder,
                ))
                .build(arena, t),
        );

        let feat_specs = [
            (
                "eayui-icons",
                sg.feat_icons,
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::SgFeatIcons,
                )),
            ),
            (
                "Liquid Glass",
                sg.feat_glass,
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::SgFeatGlass,
                )),
            ),
            (
                "Motion",
                sg.feat_motion,
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::SgFeatMotion,
                )),
            ),
            (
                "WASM Target",
                sg.feat_wasm,
                crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::SgFeatWasm,
                )),
            ),
        ];
        let feat_btns: Vec<NodeId> = feat_specs
            .into_iter()
            .map(|(lbl, on, act)| {
                Button::new(lbl)
                    .leading_icon(if on { IconKind::Check } else { IconKind::Plus })
                    .variant(if on {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(act)
                    .build(arena, t)
            })
            .collect();

        let controls = div()
            .col()
            .w_full()
            .gap(8.0)
            .p(12.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                control_row(arena, t, "Template", tpl_btns),
                control_row(arena, t, "Theme", theme_btns),
                control_row(arena, t, "Density & DSL", density_syntax_btns),
                control_row(arena, t, "Features", feat_btns),
            ])
            .build(arena);

        let file_tabs: Vec<NodeId> = ["Cargo.toml", "src/main.rs", "index.html"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if sg.file_tab == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::SgFileTabBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let (file_name, lang, source) = sg.active_file_source();
        let copy_file_btn = Button::new(if sg.copied_kind == Some(0) {
            "Copied!"
        } else {
            "Copy File"
        })
        .leading_icon(if sg.copied_kind == Some(0) {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .variant(if sg.copied_kind == Some(0) {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Outline
        })
        .size(ButtonSize::Xs)
        .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::SgCopyFile))
        .build(arena, t);

        let file_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(4.0)
                    .children(file_tabs)
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Badge::new(format!("{}/{}", sg.template.crate_name(), file_name))
                            .tone(BadgeTone::Neutral)
                            .variant(BadgeVariant::Soft)
                            .build(arena, t),
                        copy_file_btn,
                    ])
                    .build(arena),
            ])
            .build(arena);

        let code_view = div()
            .col()
            .w_full()
            .max_h(360.0)
            .clip()
            .scroll_y(SCROLL_STARTER_CODE)
            .child(CodeBlock::new(source).language(lang).build(arena, t))
            .build(arena);

        div()
            .col()
            .w_full()
            .anchor(ANCHOR_DOCS_STARTER)
            .gap(12.0)
            .p(18.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                hdr,
                desc,
                controls,
                Separator::horizontal().build(arena, t),
                file_bar,
                code_view,
            ])
            .build(arena)
    }
}

fn control_row(
    arena: &mut UiArena,
    t: &eayui_core::EayTheme,
    label: &str,
    items: Vec<NodeId>,
) -> NodeId {
    let lbl_raw = text_medium(arena, label, t.colors.text_muted, t.type_scale.caption);
    let lbl = div()
        .row()
        .w(96.0)
        .shrink_0()
        .child(text_no_wrap(arena, lbl_raw))
        .build(arena);
    let grp = div()
        .row()
        .wrap()
        .grow(1.0)
        .min_w(0.0)
        .items_center()
        .gap(4.0)
        .children(items)
        .build(arena);
    div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(8.0)
        .children([lbl, grp])
        .build(arena)
}
