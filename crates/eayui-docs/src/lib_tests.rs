use super::*;
use crate::catalog::COMPONENTS;

#[test]
fn parse_hash_should_resolve_home_components_and_detail() {
    assert_eq!(DocsApp::parse_hash(""), Route::Home);
    assert_eq!(DocsApp::parse_hash("#/"), Route::Home);
    assert_eq!(
        DocsApp::parse_hash("#/docs/components"),
        Route::ComponentsIndex
    );
    assert_eq!(
        DocsApp::parse_hash("#/docs/components/button"),
        Route::ComponentDetail(ComponentId::Button)
    );
    assert_eq!(
        DocsApp::parse_hash("#/docs/components/data-table"),
        Route::ComponentDetail(ComponentId::DataTable)
    );
    assert_eq!(DocsApp::parse_hash("#/docs"), Route::Docs);
    assert_eq!(DocsApp::parse_hash("#/blocks"), Route::Blocks);
    assert_eq!(DocsApp::parse_hash("#/charts"), Route::Charts);
    assert_eq!(DocsApp::parse_hash("#/themes"), Route::Themes);
    assert_eq!(DocsApp::parse_hash("#/motion"), Route::Motion);
    assert_eq!(DocsApp::parse_hash("#/benchmarks"), Route::Benchmarks);
    assert_eq!(DocsApp::parse_hash("#/ai"), Route::Ai);
}

#[test]
fn docs_app_should_render_home_and_all_141_component_pages_without_panic() {
    let mut app = DocsApp::default();
    let mut arena = UiArena::default();
    let theme = *app.theme();
    let _home = app.view(&mut arena, &theme);

    for nav_action in [
        ACT_NAV_DOCS,
        ACT_NAV_BLOCKS,
        ACT_NAV_CHARTS,
        ACT_NAV_THEMES,
        ACT_NAV_BENCHMARKS,
        ACT_NAV_MOTION,
        ACT_NAV_AI,
    ] {
        app.handle_action(nav_action);
        arena.clear();
        let _page = app.view(&mut arena, &theme);
    }

    for (idx, doc) in COMPONENTS.iter().enumerate() {
        app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
        assert_eq!(app.route, Route::ComponentDetail(doc.id));
        arena.clear();
        let _preview_root = app.view(&mut arena, &theme);

        app.handle_action(ACT_DETAIL_TAB_CODE);
        arena.clear();
        let _code_root = app.view(&mut arena, &theme);

        app.handle_action(ACT_DETAIL_TAB_PLAYGROUND);
        arena.clear();
        let _pg_root = app.view(&mut arena, &theme);
    }
}

#[test]
fn input_group_prompt_is_a_real_controlled_field() {
    use crate::fields::FIELD_IG_BASE;
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut app = DocsApp::default();
    let idx = COMPONENTS
        .iter()
        .position(|d| d.name == "Input Group")
        .unwrap();
    app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
    let frame = |app: &DocsApp, arena: &mut UiArena| {
        arena.clear();
        app.view(arena, &theme);
    };
    let flush = |app: &mut DocsApp, arena: &mut UiArena| {
        for (f, t) in arena.take_auto_field_changes() {
            app.on_field_change(f, &t);
        }
        if let Some((f, _)) = arena.take_auto_field_submit() {
            app.on_field_submit(f);
        }
    };
    frame(&app, &mut arena);
    let field = FIELD_IG_BASE + 2;
    assert!(arena.auto_field_click(Some(eayui_core::auto_field_action(field))));
    arena.auto_field_insert("hello");
    arena.auto_field_key_named(NamedKey::Enter, true, false, false); // Shift+Enter: newline
    arena.auto_field_insert("world");
    flush(&mut app, &mut arena);
    assert_eq!(app.preview.ig_item.ig_prompt, "hello\nworld");
    frame(&app, &mut arena);
    arena.auto_field_key_named(NamedKey::Enter, false, false, false); // Enter: send
    flush(&mut app, &mut arena);
    assert_eq!(app.preview.ig_item.ig_send_count, 1);
    assert!(
        app.preview.ig_item.ig_prompt.is_empty(),
        "sent prompt clears"
    );
    frame(&app, &mut arena);
    assert_eq!(
        arena.text_field(field, "", None).0,
        "",
        "field follows the cleared state"
    );
}

