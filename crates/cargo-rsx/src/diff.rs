//! Minimal unified diff formatter for `--diff` and `--dry-run` previews.
use std::fmt::Write;
use std::path::Path;

pub(super) fn unified(path: &Path, old: &str, new: &str) -> String {
    if old == new {
        return String::new();
    }
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let mut out = String::new();
    let _ = writeln!(out, "--- a/{}", path.display());
    let _ = writeln!(out, "+++ b/{}", path.display());

    // Find first and last differing lines to emit a compact hunk.
    let prefix = old_lines
        .iter()
        .zip(&new_lines)
        .take_while(|(a, b)| a == b)
        .count();
    let old_rem = &old_lines[prefix..];
    let new_rem = &new_lines[prefix..];
    let suffix = old_rem
        .iter()
        .rev()
        .zip(new_rem.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();

    let old_end = old_lines.len() - suffix;
    let new_end = new_lines.len() - suffix;
    let ctx_start = prefix.saturating_sub(3);
    let old_ctx_end = (old_end + 3).min(old_lines.len());
    let new_ctx_end = (new_end + 3).min(new_lines.len());
    let old_count = old_ctx_end - ctx_start;
    let new_count = new_ctx_end - ctx_start;
    let _ = writeln!(
        out,
        "@@ -{},{} +{},{} @@",
        ctx_start + 1,
        old_count,
        ctx_start + 1,
        new_count
    );
    for line in &old_lines[ctx_start..prefix] {
        let _ = writeln!(out, " {line}");
    }
    for line in &old_lines[prefix..old_end] {
        let _ = writeln!(out, "-{line}");
    }
    for line in &new_lines[prefix..new_end] {
        let _ = writeln!(out, "+{line}");
    }
    for line in &old_lines[old_end..old_ctx_end] {
        let _ = writeln!(out, " {line}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_diff_is_empty_for_identical_inputs_and_shows_hunk_for_changes() {
        assert!(unified(Path::new("a.rs"), "same\n", "same\n").is_empty());
        let diff = unified(
            Path::new("src/view.rs"),
            "fn f() {\n    rsx! { <div class=\"gap-4\" /> };\n}\n",
            "fn f() {\n    rsx! { <div class=\"gap-8\" /> };\n}\n",
        );
        assert!(diff.contains("--- a/src/view.rs"));
        assert!(diff.contains("+++ b/src/view.rs"));
        assert!(diff.contains("-    rsx! { <div class=\"gap-4\" /> };"));
        assert!(diff.contains("+    rsx! { <div class=\"gap-8\" /> };"));
    }
}
