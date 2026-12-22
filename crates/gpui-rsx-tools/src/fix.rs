//! Safe automatic fixes for unambiguous RSX diagnostics.
//! Never rewrites expressions with potential side effects or element identities (`key`/`id`).
use crate::{Diagnostic, analyze_rust_diagnostics};
use gpui_rsx_core::ClassMode;

/// Returns whether a diagnostic's suggestion is safe to apply automatically.
pub fn is_safe_fix(diagnostic: &Diagnostic) -> bool {
    if diagnostic.suggestion.is_none() || diagnostic.start >= diagnostic.end {
        return false;
    }
    // Semantic diagnostics with explicit codes (e.g. missing-loop-key, missing-component-prop,
    // conflicting-attribute, rust-syntax) either alter element identity or insert placeholders.
    // Uncoded diagnostics with suggestions are static class typo fixes or bare-text quoting.
    diagnostic.code.is_none()
}

/// Applies all non-overlapping safe fixes in `source`, returning the updated source and the
/// number of fixes applied.
pub fn apply_safe_fixes(source: &str, mode: ClassMode) -> (String, usize) {
    let diagnostics = analyze_rust_diagnostics(source, mode);
    let mut edits: Vec<(usize, usize, &str)> = diagnostics
        .iter()
        .filter(|d| is_safe_fix(d))
        .filter_map(|d| {
            let replacement = d.suggestion.as_deref()?;
            if d.end <= source.len()
                && source.is_char_boundary(d.start)
                && source.is_char_boundary(d.end)
            {
                Some((d.start, d.end, replacement))
            } else {
                None
            }
        })
        .collect();
    if edits.is_empty() {
        return (source.to_owned(), 0);
    }
    edits.sort_by_key(|&(start, end, _)| (start, end));
    // Drop any overlapping edits to guarantee valid splicing.
    let mut non_overlapping: Vec<(usize, usize, &str)> = Vec::with_capacity(edits.len());
    let mut last_end = 0;
    for edit in edits {
        if edit.0 >= last_end {
            last_end = edit.1;
            non_overlapping.push(edit);
        }
    }
    let count = non_overlapping.len();
    let mut result = String::with_capacity(source.len());
    let mut cursor = 0;
    for (start, end, replacement) in non_overlapping {
        result.push_str(&source[cursor..start]);
        result.push_str(replacement);
        cursor = end;
    }
    result.push_str(&source[cursor..]);
    (result, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DiagnosticSeverity;

    #[test]
    fn fixes_unambiguous_class_typos_and_is_idempotent() {
        let source = "fn view() { rsx! { <div class=\"flex-colum gap-4\" /> }; }";
        let (fixed, count) = apply_safe_fixes(source, ClassMode::PERMISSIVE);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            "fn view() { rsx! { <div class=\"flex-col gap-4\" /> }; }"
        );
        let (second, count2) = apply_safe_fixes(&fixed, ClassMode::PERMISSIVE);
        assert_eq!(count2, 0);
        assert_eq!(second, fixed);
    }

    #[test]
    fn skips_identity_and_placeholder_diagnostics() {
        let source =
            "fn view() { rsx! { <div>{for item in items { <button onClick={h} /> }}</div> }; }";
        let (fixed, count) = apply_safe_fixes(source, ClassMode::PERMISSIVE);
        assert_eq!(count, 0);
        assert_eq!(fixed, source);
    }

    #[test]
    fn applies_multiple_independent_typos_across_macros_in_one_pass() {
        let source = "fn a() { rsx! { <div class=\"flex-colum\" /> }; }\n\
                      fn b() { rsx! { <span class=\"justfy-center\" /> }; }";
        let (fixed, count) = apply_safe_fixes(source, ClassMode::PERMISSIVE);
        assert_eq!(count, 2);
        assert!(fixed.contains("flex-col"));
        assert!(fixed.contains("justify-center"));
        assert!(!fixed.contains("flex-colum"));
        assert!(!fixed.contains("justfy-center"));
    }

    #[test]
    fn keeps_byte_offsets_valid_around_unicode_content() {
        let source = "fn view() { rsx! { <div>{\"中文😀\"}<span class=\"flex-colum\" /></div> }; }";
        let (fixed, count) = apply_safe_fixes(source, ClassMode::PERMISSIVE);
        assert_eq!(count, 1);
        assert!(
            fixed.contains("中文😀"),
            "unicode text must survive the splice"
        );
        assert!(fixed.contains("flex-col"));
        // The fixed output must be valid UTF-8 with boundaries intact.
        assert!(fixed.is_char_boundary(fixed.find("flex-col").unwrap()));
    }

    #[test]
    fn rejects_coded_diagnostics_and_malformed_ranges_as_unsafe() {
        let coded = Diagnostic {
            start: 0,
            end: 4,
            severity: DiagnosticSeverity::Error,
            code: Some("rsx/missing-component-prop".into()),
            message: String::new(),
            suggestion: Some("replacement".into()),
        };
        assert!(!is_safe_fix(&coded));

        let empty_range = Diagnostic {
            start: 5,
            end: 5,
            severity: DiagnosticSeverity::Warning,
            code: None,
            message: String::new(),
            suggestion: Some("replacement".into()),
        };
        assert!(!is_safe_fix(&empty_range));

        let no_suggestion = Diagnostic {
            start: 0,
            end: 4,
            severity: DiagnosticSeverity::Warning,
            code: None,
            message: String::new(),
            suggestion: None,
        };
        assert!(!is_safe_fix(&no_suggestion));

        let plain = Diagnostic {
            start: 0,
            end: 4,
            severity: DiagnosticSeverity::Warning,
            code: None,
            message: String::new(),
            suggestion: Some("replacement".into()),
        };
        assert!(is_safe_fix(&plain));
    }

    #[test]
    fn leaves_sources_without_macros_or_typos_untouched() {
        assert_eq!(
            apply_safe_fixes("fn plain() {}", ClassMode::PERMISSIVE),
            ("fn plain() {}".to_owned(), 0)
        );
        let clean = "fn view() { rsx! { <div class=\"flex-col gap-4\" /> }; }";
        assert_eq!(
            apply_safe_fixes(clean, ClassMode::PERMISSIVE),
            (clean.to_owned(), 0)
        );
    }
}