/// Dev audit: clicks every action on every component page and lists the ones whose
/// click changes nothing on screen (display-only widgets). Run with
/// `cargo test -p eayui-docs --lib audit_dead_clicks -- --ignored --nocapture`.
#[test]
#[ignore = "dev audit, prints a report"]
fn audit_dead_clicks() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    fn signature(arena: &UiArena) -> u64 {
        let mut h = DefaultHasher::new();
        for n in arena.nodes.iter() {
            format!("{:?}{:?}{}", n.kind, n.style, n.children.len()).hash(&mut h);
        }
        h.finish()
    }
    fn label(arena: &UiArena, id: eayui_core::NodeId) -> String {
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            let Some(node) = arena.nodes.get(n) else {
                continue;
            };
            if let eayui_core::element::NodeKind::Text { content, .. } = &node.kind
                && !content.trim().is_empty()
            {
                return content.chars().take(40).collect();
            }
            stack.extend(node.children.iter().rev());
        }
        "<no text>".into()
    }
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    // Animations jump straight to their target so state changes show up at once.
    arena.prefers_reduced_motion = true;
    arena.reduced_motion = true;
    let mut app = DocsApp::default();
    let open = |app: &mut DocsApp, idx: usize| {
        app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
        app.handle_action(ACT_DETAIL_TAB_PREVIEW);
    };
    // Chrome actions (sidebar, header) show up on every page: skip them.
    let actions_on = |app: &mut DocsApp, arena: &mut UiArena, idx: usize| {
        open(app, idx);
        arena.clear();
        app.view(arena, &theme);
        arena
            .nodes
            .iter()
            .filter_map(|n| n.on_click)
            .collect::<std::collections::HashSet<_>>()
    };
    let chrome: std::collections::HashSet<_> = actions_on(&mut app, &mut arena, 0)
        .intersection(&actions_on(&mut app, &mut arena, 70))
        .copied()
        .collect();
    let mut total = 0;
    for (idx, doc) in COMPONENTS.iter().enumerate() {
        open(&mut app, idx);
        arena.clear();
        app.view(&mut arena, &theme);
        let targets: Vec<_> = arena
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| n.on_click.map(|a| (a, i)))
            .filter(|(a, _)| !chrome.contains(a))
            // TOC links only scroll.
            .filter(|(a, _)| !(ACT_TOC_SECTION_BASE..ACT_TOC_SECTION_BASE + 20).contains(a))
            .collect();
        let click = |app: &mut DocsApp, arena: &mut UiArena, action| {
            if !arena.auto_field_click(Some(action)) && !arena.auto_state_action(action) {
                app.handle_action(action);
            }
            arena.clear();
            app.view(arena, &theme);
            signature(arena)
        };
        let pool: Vec<_> = targets.iter().map(|t| t.0).take(40).collect();
        let mut seen = std::collections::HashSet::new();
        let mut dead = Vec::new();
        for (action, node) in targets {
            if !seen.insert(action) {
                continue;
            }
            open(&mut app, idx);
            arena.clear();
            app.view(&mut arena, &theme);
            let what = label(&arena, node);
            let before = signature(&arena);
            if click(&mut app, &mut arena, action) != before {
                continue;
            }
            // Maybe it was already selected: change something else first, then retry.
            let live = pool.iter().filter(|&&b| b != action).any(|&b| {
                open(&mut app, idx);
                let after_b = click(&mut app, &mut arena, b);
                click(&mut app, &mut arena, action) != after_b
            });
            if !live {
                dead.push(format!("{action}:{what:?}"));
            }
        }
        if !dead.is_empty() {
            total += dead.len();
            println!("{} ({}): {}", doc.name, dead.len(), dead.join(", "));
        }
    }
    println!("TOTAL dead clicks: {total}");
}

