//! Interactive demos and Rust code snippets for `Model Selector` and `Prompt Input`.

use super::state::{
    ACT_AI_EFFORT_MENU, ACT_AI_EFFORT_PICK_BASE, ACT_AI_MENU_DISMISS, ACT_AI_MODEL_MENU,
    ACT_AI_MODEL_PICK_BASE, ACT_AI_PROMPT_ATTACH, ACT_AI_PROMPT_EFFORT_MENU, ACT_AI_PROMPT_FOCUS,
    ACT_AI_PROMPT_MODEL_MENU, ACT_AI_PROMPT_REMOVE_BASE, ACT_AI_PROMPT_SEND, ATTACHMENTS, EFFORTS,
    MODELS,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Attachment, ButtonVariant, CodeBlock, Icon, IconKind, InputGroupButton, InputGroupButtonSize,
    InputGroupTextarea, Separator,
};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
};

const MODEL_META: [&str; 5] = ["Flagship", "Fast", "Coding", "Light", "1M ctx"];

/// True floating grouped model menu anchored beneath its trigger with zero layout shift.
fn floating_model_menu(
    arena: &mut UiArena,
    t: &EayTheme,
    selected: usize,
    open: bool,
    toggle_act: ActionId,
    left_offset: f32,
    anim_salt: u64,
) -> NodeId {
    let c = &t.colors;
    let current = MODELS[selected.min(MODELS.len() - 1)];
    let p = arena
        .animate_spring(0xA0DE_5000 ^ anim_salt, if open { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);

    let lbl = text_medium(arena, current.2, c.text, t.type_scale.caption);
    let lbl = text_no_wrap(arena, lbl);
    let trigger = div()
        .row()
        .items_center()
        .shrink_0()
        .gap(5.0)
        .px(9.0)
        .py(5.0)
        .rounded(t.radius.md)
        .bg(if open { c.hover } else { c.elevated })
        .border(1.0, if open { c.border_strong } else { c.border })
        .hover_bg(c.hover)
        .on_click(toggle_act)
        .children([
            Icon::new(IconKind::Sparkles).size(11.0).color(c.accent).build(arena, t),
            lbl,
            Icon::new(if open { IconKind::ChevronUp } else { IconKind::ChevronDown })
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t),
        ])
        .build(arena);

    let mut kids = vec![trigger];
    if p > 0.015 {
        let mut rows = Vec::new();
        let mut last_provider = "";
        for (i, &(provider, _slug, label)) in MODELS.iter().enumerate() {
            if provider != last_provider {
                if !last_provider.is_empty() {
                    rows.push(Separator::horizontal().build(arena, t));
                }
                last_provider = provider;
                rows.push(
                    div()
                        .row()
                        .w_full()
                        .px(8.0)
                        .pt(4.0)
                        .pb(2.0)
                        .child(text_mono(arena, provider.to_uppercase(), c.text_muted, 9.5))
                        .build(arena),
                );
            }
            let is_sel = i == selected;
            let check = if is_sel {
                Icon::new(IconKind::Check)
                    .size(11.0)
                    .color(c.accent)
                    .build(arena, t)
            } else {
                div().w(11.0).h(11.0).shrink_0().build(arena)
            };
            let txt = text(
                arena,
                label,
                if is_sel { c.text } else { c.text_secondary },
                t.type_scale.caption,
            );
            let txt = text_no_wrap(arena, txt);
            let meta = text_mono(arena, MODEL_META[i], c.text_muted, 10.0);
            let meta = text_no_wrap(arena, meta);
            rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(7.0)
                    .px(8.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .bg(if is_sel { c.hover } else { c.elevated })
                    .hover_bg(c.hover)
                    .on_click(ACT_AI_MODEL_PICK_BASE + i as ActionId)
                    .children([check, txt, div().grow(1.0).build(arena), meta])
                    .build(arena),
            );
        }

        kids.push(
            div()
                .absolute()
                .inset(Some(32.0), None, None, Some(left_offset))
                .w(244.0)
                .col()
                .gap(2.0)
                .p(6.0)
                .bg(c.elevated)
                .border(1.0, c.border_strong)
                .rounded(10.0)
                .shadow_md()
                .opacity(p)
                .translate(0.0, (1.0 - p) * -6.0)
                .z_index(120)
                .children(rows)
                .build(arena),
        );
    }

    div().col().shrink_0().children(kids).build(arena)
}

