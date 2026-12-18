//! Tests for `code_diff`.

use super::*;

#[test]
fn compute_line_diff_detects_add_remove_and_context() {
    let lines = compute_line_diff("a\nb\nc", "a\nx\nc\nd");
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.kind == CodeDiffKind::Removed)
            .count(),
        1
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.kind == CodeDiffKind::Added)
            .count(),
        2
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.kind == CodeDiffKind::Context)
            .count(),
        2
    );
}

#[test]
fn format_unified_patch_includes_git_headers() {
    let patch = format_unified_patch("src/main.rs", "old", "new");
    assert!(patch.contains("--- a/src/main.rs"));
    assert!(patch.contains("+++ b/src/main.rs"));
    assert!(patch.contains("-old\n+new\n"));
}
