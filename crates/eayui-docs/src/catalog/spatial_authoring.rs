use super::{Category, ComponentDoc, ComponentId};

/// Documentation metadata for all 10 GPU spatial tools & form authoring components.
pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::FlowEditor,
        slug: "flow-editor",
        name: "FlowEditor",
        category: Category::DataDisplay,
        summary: "GPU node-graph & AI pipeline canvas with polished cards, flexible bezier / orthogonal edges, edge motion (flow · dash · pulse), and zoom controls.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{FlowEdge, FlowEdgeAnim, FlowEdgeCurve, FlowEditor, FlowNode, FlowNodeTone};",
        code_example: r#"FlowEditor::new(&nodes, &edges)
    .selected(selected_idx)
    .zoom(zoom)
    .size(700.0, 360.0)
    .edge_curve(FlowEdgeCurve::Soft)
    .edge_anim(FlowEdgeAnim::Flow)
    .on_node_drag_base(ACT_NODE_DRAG)
    .on_zoom(ACT_ZOOM_OUT, ACT_ZOOM_IN)
    .build(arena, theme)"#,
        props: &[
            (
                "nodes",
                "&[FlowNode]",
                "Graph nodes with coordinates, ports, tones, and card variants.",
            ),
            (
                "edges",
                "&[FlowEdge]",
                "Directed connectors; optional .curve / .anim / .dashed per edge.",
            ),
            (
                "edge_curve",
                "FlowEdgeCurve",
                "Smooth, Soft, Step, Orthogonal, or Straight routing.",
            ),
            (
                "edge_anim",
                "FlowEdgeAnim",
                "None, Flow (packet), Dash (marching), or Pulse on hot edges.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::GanttBoard,
        slug: "gantt-board",
        name: "GanttBoard",
        category: Category::DataDisplay,
        summary: "Interactive GPU project timeline & resource schedule planner with horizontal scroll, progress bars, milestones, and Today marker.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{GanttBoard, GanttTask, GanttTaskTone, GanttZoom};",
        code_example: r#"GanttBoard::new("Q3 Core Release", &tasks)
    .total_days(24)
    .today_day(7.5)
    .zoom(zoom)
    .selected(selected)
    .on_select_base(ACT_TASK_BASE)
    .on_zoom_base(ACT_ZOOM_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "tasks",
                "&[GanttTask]",
                "Scheduled tasks or milestones with start day, duration, and progress.",
            ),
            (
                "zoom",
                "GanttZoom",
                "Time-scale preset: Sprint, Days, or Detailed.",
            ),
            (
                "scroll_x_id",
                "ScrollId",
                "Persistent horizontal scroll state for wide timelines.",
            ),
            (
                "today_day",
                "f32",
                "Vertical red indicator marking the current day.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Spreadsheet,
        slug: "spreadsheet",
        name: "Spreadsheet",
        category: Category::DataDisplay,
        summary: "Editable GPU spreadsheet grid with formula bar (fx), live typing, and pure-Rust formula evaluation (=SUM, =AVG, =MIN, =MAX, =COUNT).",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Spreadsheet, evaluate_formula};",
        code_example: r#"Spreadsheet::new(&rows)
    .active_cell(row, col)
    .editing(is_editing)
    .on_cell_click_base(ACT_CELL_BASE)
    .on_formula_click(ACT_FX_CLICK)
    .on_preset_base(ACT_PRESET_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "rows",
                "&[Vec<String>]",
                "2D grid of raw values or `=...` formulas.",
            ),
            (
                "active_cell",
                "(usize, usize)",
                "Currently highlighted `(row, col)` cell.",
            ),
            (
                "editing",
                "bool",
                "Enables live formula/value typing and caret capture.",
            ),
            (
                "evaluate_formula",
                "fn",
                "Pure-Rust evaluator supporting ranges, refs, and arithmetic.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::SignaturePad,
        slug: "signature-pad",
        name: "SignaturePad",
        category: Category::FormControls,
        summary: "GPU freehand vector ink drawing & signature capture pad with crosshair cursor, colour swatches, stroke widths, and undo.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{SignaturePad, SignatureStroke, sample_signature_strokes};",
        code_example: r#"SignaturePad::new(&strokes)
    .size(560.0, 210.0)
    .active_color(color_idx)
    .active_width(stroke_w)
    .on_draw_drag(ACT_DRAW)
    .on_actions(ACT_UNDO, ACT_CLEAR, ACT_SAMPLE)
    .build(arena, theme)"#,
        props: &[
            (
                "strokes",
                "&[SignatureStroke]",
                "Normalized vector ink strokes rendered with GPU lines.",
            ),
            (
                "on_draw_drag",
                "ActionId",
                "Captures continuous freehand drag points with Crosshair cursor.",
            ),
            (
                "active_color",
                "usize",
                "Active ink swatch index (Ink, Blue, Emerald, Crimson).",
            ),
            ("active_width", "f32", "Stroke thickness in logical pixels."),
        ],
    },
    ComponentDoc {
        id: ComponentId::RichTextEditor,
        slug: "rich-text-editor",
        name: "RichTextEditor",
        category: Category::FormControls,
        summary: "Block-based GPU WYSIWYG editor with H1/H2/Body/Quote/List/Checklist/Code toolbar, live block editing, and `/` slash menu.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{RichBlock, RichBlockKind, RichTextEditor};",
        code_example: r#"RichTextEditor::new(&blocks)
    .active_block(active_idx)
    .focused(is_focused)
    .slash_open(slash_open)
    .on_block_click_base(ACT_BLK_BASE)
    .on_format_base(ACT_FMT_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "blocks",
                "&[RichBlock]",
                "Ordered document blocks with kind, text, bold, and checked state.",
            ),
            (
                "active_block",
                "usize",
                "Block currently targeted by the formatting toolbar & typing.",
            ),
            (
                "slash_open",
                "bool",
                "Displays the inline `/` slash command bar.",
            ),
            (
                "on_check_toggle_base",
                "ActionId",
                "Toggles interactive checklist block completion.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::PasswordInput,
        slug: "password-input",
        name: "PasswordInput",
        category: Category::FormControls,
        summary: "Security-first password field with visibility toggle, live 4-segment strength & bit-entropy meter, rule checklist, and strong generator.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{PasswordInput, analyze_password, generate_strong_password};",
        code_example: r#"PasswordInput::new(&password)
    .label("Workspace Password")
    .revealed(show_plain)
    .focused(is_focused)
    .on_focus(ACT_FOCUS)
    .on_toggle_reveal(ACT_TOGGLE)
    .on_generate(ACT_GENERATE)
    .build(arena, theme)"#,
        props: &[
            (
                "value",
                "&str",
                "Current password string evaluated in real time.",
            ),
            (
                "revealed",
                "bool",
                "Toggles bullet masking (`•`) vs plain monospace text.",
            ),
            (
                "show_rules",
                "bool",
                "Shows 8+ chars, Uppercase, Number, and Symbol check pills.",
            ),
            (
                "analyze_password",
                "fn",
                "Pure-Rust strength score and charset entropy estimator.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::PhoneInput,
        slug: "phone-input",
        name: "PhoneInput",
        category: Category::FormControls,
        summary: "International phone input with country dial code selector (+62, +1, +65, +44, +81, +49, +61), auto-masking, and E.164 validation.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{PhoneInput, PHONE_COUNTRIES, format_phone_digits};",
        code_example: r#"PhoneInput::new(&digits, country_idx)
    .focused(is_focused)
    .dropdown_open(menu_open)
    .on_focus(ACT_FOCUS)
    .on_toggle_dropdown(ACT_MENU)
    .on_select_country_base(ACT_COUNTRY_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "digits",
                "&str",
                "Raw national digits auto-formatted by country convention.",
            ),
            (
                "country_idx",
                "usize",
                "Active index into `PHONE_COUNTRIES`.",
            ),
            (
                "dropdown_open",
                "bool",
                "Opens the pointer-isolated country selector menu.",
            ),
            (
                "is_valid_phone",
                "fn",
                "Validates national digit bounds for the selected country.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::CurrencyInput,
        slug: "currency-input",
        name: "CurrencyInput",
        category: Category::FormControls,
        summary: "Multi-currency numeric input (USD, IDR, EUR, JPY, GBP, SGD) with automatic thousands separators and quick amount adjustment chips.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CurrencyInput, CURRENCIES, format_currency_amount};",
        code_example: r#"CurrencyInput::new(&raw_amount, currency_idx)
    .label("Invoice Total")
    .focused(is_focused)
    .on_focus(ACT_FOCUS)
    .on_currency_base(ACT_CURR_BASE)
    .on_quick_base(ACT_QUICK_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "raw_amount",
                "&str",
                "Raw numeric string formatted with locale thousands separators.",
            ),
            (
                "currency_idx",
                "usize",
                "Active index into `CURRENCIES` (USD, IDR, EUR, JPY, GBP, SGD).",
            ),
            (
                "on_currency_base",
                "ActionId",
                "Base action ID for switching active currency pills.",
            ),
            (
                "on_quick_base",
                "ActionId",
                "Quick increment chips (`+100`, `+1,000`, `x2`, `Clear`).",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::MentionInput,
        slug: "mention-input",
        name: "MentionInput",
        category: Category::FormControls,
        summary: "Smart message composer detecting `@user` and `#channel` tokens with a live GPU autocomplete popup and extracted token pills.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{MentionCandidate, MentionInput, active_mention_query};",
        code_example: r#"MentionInput::new(&draft, &candidates)
    .focused(is_focused)
    .on_focus(ACT_FOCUS)
    .on_pick_base(ACT_PICK_BASE)
    .on_triggers(ACT_AT, ACT_HASH, ACT_CLEAR)
    .build(arena, theme)"#,
        props: &[
            (
                "value",
                "&str",
                "Composer text scanned live for `@` and `#` tokens.",
            ),
            (
                "candidates",
                "&[MentionCandidate]",
                "People and channels suggested in the floating popup.",
            ),
            (
                "active_mention_query",
                "fn",
                "Detects trailing `@query` or `#query` prefix.",
            ),
            (
                "extract_mentions",
                "fn",
                "Extracts all completed `@user` and `#channel` tags.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::EmojiPicker,
        slug: "emoji-picker",
        name: "EmojiPicker",
        category: Category::Overlays,
        summary: "Categorized, searchable GPU symbol & reaction picker with recent strip, colour tone swatches, and shortcode preview.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{EmojiCategory, EmojiPicker, EmojiTone, EMOJI_CATALOG};",
        code_example: r#"EmojiPicker::new(&query)
    .category(category)
    .tone(tone)
    .selected(selected)
    .recent(&recent)
    .on_category_base(ACT_CAT_BASE)
    .on_pick_base(ACT_PICK_BASE)
    .build(arena, theme)"#,
        props: &[
            (
                "query",
                "&str",
                "Live search query filtering labels and shortcodes.",
            ),
            (
                "category",
                "EmojiCategory",
                "Filter tab: All, Reactions, Status, Symbols, Arrows, Shapes.",
            ),
            (
                "tone",
                "EmojiTone",
                "Accent tint preset: Vibrant, Warm, Ocean, Emerald, Rose.",
            ),
            (
                "recent",
                "&[usize]",
                "Recently selected catalog indices pinned in the quick strip.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DragDrop,
        slug: "drag-drop",
        name: "DragDrop",
        category: Category::LayoutViews,
        summary: "Flutter-style Draggable sources and DragTarget drop areas: floating feedback that can become a different widget, slot placeholders, accept/reject zones, sortable lists and kanban moves.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DragTarget, Draggable, DragFeedback, DragPlaceholder, DropZoneVariant};",
        code_example: r#"DragTarget::new(ACT_COL_DONE, |arena, theme, state| column(arena, theme, state))
    .accepts(|src| !is_blocked(src))
    .variant(DropZoneVariant::Fill)
    .build(arena, theme)

// inside the column
Draggable::new(ACT_CARD + id, |arena, theme| card(arena, theme, id))
    .feedback(|arena, theme| card_preview(arena, theme, id))
    .feedback_variant(DragFeedback::Tilt)
    .placeholder(DragPlaceholder::Outline)
    .build(arena, theme)

// EayApp
fn on_drop(&mut self, drop: DragSession) {
    if drop.is_dragging() && drop.target == Some(ACT_COL_DONE) { /* move card */ }
}"#,
        props: &[
            (
                "Draggable::new(action, child)",
                "ActionId, Fn(&mut UiArena, &EayTheme) -> NodeId",
                "Drag source; the press starts the drag.",
            ),
            (
                "feedback(build)",
                "Fn(...) -> NodeId",
                "Different widget shown under the pointer while dragging.",
            ),
            (
                "feedback_variant",
                "DragFeedback",
                "Lift, Tilt, Ghost, Plain.",
            ),
            (
                "placeholder",
                "DragPlaceholder",
                "What stays in the slot: Ghost, Outline, Hidden, Keep.",
            ),
            (
                "axis",
                "DragAxis",
                "Free, Horizontal or Vertical feedback movement.",
            ),
            (
                "DragTarget::new(action, builder)",
                "ActionId, FnOnce(.., DropState) -> NodeId",
                "Drop area rebuilt per state: Idle, Armed, Hover, Reject.",
            ),
            (
                "accepts(pred)",
                "Fn(ActionId) -> bool",
                "Rejecting zones show a danger outline on hover.",
            ),
            ("variant", "DropZoneVariant", "Outline, Fill, Glow, Bare."),
            (
                "drop_position / move_item / drop_indicator",
                "helpers",
                "Before/after halves, list reordering, insertion bar.",
            ),
            (
                "EayApp::on_drop(drop)",
                "DragSession",
                "Source, target, start/end pointer and bounds on release.",
            ),
        ],
    },
];