/// True floating reasoning-effort radio menu anchored beneath its trigger with zero layout shift.
fn floating_effort_menu(
    arena: &mut UiArena,
    t: &EayTheme,
    selected: usize,
    open: bool,
    toggle_act: ActionId,
    left_offset: f32,
    anim_salt: u64,
) -> NodeId {
    let c = &t.colors;
    let current = EFFORTS[selected.min(EFFORTS.len() - 1)];
    let p = arena
        .animate_spring(0xEFF0_5000 ^ anim_salt, if open { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);

    let lbl = text_medium(arena, current.1, c.text_secondary, t.type_scale.caption);
    let lbl = text_no_wrap(arena, lbl);
    let trigger = div()
        .row()
        .items_center()
        .shrink_0()
        .gap(5.0)
        .px(9.0)
        .py(5.0)
        .rounded(t.radius.md)
        .bg(if open { c.hover } else { c.surface })
        .border(1.0, if open { c.border_strong } else { c.border })
        .hover_bg(c.hover)
        .on_click(toggle_act)
        .children([
            lbl,
            Icon::new(if open { IconKind::ChevronUp } else { IconKind::ChevronDown })
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t),
        ])
        .build(arena);

    let mut kids = vec![trigger];
    if p > 0.015 {
        let rows: Vec<NodeId> = EFFORTS
            .iter()
            .enumerate()
            .map(|(i, &(_slug, label, hint))| {
                let is_sel = i == selected;
                let check = if is_sel {
                    Icon::new(IconKind::Check)
                        .size(11.0)
                        .color(c.accent)
                        .build(arena, t)
                } else {
                    div().w(11.0).h(11.0).shrink_0().build(arena)
                };
                let title_n = text_medium(
                    arena,
                    label,
                    if is_sel { c.text } else { c.text_secondary },
                    t.type_scale.caption,
                );
                let hint_n = text(arena, hint, c.text_muted, 10.5);
                let meta = div().col().gap(1.0).children([title_n, hint_n]).build(arena);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .py(6.0)
                    .rounded(t.radius.sm)
                    .bg(if is_sel { c.hover } else { c.elevated })
                    .hover_bg(c.hover)
                    .on_click(ACT_AI_EFFORT_PICK_BASE + i as ActionId)
                    .children([check, meta])
                    .build(arena)
            })
            .collect();

        kids.push(
            div()
                .absolute()
                .inset(Some(32.0), None, None, Some(left_offset))
                .w(218.0)
                .col()
                .gap(2.0)
                .p(6.0)
                .bg(c.elevated)
                .border(1.0, c.border_strong)
                .rounded(10.0)
                .shadow_md()
                .opacity(p)
                .translate(0.0, (1.0 - p) * -6.0)
                .z_index(120)
                .children(rows)
                .build(arena),
        );
    }

    div().col().shrink_0().children(kids).build(arena)
}

// ---------------------------------------------------------------------------
// Model Selector (idx == 8)
// ---------------------------------------------------------------------------

