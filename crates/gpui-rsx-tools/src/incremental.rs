//! Reuse macro boundaries when an edit is confined to one previously balanced body.
use crate::{MacroCall, RustAnalysis, discovery};
use std::ops::Range;
use std::sync::Arc;

fn common_edges(source: &str, old: &str) -> (usize, usize) {
    let shared = source.len().min(old.len());
    let mut prefix = 0;
    let mut suffix = 0;
    let left = source.as_bytes();
    let right = old.as_bytes();
    const BLOCK: usize = 128;
    while prefix + BLOCK <= shared && left[prefix..prefix + BLOCK] == right[prefix..prefix + BLOCK]
    {
        prefix += BLOCK;
    }
    while prefix < shared && left[prefix] == right[prefix] {
        prefix += 1;
    }
    while !source.is_char_boundary(prefix) || !old.is_char_boundary(prefix) {
        prefix -= 1;
    }
    while suffix + BLOCK <= shared - prefix
        && left[left.len() - suffix - BLOCK..left.len() - suffix]
            == right[right.len() - suffix - BLOCK..right.len() - suffix]
    {
        suffix += BLOCK;
    }
    while suffix < shared - prefix
        && left[left.len() - suffix - 1] == right[right.len() - suffix - 1]
    {
        suffix += 1;
    }
    while !source.is_char_boundary(source.len() - suffix)
        || !old.is_char_boundary(old.len() - suffix)
    {
        suffix -= 1;
    }
    (prefix, suffix)
}

pub(crate) struct IncrementalCalls {
    pub(crate) calls: Vec<MacroCall>,
    pub(crate) scopes: Vec<Arc<discovery::Bindings>>,
    /// Range of indices in `previous.calls` that were replaced (outer + its old nested calls).
    pub(crate) replaced: Range<usize>,
    /// Number of new calls inserted at `replaced.start` (edited outer + its new nested calls).
    pub(crate) inserted: usize,
}

pub(crate) fn calls(source: &str, old: &str, previous: &RustAnalysis) -> Option<IncrementalCalls> {
    if previous.call_scopes.len() != previous.calls.len()
        || previous
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.as_deref() == Some("rsx/rust-syntax"))
    {
        return None;
    }
    let (prefix, suffix) = common_edges(source, old);
    reuse_boundaries(source, old, previous, prefix, suffix)
}

fn reuse_boundaries(
    source: &str,
    old: &str,
    previous: &RustAnalysis,
    prefix: usize,
    suffix: usize,
) -> Option<IncrementalCalls> {
    if prefix == source.len() && prefix == old.len() {
        return Some(IncrementalCalls {
            calls: previous.calls.clone(),
            scopes: previous.call_scopes.clone(),
            replaced: 0..0,
            inserted: 0,
        });
    }
    let old_end = old.len() - suffix;
    let (outer_idx, outer) = previous
        .calls
        .iter()
        .enumerate()
        .filter(|(_, call)| call.start <= prefix && old_end <= call.end)
        .max_by_key(|(_, call)| call.end - call.start)?;
    let outer_scope = Arc::clone(&previous.call_scopes[outer_idx]);
    let delta = source.len() as isize - old.len() as isize;
    let end = outer.end.checked_add_signed(delta)?;
    let body = source.get(outer.start..end)?;
    // Wrapping also rejects a trailing line comment that would swallow the outer delimiter.
    let wrapped: proc_macro2::TokenStream = format!("{{{body}}}").parse().ok()?;
    if wrapped.into_iter().count() != 1 {
        return None;
    }
    let (inner_calls, inner_scopes) =
        discovery::scan_body_with_bindings(body, Arc::clone(&outer_scope))?;
    let mut replaced_end = outer_idx + 1;
    while replaced_end < previous.calls.len() {
        let call = &previous.calls[replaced_end];
        if call.start >= outer.start && call.end <= outer.end {
            replaced_end += 1;
        } else {
            break;
        }
    }
    let inserted = 1 + inner_calls.len();
    let mut calls =
        Vec::with_capacity(previous.calls.len() - (replaced_end - outer_idx) + inserted);
    let mut scopes = Vec::with_capacity(calls.capacity());
    calls.extend_from_slice(&previous.calls[..outer_idx]);
    scopes.extend(previous.call_scopes[..outer_idx].iter().cloned());
    calls.push(MacroCall {
        end,
        ..outer.clone()
    });
    scopes.push(outer_scope);
    for (call, scope) in inner_calls.into_iter().zip(inner_scopes) {
        calls.push(MacroCall {
            name: call.name,
            start: outer.start + call.start,
            end: outer.start + call.end,
        });
        scopes.push(scope);
    }
    for (call, scope) in previous.calls[replaced_end..]
        .iter()
        .zip(&previous.call_scopes[replaced_end..])
    {
        calls.push(MacroCall {
            name: call.name.clone(),
            start: call.start.checked_add_signed(delta)?,
            end: call.end.checked_add_signed(delta)?,
        });
        scopes.push(Arc::clone(scope));
    }
    Some(IncrementalCalls {
        calls,
        scopes,
        replaced: outer_idx..replaced_end,
        inserted,
    })
}

