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
fn docs_app_should_render_home_and_all_140_component_pages_without_panic() {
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
        app.on_action(nav_action);
        arena.clear();
        let _page = app.view(&mut arena, &theme);
    }

    for (idx, doc) in COMPONENTS.iter().enumerate() {
        app.on_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
        assert_eq!(app.route, Route::ComponentDetail(doc.id));
        arena.clear();
        let _preview_root = app.view(&mut arena, &theme);

        app.on_action(ACT_DETAIL_TAB_CODE);
        arena.clear();
        let _code_root = app.view(&mut arena, &theme);

        app.on_action(ACT_DETAIL_TAB_PLAYGROUND);
        arena.clear();
        let _pg_root = app.view(&mut arena, &theme);
    }
}