/// Dev audit: clicks every action on every component page; when the click leaves a
/// field claiming keyboard capture, types `zq` and reports fields where the typed
/// text never shows up. Run with
/// `cargo test -p eayui-docs --lib audit_untypeable -- --ignored --nocapture`.
#[test]
#[ignore = "dev audit, prints a report"]
fn audit_untypeable_fields() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut app = DocsApp::default();
    let shows = |arena: &UiArena, needle: &str| {
        arena.nodes.iter().any(|n| {
            matches!(&n.kind, eayui_core::element::NodeKind::Text { content, .. } if content.contains(needle))
        })
    };
    let mut total = 0;
    for (idx, doc) in COMPONENTS.iter().enumerate() {
        let open = |app: &mut DocsApp| {
            app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
            app.handle_action(ACT_DETAIL_TAB_PREVIEW);
        };
        open(&mut app);
        arena.clear();
        app.view(&mut arena, &theme);
        let mut actions: Vec<_> = arena.nodes.iter().filter_map(|n| n.on_click).collect();
        actions.dedup();
        let mut bad = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for action in actions {
            if !seen.insert(action) {
                continue;
            }
            open(&mut app);
            app.focused_field = None;
            arena.auto_field_click(None);
            if !arena.auto_field_click(Some(action)) && !arena.auto_state_action(action) {
                app.handle_action(action);
            }
            arena.clear();
            app.view(&mut arena, &theme);
            if !arena.text_capture || app.route != Route::ComponentDetail(doc.id) {
                continue;
            }
            for t in ["z", "q"] {
                if !arena.auto_field_insert(t) {
                    app.on_text_input(t);
                }
            }
            arena.clear();
            app.view(&mut arena, &theme);
            if !shows(&arena, "zq") {
                bad.push(action);
            }
        }
        if !bad.is_empty() {
            total += bad.len();
            println!("{} ({}): {bad:?}", doc.name, bad.len());
        }
    }
    println!("TOTAL untypeable: {total}");
}

#[test]
fn palette_search_types_immediately_and_lets_go_when_closed() {
    use crate::fields::FIELD_PALETTE;
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut app = DocsApp::default();
    app.on_key_char("k", ModifiersState::SUPER); // Cmd+K
    assert!(app.palette_open);
    app.view(&mut arena, &theme);
    assert_eq!(
        arena.focused_auto_field(),
        Some(FIELD_PALETTE),
        "focused on open"
    );
    arena.auto_field_insert("but");
    for (f, t) in arena.take_auto_field_changes() {
        app.on_field_change(f, &t);
    }
    assert_eq!(app.palette_query, "but");
    // Escape blurs the field and still reaches the app, which closes the palette.
    assert!(!arena.auto_field_key_named(NamedKey::Escape, false, false, false));
    app.on_key_named(NamedKey::Escape, ModifiersState::empty());
    assert!(!app.palette_open);
    arena.clear();
    app.view(&mut arena, &theme);
    assert_eq!(arena.focused_auto_field(), None);
}

#[test]
fn virtual_list_rows_select_and_jump() {
    use crate::previews::{ACT_SG_VIRTUAL_JUMP_BASE, ACT_SG_VIRTUAL_ROW_BASE};
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut app = DocsApp::default();
    let idx = COMPONENTS
        .iter()
        .position(|d| d.name == "VirtualList")
        .unwrap();
    app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
    app.view(&mut arena, &theme);
    app.handle_action(ACT_SG_VIRTUAL_ROW_BASE + 42);
    assert_eq!(app.preview.scroll_gestures.virtual_selected, Some(42));
    app.handle_action(ACT_SG_VIRTUAL_JUMP_BASE + 1);
    arena.clear();
    app.view(&mut arena, &theme);
    assert_eq!(app.preview.scroll_gestures.virtual_selected, Some(500_000));
    assert!(arena.scroll_offset(crate::previews::SCROLL_PREVIEW_VIRTUAL) > 14_000_000.0);
}

#[test]
fn chrome_messages_and_their_old_ids_do_the_same_thing() {
    let component = crate::Msg::SelectComponent(3);
    let by_message = {
        let mut app = DocsApp::new(Route::Home);
        app.apply(component);
        app.route
    };
    let by_id = {
        let mut app = DocsApp::new(Route::Home);
        app.handle_action(crate::ACT_SELECT_COMPONENT_BASE + 3);
        app.route
    };
    assert_eq!(by_message, by_id);
    assert_eq!(by_message, Route::ComponentDetail(COMPONENTS[3].id));

    let mut app = DocsApp::new(Route::Home);
    app.apply(crate::Msg::Nav(crate::Nav::Blocks));
    assert_eq!(app.route, Route::Blocks);

    // A message reaches the app through the engine's table, not through a numeric id.
    let mut arena = eayui_core::UiArena::default();
    arena.clear();
    let id = arena.message(crate::Msg::Nav(crate::Nav::Charts));
    assert_eq!(
        arena.message_for::<crate::Msg>(id),
        Some(crate::Msg::Nav(crate::Nav::Charts))
    );
}