/// Code snippet displayed under the `Code` tab for `Model Selector`.
pub(super) fn model_selector_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Composer shell with true floating model & reasoning-effort menus\n\
         let model_menu = floating_model_menu(arena, theme, model_idx, model_open, ACT_MODEL);\n\
         let effort_menu = floating_effort_menu(arena, theme, effort_idx, effort_open, ACT_EFFORT);\n\
         \n\
         div().col().w_full().bg(c.surface).border(1.0, c.border).rounded(14.0)\n\
             .children([\n\
                 InputGroupTextarea::new(draft).placeholder(\"Ask the agent...\").build(arena, theme),\n\
                 Separator::horizontal().build(arena, theme),\n\
                 div().row().w_full().justify_between().items_center().px(10.0).py(8.0)\n\
                     .children([model_row, send_btn]).build(arena),\n\
             ])\n\
             .build(arena)",
    )
    .filename("model_selector.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Model Selector` demo with true floating radio menus and zero layout shift.
pub(super) fn render_model_selector(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let model = MODELS[(st.model_idx as usize).min(MODELS.len() - 1)];
    let effort = EFFORTS[(st.effort_idx as usize).min(EFFORTS.len() - 1)];
    let any_open = st.model_menu_open || st.effort_menu_open;

    let textarea = div()
        .w_full()
        .px(6.0)
        .pt(4.0)
        .child(
            InputGroupTextarea::new("")
                .placeholder("Ask the agent to refactor a component or write tests...")
                .min_height(64.0)
                .build(arena, t),
        )
        .build(arena);

    let model_btn = floating_model_menu(
        arena, t, st.model_idx as usize, st.model_menu_open, ACT_AI_MODEL_MENU, 0.0, 1,
    );
    let effort_btn = floating_effort_menu(
        arena, t, st.effort_idx as usize, st.effort_menu_open, ACT_AI_EFFORT_MENU, 0.0, 1,
    );
    let send_btn = InputGroupButton::icon_only(IconKind::ArrowRight)
        .size(InputGroupButtonSize::IconSm)
        .variant(ButtonVariant::Primary)
        .rounded_full(true)
        .on_click(ACT_AI_MENU_DISMISS)
        .build(arena, t);

    let toolbar = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(10.0)
        .py(8.0)
        .children([
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([model_btn, effort_btn])
                .build(arena),
            send_btn,
        ])
        .build(arena);

    let composer = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(14.0)
        .children([textarea, Separator::horizontal().build(arena, t), toolbar])
        .build(arena);

    let payload = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(12.0)
        .py(7.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(10.0)
        .children([
            text_mono(
                arena,
                format!("model: \"{}\"  ·  effort: \"{}\"", model.1, effort.0),
                c.text_secondary,
                11.0,
            ),
            text_mono(arena, model.0, c.text_muted, 10.5),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .pb(if any_open { 210.0 } else { 0.0 })
        .gap(10.0)
        .children([composer, payload])
        .build(arena)
}

// ---------------------------------------------------------------------------
// Prompt Input (idx == 10)
// ---------------------------------------------------------------------------

/// Code snippet displayed under the `Code` tab for `Prompt Input`.
pub(super) fn prompt_input_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Composer with removable Attachment chips, live textarea, floating menus, and Submit\n\
         let chips = div().row().wrap().gap(6.0).px(12.0).pt(10.0).children([\n\
             Attachment::new(\"calendar.rs\").meta(\"14 KB\").on_remove(ACT_REMOVE_0).build(arena, theme),\n\
         ]).build(arena);\n\
         \n\
         let textarea = InputGroupTextarea::new(&draft)\n\
             .placeholder(\"Ask the agent to change your code...\")\n\
             .focused(is_focused).on_click(ACT_FOCUS).build(arena, theme);\n\
         \n\
         // Enter submits, Shift+Enter inserts a newline\n\
         div().col().w_full().bg(c.surface).border(1.0, border).rounded(14.0)\n\
             .children([chips, textarea, Separator::horizontal().build(arena, theme), toolbar])\n\
             .build(arena)",
    )
    .filename("prompt_input.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Prompt Input` demo (attachments, live keyboard typing, floating menus, submit).
pub(super) fn render_prompt_input(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let focused = app.focused_field == Some(FocusedField::AiPromptInput);
    let can_send = !st.prompt_text.trim().is_empty() || st.prompt_attachments != 0;
    let any_open = st.prompt_model_open || st.prompt_effort_open;

    let mut chips = Vec::new();
    for (i, &(name, size)) in ATTACHMENTS.iter().enumerate() {
        if (st.prompt_attachments & (1 << i)) != 0 {
            chips.push(
                Attachment::new(name)
                    .meta(size)
                    .on_remove(ACT_AI_PROMPT_REMOVE_BASE + i as ActionId)
                    .build(arena, t),
            );
        }
    }

    let textarea = div()
        .w_full()
        .px(6.0)
        .py(4.0)
        .child(
            InputGroupTextarea::new(st.prompt_text.as_str())
                .placeholder("Ask the agent to change your code...")
                .min_height(68.0)
                .focused(focused)
                .on_click(ACT_AI_PROMPT_FOCUS)
                .build(arena, t),
        )
        .build(arena);

    let attach_btn = InputGroupButton::icon_only(IconKind::Plus)
        .size(InputGroupButtonSize::IconSm)
        .variant(ButtonVariant::Outline)
        .rounded_full(true)
        .disabled(st.prompt_attachments == 0b111)
        .on_click(ACT_AI_PROMPT_ATTACH)
        .build(arena, t);

    let model_btn = floating_model_menu(
        arena, t, st.model_idx as usize, st.prompt_model_open, ACT_AI_PROMPT_MODEL_MENU, -88.0, 2,
    );
    let effort_btn = floating_effort_menu(
        arena, t, st.effort_idx as usize, st.prompt_effort_open, ACT_AI_PROMPT_EFFORT_MENU, -118.0, 2,
    );
    let send_btn = InputGroupButton::icon_only(IconKind::ArrowRight)
        .size(InputGroupButtonSize::IconSm)
        .variant(ButtonVariant::Primary)
        .rounded_full(true)
        .disabled(!can_send)
        .on_click(ACT_AI_PROMPT_SEND)
        .build(arena, t);

    let left_bar = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([
            attach_btn,
            text_mono(
                arena,
                format!("{}/3 files", st.prompt_attachments.count_ones()),
                c.text_muted,
                10.5,
            ),
        ])
        .build(arena);

    let right_bar = div()
        .row()
        .items_center()
        .gap(6.0)
        .children([model_btn, effort_btn, send_btn])
        .build(arena);

    let toolbar = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(10.0)
        .py(8.0)
        .children([left_bar, right_bar])
        .build(arena);

    let mut box_kids = Vec::new();
    if !chips.is_empty() {
        box_kids.push(
            div()
                .row()
                .wrap()
                .w_full()
                .gap(6.0)
                .px(12.0)
                .pt(10.0)
                .children(chips)
                .build(arena),
        );
    }
    box_kids.push(textarea);
    box_kids.push(Separator::horizontal().build(arena, t));
    box_kids.push(toolbar);

    let composer = div()
        .col()
        .w_full()
        .bg(c.surface)
        .border(1.0, if focused { c.accent } else { c.border })
        .rounded(14.0)
        .children(box_kids)
        .build(arena);

    let mut kids = vec![composer];
    if st.prompt_sent_count > 0 {
        let model = MODELS[(st.model_idx as usize).min(MODELS.len() - 1)];
        let effort = EFFORTS[(st.effort_idx as usize).min(EFFORTS.len() - 1)];
        kids.push(
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(12.0)
                .py(8.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(10.0)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([
                            Icon::new(IconKind::Check)
                                .size(12.0)
                                .color(c.success)
                                .build(arena, t),
                            text(arena, &st.prompt_last_sent, c.text, t.type_scale.caption),
                        ])
                        .build(arena),
                    text_mono(
                        arena,
                        format!("{} · {}", model.2, effort.1),
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena),
        );
    }

    kids.push(
        div()
            .row()
            .w_full()
            .justify_between()
            .px(4.0)
            .children([
                text(
                    arena,
                    if focused {
                        "Typing active · Enter to send · Shift+Enter for new line"
                    } else {
                        "Click field to type · × removes chip · + attaches file"
                    },
                    c.text_muted,
                    11.0,
                ),
                text_mono(arena, "↵ Send", c.text_muted, 10.5),
            ])
            .build(arena),
    );

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .pb(if any_open { 210.0 } else { 0.0 })
        .gap(8.0)
        .children(kids)
        .build(arena)
}