#[cfg(test)]
mod stages;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{analyze_rust_document, nested_macro_calls};
    use gpui_rsx_core::ClassMode;

    fn previous(source: &str) -> RustAnalysis {
        analyze_rust_document(source, ClassMode::PERMISSIVE)
    }

    #[test]
    fn block_edges_match_unicode_scalar_comparisons() {
        for padding in [0, 1, 125, 126, 127, 128, 129, 255, 513] {
            let pad = "a".repeat(padding);
            for (before, after) in [
                ("", ""),
                ("中", "丰"),
                ("😀", "😁"),
                ("文", ""),
                ("", "\r\n"),
            ] {
                let old = format!("{pad}{before}😀{pad}");
                let new = format!("{pad}{after}😀{pad}");
                let prefix: usize = old
                    .chars()
                    .zip(new.chars())
                    .take_while(|(old, new)| old == new)
                    .map(|(ch, _)| ch.len_utf8())
                    .sum();
                let suffix: usize = old[prefix..]
                    .chars()
                    .rev()
                    .zip(new[prefix..].chars().rev())
                    .take_while(|(old, new)| old == new)
                    .map(|(ch, _)| ch.len_utf8())
                    .sum();
                assert_eq!(common_edges(&new, &old), (prefix, suffix));
            }
        }
    }

    #[test]
    fn unchanged_sources_reuse_the_previous_calls() {
        let source = "fn view(){ rsx!{<div/>}; }";
        let old = previous(source);
        let reused = calls(source, source, &old).unwrap().calls;
        assert_eq!(reused, old.calls);
    }

    #[test]
    fn edits_inside_one_body_rescan_only_that_body() {
        let old = "fn view(){ rsx!{<div/>}; fn other(){} }";
        let analysis = previous(old);
        let changed = "fn view(){ rsx!{<div class=\"flex\"/>}; fn other(){} }";
        let reused = calls(changed, old, &analysis).unwrap().calls;
        let full = nested_macro_calls(changed).unwrap();
        assert_eq!(reused, full);
    }

    #[test]
    fn ordinary_imports_and_class_attributes_keep_the_fast_path() {
        let old = "use gpui_rsx::rsx; fn render(){rsx!{<div class=\"flex\"/>};}";
        let changed = old.replace("flex", "flex-col");
        assert_eq!(
            calls(&changed, old, &previous(old)).unwrap().calls,
            nested_macro_calls(&changed).unwrap()
        );
    }

    #[test]
    fn edits_shift_later_calls_by_the_length_delta() {
        let old = "fn a(){ rsx!{<div/>}; rsx!{<span/>}; }";
        let analysis = previous(old);
        let changed = "fn a(){ rsx!{<div class=\"flex flex-col\"/>}; rsx!{<span/>}; }";
        let reused = calls(changed, old, &analysis).unwrap().calls;
        assert_eq!(reused, nested_macro_calls(changed).unwrap());

        // Shrinking a body moves the second call backwards.
        let shrunk = "fn a(){ rsx!{<i/>}; rsx!{<span/>}; }";
        assert_eq!(
            calls(shrunk, changed, &previous(changed)).unwrap().calls,
            nested_macro_calls(shrunk).unwrap()
        );
    }

    #[test]
    fn structural_edits_fall_back_to_a_full_scan() {
        for (old, changed) in [
            ("fn view(){ rsx!{<div/>}; }", "fn view(){ other!{<div/>}; }"),
            ("fn view(){ rsx!{<div/>}; }", "fn view(){ /* moved */ }"),
            ("fn f(){}", "fn f(){ rsx!{<div/>}; }"),
        ] {
            let analysis = previous(old);
            assert!(
                calls(changed, old, &analysis).is_none(),
                "{old:?} -> {changed:?}"
            );
        }
    }

    #[test]
    fn a_trailing_line_comment_cannot_swallow_the_outer_delimiter() {
        let old = "fn view(){ rsx!{<div/>}; }";
        let changed = "fn view(){ rsx!{<div/> // trailing}; }";
        assert!(calls(changed, old, &previous(old)).is_none());
    }
}