#[test]
fn preview_messages_stand_for_their_old_ids() {
    use crate::PreviewMsg;
    use crate::previews::*;
    assert_eq!(PreviewMsg::Primary.action_id(), ACT_PREVIEW_PRIMARY);
    assert_eq!(PreviewMsg::Switch.action_id(), ACT_PREVIEW_SWITCH);
    assert_eq!(PreviewMsg::Tabs(2).action_id(), ACT_PREVIEW_TABS_BASE + 2);
    assert_eq!(
        PreviewMsg::SizeSm.action_id(),
        crate::anchors::ACT_MATRIX_SIZE_SM
    );

    // A message on a preview node reaches the same handler as the old id.
    let mut by_msg = DocsApp::new(Route::ComponentDetail(crate::catalog::ComponentId::Switch));
    by_msg.apply(crate::Msg::Preview(PreviewMsg::Switch));
    let mut by_id = DocsApp::new(Route::ComponentDetail(crate::catalog::ComponentId::Switch));
    by_id.handle_action(ACT_PREVIEW_SWITCH);
    assert_eq!(by_msg.preview.switch_on, by_id.preview.switch_on);
}

#[test]
fn demo_messages_stand_for_their_old_ids() {
    use crate::previews::*;
    use crate::{DemoMsg, DpMsg, MpMsg};
    assert_eq!(
        DemoMsg::Dp(DpMsg::BasicToggle).action_id(),
        ACT_DP_BASIC_TOGGLE
    );
    assert_eq!(
        DemoMsg::Dp(DpMsg::BasicDay(3)).action_id(),
        ACT_DP_BASIC_DAY_BASE + 3
    );
    assert_eq!(DemoMsg::Mp(MpMsg::AudioPlay).action_id(), ACT_MP_AUDIO_PLAY);

    let mut by_msg = DocsApp::new(Route::ComponentDetail(
        crate::catalog::ComponentId::DatePicker,
    ));
    by_msg.apply(crate::Msg::Demo(DemoMsg::Dp(DpMsg::BasicToggle)));
    let mut by_id = DocsApp::new(Route::ComponentDetail(
        crate::catalog::ComponentId::DatePicker,
    ));
    by_id.handle_action(ACT_DP_BASIC_TOGGLE);
    assert_eq!(by_msg.preview.dp_basic_open, by_id.preview.dp_basic_open);
}

#[test]
fn page_messages_stand_for_their_old_ids() {
    use crate::page_msg::{BenchPageMsg, ChartsPageMsg, GlassPageMsg, PageMsg};
    assert_eq!(
        PageMsg::Charts(ChartsPageMsg::ChartsGalleryClose).action_id(),
        crate::previews::ACT_CHARTS_GALLERY_CLOSE
    );
    assert_eq!(
        PageMsg::Bench(BenchPageMsg::BenchModeBase(2)).action_id(),
        crate::benchmarks::ACT_BENCH_MODE_BASE + 2
    );
    assert_eq!(
        PageMsg::Glass(GlassPageMsg::GlassPresetBase(1)).action_id(),
        crate::glass_popover::ACT_GLASS_PRESET_BASE + 1
    );

    let mut by_msg = DocsApp::new(Route::ComponentDetail(crate::catalog::ComponentId::Button));
    by_msg.apply(crate::Msg::from(
        crate::page_msg::DetailPageMsg::DetailTabCode,
    ));
    let mut by_id = DocsApp::new(Route::ComponentDetail(crate::catalog::ComponentId::Button));
    by_id.handle_action(crate::anchors::ACT_DETAIL_TAB_CODE);
    assert_eq!(by_msg.detail_tab, by_id.detail_tab);
}

#[test]
fn block_messages_stand_for_their_old_ids() {
    use crate::block_msg::{BlockMsg, ExplorerBlockMsg};
    assert_eq!(
        BlockMsg::Explorer(ExplorerBlockMsg::BlocksToggleSidebar).action_id(),
        crate::blocks::state::ACT_BLOCKS_TOGGLE_SIDEBAR
    );
    assert_eq!(
        BlockMsg::Explorer(ExplorerBlockMsg::BlocksFaqBase(2)).action_id(),
        crate::blocks::state::ACT_BLOCKS_FAQ_BASE + 2
    );

    let mut by_msg = DocsApp::new(Route::Blocks);
    by_msg.apply(crate::Msg::from(ExplorerBlockMsg::BlocksToggleSidebar));
    let mut by_id = DocsApp::new(Route::Blocks);
    by_id.handle_action(crate::blocks::state::ACT_BLOCKS_TOGGLE_SIDEBAR);
    assert!(!by_msg.blocks.sidebar_open && !by_id.blocks.sidebar_open);
}

