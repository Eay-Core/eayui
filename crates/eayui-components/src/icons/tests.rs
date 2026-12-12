use super::*;
use eayui_core::{EayTheme, UiArena};

#[test]
fn icon_should_allocate_geometric_primitives_inside_square_bounds() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let id = Icon::new(IconKind::Plus).size(16.0).build(&mut arena, &t);
    assert_eq!(arena.nodes[id].style.width, Some(16.0));
    assert_eq!(arena.nodes[id].style.height, Some(16.0));
    assert_eq!(arena.nodes[id].children.len(), 2);
}

#[test]
fn all_icon_kinds_should_render_non_empty_geometry() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    let all = [
        IconKind::ChevronDown,
        IconKind::ChevronUp,
        IconKind::ChevronRight,
        IconKind::ChevronLeft,
        IconKind::ArrowRight,
        IconKind::ArrowLeft,
        IconKind::Check,
        IconKind::Close,
        IconKind::Plus,
        IconKind::Minus,
        IconKind::Search,
        IconKind::Copy,
        IconKind::Menu,
        IconKind::Grid,
        IconKind::Sun,
        IconKind::Moon,
        IconKind::Command,
        IconKind::Sparkles,
        IconKind::Folder,
        IconKind::File,
        IconKind::Star,
        IconKind::Eye,
        IconKind::EyeOff,
        IconKind::Settings,
        IconKind::Info,
        IconKind::AlertTriangle,
        IconKind::Calendar,
        IconKind::Clock,
        IconKind::GitHub,
        IconKind::Trash,
        IconKind::HardDrive,
    ];
    for kind in all {
        let id = Icon::new(kind).size(16.0).build(&mut arena, &t);
        assert!(
            !arena.nodes[id].children.is_empty(),
            "icon {kind:?} should emit at least one SDF primitive"
        );
    }
}