#[test]
fn all_rendered_actions_are_typed_messages() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut legacy = std::collections::BTreeMap::<u64, String>::new();

    let check_route = |app: &DocsApp,
                       arena: &mut UiArena,
                       tag: &str,
                       check_drag: bool,
                       legacy: &mut std::collections::BTreeMap<u64, String>| {
        arena.clear();
        app.view(arena, &theme);
        for n in &arena.nodes {
            let drag = if check_drag { n.on_drag } else { None };
            for id in n.on_click.into_iter().chain(drag) {
                if id != 0
                    && id != crate::previews::ACT_PREVIEW_SECONDARY.id()
                    && id < (1u64 << 48)
                    && !eayui_core::is_message_id(id)
                {
                    legacy.entry(id).or_insert_with(|| tag.to_string());
                }
            }
        }
    };

    for route in [
        Route::Home,
        Route::Docs,
        Route::ComponentsIndex,
        Route::Blocks,
        Route::Ai,
        Route::Charts,
        Route::Icons,
        Route::Themes,
        Route::Typeset,
        Route::Motion,
        Route::Benchmarks,
        Route::Skills,
        Route::Changelog,
    ] {
        let app = DocsApp::new(route);
        check_route(&app, &mut arena, &format!("{route:?}"), true, &mut legacy);
    }

    for doc in crate::catalog::COMPONENTS {
        let app = DocsApp::new(Route::ComponentDetail(doc.id));
        let check_drag = doc.id != crate::catalog::ComponentId::DragDrop;
        check_route(&app, &mut arena, doc.slug, check_drag, &mut legacy);
    }

    assert!(
        legacy.is_empty(),
        "found {} legacy numeric actions: {legacy:?}",
        legacy.len()
    );
}

#[test]
fn context_menu_right_click_end_to_end() {
    use eayui_core::{layout::compute_layout, text::TextEngine};

    let mut app = DocsApp::new(Route::ComponentDetail(
        crate::catalog::ComponentId::ContextMenu,
    ));
    let mut arena = UiArena::default();
    let mut te = TextEngine::new();
    arena.viewport_width = 1920.0;
    arena.viewport_height = 1080.0;
    let theme = app.theme;

    let root = app.view(&mut arena, &theme);
    compute_layout(&mut arena, root, 1920.0, 1080.0, &mut te).unwrap();

    let (trigger_act, b) = arena
        .nodes
        .iter()
        .find_map(|n| Some((n.on_context_menu?, n.computed_bounds)))
        .expect("context menu demo has a right-clickable trigger surface");
    let cx = b.x + b.width * 0.65;
    let cy = b.y + b.height * 0.6;
    assert_eq!(arena.hit_test_context_menu(cx, cy), Some(trigger_act));

    let msg = arena
        .message_for::<crate::Msg>(trigger_act)
        .expect("trigger carries typed Msg");
    arena.context_menu_anchor = Some((cx, cy));
    app.update(msg);
    assert!(
        app.preview.ctx_demo.open[0],
        "right-click must toggle slot 0 open (not collide with Combobox IDs)"
    );

    arena.step_animations(0.016);
    arena.clear();
    let root2 = app.view(&mut arena, &theme);
    compute_layout(&mut arena, root2, 1920.0, 1080.0, &mut te).unwrap();
    let menu_bounds = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label == "Context menu")
        })
        .expect("ContextMenu panel renders when opened")
        .computed_bounds;
    assert!(
        (menu_bounds.x - cx).abs() < 12.0 && (menu_bounds.y - cy).abs() < 12.0,
        "menu {menu_bounds:?} should open near right-click anchor ({cx}, {cy})"
    );

    // Right-clicking outside the panel dismisses via the full-window scrim.
    let dismiss_act = arena
        .hit_test_context_menu(40.0, 40.0)
        .expect("dismiss scrim handles outside right-click");
    let dismiss_msg = arena
        .message_for::<crate::Msg>(dismiss_act)
        .expect("dismiss scrim carries typed Msg");
    app.update(dismiss_msg);
    assert!(
        !app.preview.ctx_demo.open[0],
        "outside right-click must dismiss the open ContextMenu"
    );
}
