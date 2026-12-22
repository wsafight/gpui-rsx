//! Shared, host-independent tooling. Positions are UTF-8 byte offsets into the input.
pub mod a11y;
mod class_tokens;
pub mod completion;
pub mod components;
#[cfg(feature = "convert")]
pub mod convert;
mod diagnostics;
mod discovery;
pub mod fix;
pub mod format;
mod incremental;
pub mod inspect;
mod lines;
pub use lines::LineIndex;
pub mod perf;
mod reuse;
pub use class_tokens::{ClassToken, ClassTokenKind};
pub mod preview;

use gpui_rsx_core::queries::static_class_literals;
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody, RsxElement, RsxNode};
use gpui_rsx_core::{ClassMode, SpacingScale};
use proc_macro2::{Span, TokenStream};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use syn::{Expr, Lit, spanned::Spanned};

/// Serialized in lowercase (`"error"`, `"warning"`, `"information"`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
}

impl DiagnosticSeverity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Information => "information",
        }
    }
}

impl std::fmt::Display for DiagnosticSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub start: usize,
    pub end: usize,
    pub severity: DiagnosticSeverity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroCall {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Default)]
pub struct RustAnalysis {
    pub components: Vec<components::Component>,
    pub class_tokens: Vec<ClassToken>,
    pub calls: Vec<MacroCall>,
    pub literals: Vec<(usize, usize)>,
    pub diagnostics: Vec<Diagnostic>,
    pub(crate) call_scopes: Vec<Arc<discovery::Bindings>>,
    pub(crate) body_analyses: Vec<Arc<BodyAnalysis>>,
}

pub const MACROS: &[&str] = gpui_rsx_core::MACRO_NAMES;

/// Byte offset of `span` within `source`, which must be the string the span was parsed from.
///
/// `Span::byte_range` resolves through proc-macro2's cached char-to-byte table, so this
/// doesn't rescan `source` from the start for every literal and diagnostic.
pub fn byte_offset(source: &str, span: Span, end: bool) -> usize {
    let range = span.byte_range();
    let mut offset = if end { range.end } else { range.start }.min(source.len());
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Top-level RSX macro calls, in source order. Their ranges never overlap, so callers may
/// rewrite each body independently.
pub fn macro_calls(source: &str) -> Result<Vec<MacroCall>, String> {
    discovery::calls(source, false)
}

/// Every RSX macro call, including calls nested inside another call's body (for example
/// `rsx!` inside an `if` child). Outer calls come before the calls they contain.
pub fn nested_macro_calls(source: &str) -> Result<Vec<MacroCall>, String> {
    discovery::calls(source, true)
}

pub fn macro_invocations(source: &str) -> Result<Vec<MacroCall>, String> {
    discovery::calls_with_spelling(source, true, true)
}

/// The innermost call whose body contains `offset`.
pub fn call_at(calls: &[MacroCall], offset: usize) -> Option<&MacroCall> {
    calls
        .iter()
        .filter(|call| offset >= call.start && offset <= call.end)
        .min_by_key(|call| call.end - call.start)
}

pub fn mode_for(name: &str, mode: ClassMode) -> ClassMode {
    let strict = name == "rsx_strict" || (mode.is_strict() && name != "rsx_permissive");
    let scale = if name == "rsx_tw" {
        SpacingScale::Tailwind
    } else {
        mode.scale()
    };
    mode.with_strict(strict).with_scale(scale)
}

fn error(source: &str, e: syn::Error) -> Diagnostic {
    let start = byte_offset(source, e.span(), false);
    let end = byte_offset(source, e.span(), true);
    let message = e.to_string();
    let suggestion = if message.starts_with("Bare text is not supported") {
        Some(format!("{:?}", &source[start..end]))
    } else {
        message
            .split("help: Change the closing tag to `</")
            .nth(1)
            .and_then(|rest| rest.split(">`").next())
            .map(str::to_owned)
    };
    Diagnostic {
        start: byte_offset(source, e.span(), false),
        end: byte_offset(source, e.span(), true),
        severity: DiagnosticSeverity::Error,
        code: None,
        message: e.to_string(),
        suggestion,
    }
}

/// Frees the per-thread source map that `span-locations` parsing appends to on every parse.
///
/// Long-lived hosts (LSP, wasm) must call this between requests or memory grows without
/// bound until span offsets overflow `u32`. Any `Span` created before the call becomes invalid,
/// so only call it once results have been reduced to byte offsets.
pub fn release_span_memory() {
    proc_macro2::extra::invalidate_current_thread_spans();
}

pub fn analyze_rust(source: &str, mode: ClassMode) -> Vec<Diagnostic> {
    analyze_rust_diagnostics(source, mode)
}

/// Diagnostics-only document analysis for CLI linting: skips editor color swatches,
/// semantic highlighting tokens and literal range collection while preserving
/// component required-prop checks.
pub fn analyze_rust_diagnostics(source: &str, mode: ClassMode) -> Vec<Diagnostic> {
    if !source.contains("rsx") {
        return Vec::new();
    }
    let components = components::collect(source);
    let (calls, syntax_error) = discovery::scan(source, true);
    let mut diagnostics: Vec<Diagnostic> = syntax_error.into_iter().collect();
    for call in &calls {
        let body = &source[call.start..call.end];
        let body_diags = analyze_body_diagnostics_with_components(
            body,
            mode_for(&call.name, mode.clone()),
            &components,
        );
        diagnostics.extend(body_diags.into_iter().map(|mut diagnostic| {
            diagnostic.start += call.start;
            diagnostic.end += call.start;
            diagnostic
        }));
    }
    diagnostics
}

/// Scans a Rust document once, then parses each RSX macro body once to collect editor state.
pub fn analyze_rust_document(source: &str, mode: ClassMode) -> RustAnalysis {
    analyze_document(source, mode, None, None)
}

/// Like [`analyze_rust_document`], but includes externally indexed components (e.g. from
/// other files in the workspace) when checking required props.
pub fn analyze_rust_document_with_components(
    source: &str,
    mode: ClassMode,
    external_components: &[components::Component],
) -> RustAnalysis {
    analyze_document(source, mode, None, Some(external_components))
}

/// Reanalyzes changed macro bodies while reusing diagnostics and literal ranges for
/// unchanged bodies. Edits confined to a balanced macro rescan only that body;
/// structural edits fall back to scanning the Rust token stream. `mode` must match
/// the mode used for `previous`; configuration changes require a full analysis.
pub fn update_rust_document(
    source: &str,
    mode: ClassMode,
    previous_source: &str,
    previous: &RustAnalysis,
) -> RustAnalysis {
    analyze_document(source, mode, Some((previous_source, previous)), None)
}

/// Like [`update_rust_document`], using the provided merged component set (local + imported).
pub fn update_rust_document_with_components(
    source: &str,
    mode: ClassMode,
    previous_source: &str,
    previous: &RustAnalysis,
    external_components: &[components::Component],
) -> RustAnalysis {
    analyze_document(
        source,
        mode,
        Some((previous_source, previous)),
        Some(external_components),
    )
}

fn merge_components(
    local: Vec<components::Component>,
    external: Option<&[components::Component]>,
) -> Vec<components::Component> {
    let Some(external) = external else {
        return local;
    };
    let mut merged = local;
    for comp in external {
        if !merged.iter().any(|existing| existing.name == comp.name) {
            merged.push(comp.clone());
        }
    }
    merged
}

fn analyze_document(
    source: &str,
    mode: ClassMode,
    previous: Option<(&str, &RustAnalysis)>,
    external_components: Option<&[components::Component]>,
) -> RustAnalysis {
    if !source.contains("rsx") {
        return RustAnalysis::default();
    }
    let cached = previous.and_then(|(old, analysis)| incremental::calls(source, old, analysis));
    if let Some(inc) = cached {
        let prev = previous.unwrap().1;
        let components = if external_components.is_some() {
            merge_components(components::collect(source), external_components)
        } else {
            prev.components.clone()
        };
        let components_unchanged = components == prev.components;
        let mut body_analyses = Vec::with_capacity(inc.calls.len());
        if components_unchanged && prev.body_analyses.len() == prev.calls.len() {
            body_analyses.extend(prev.body_analyses[..inc.replaced.start].iter().cloned());
            for call in &inc.calls[inc.replaced.start..inc.replaced.start + inc.inserted] {
                let body = &source[call.start..call.end];
                body_analyses.push(Arc::new(analyze_body_with_ranges(
                    body,
                    mode_for(&call.name, mode.clone()),
                    &components,
                )));
            }
            body_analyses.extend(prev.body_analyses[inc.replaced.end..].iter().cloned());
        } else {
            for call in &inc.calls {
                let body = &source[call.start..call.end];
                body_analyses.push(Arc::new(analyze_body_with_ranges(
                    body,
                    mode_for(&call.name, mode.clone()),
                    &components,
                )));
            }
        }
        let mut analysis = RustAnalysis {
            calls: inc.calls,
            call_scopes: inc.scopes,
            components,
            body_analyses,
            ..RustAnalysis::default()
        };
        materialize_body_analyses(&mut analysis);
        return analysis;
    }
    let components = merge_components(components::collect(source), external_components);
    let (calls, call_scopes, syntax_error) = discovery::scan_with_scopes(source, true);
    let mut analysis = RustAnalysis {
        calls,
        call_scopes,
        components,
        diagnostics: syntax_error.into_iter().collect(),
        ..RustAnalysis::default()
    };
    let reusable = previous
        .filter(|(_, previous)| previous.components == analysis.components)
        .map(|(source, previous)| reuse::ReuseIndex::new(source, previous));
    let mut body_analyses = Vec::with_capacity(analysis.calls.len());
    for call in &analysis.calls {
        let body = &source[call.start..call.end];
        let body_analysis = reusable
            .as_ref()
            .and_then(|index| index.get_relative(call, body))
            .unwrap_or_else(|| {
                Arc::new(analyze_body_with_ranges(
                    body,
                    mode_for(&call.name, mode.clone()),
                    &analysis.components,
                ))
            });
        body_analyses.push(body_analysis);
    }
    analysis.body_analyses = body_analyses;
    materialize_body_analyses(&mut analysis);
    analysis
}

fn materialize_body_analyses(analysis: &mut RustAnalysis) {
    let mut total_literals = 0;
    let mut total_tokens = 0;
    let mut total_diags = 0;
    for body in &analysis.body_analyses {
        total_literals += body.literals.len();
        total_tokens += body.class_tokens.len();
        total_diags += body.diagnostics.len();
    }
    analysis.literals.reserve(total_literals);
    analysis.class_tokens.reserve(total_tokens);
    analysis.diagnostics.reserve(total_diags);
    for (call, body) in analysis.calls.iter().zip(&analysis.body_analyses) {
        let base = call.start;
        analysis
            .class_tokens
            .extend(body.class_tokens.iter().map(|t| ClassToken {
                start: base + t.start,
                end: base + t.end,
                kind: t.kind,
                rgba: t.rgba,
            }));
        analysis.literals.extend(
            body.literals
                .iter()
                .map(|&(start, end)| (base + start, base + end)),
        );
        analysis
            .diagnostics
            .extend(body.diagnostics.iter().map(|d| Diagnostic {
                start: base + d.start,
                end: base + d.end,
                severity: d.severity,
                code: d.code.clone(),
                message: d.message.clone(),
                suggestion: d.suggestion.clone(),
            }));
    }
}

pub fn analyze_body(source: &str, mode: ClassMode) -> Vec<Diagnostic> {
    analyze_body_diagnostics_with_components(source, mode, &[])
}

#[derive(Clone, Debug, Default)]
pub(crate) struct BodyAnalysis {
    pub(crate) class_tokens: Vec<ClassToken>,
    pub(crate) literals: Vec<(usize, usize)>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

/// Diagnostics, pretty-printed expansion and static preview of one RSX body.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct BodyReport {
    pub diagnostics: Vec<Diagnostic>,
    pub expansion: Result<String, String>,
    pub preview: Result<String, String>,
}

/// Same results as [`analyze_body`], [`expand`] and [`preview::render`], but parses and
/// expands the body once; the playground calls this on every keystroke.
pub fn report_body(source: &str, mode: ClassMode) -> BodyReport {
    match syn::parse_str::<RsxBody>(source) {
        Ok(body) => {
            let expanded = gpui_rsx_core::generate_body_with_diagnostics(&body, mode.clone());
            let analysis =
                analyze_parsed_body(source, &body, mode.clone(), expanded.diagnostics, false);
            BodyReport {
                diagnostics: analysis.diagnostics,
                expansion: pretty_expansion(expanded.tokens)
                    .map(|code| with_helper_note(code, expanded.uses_inline_runtime)),
                preview: preview::render_body(&body, mode),
            }
        }
        Err(e) => BodyReport {
            expansion: Err(e.to_string()),
            preview: Err(e.to_string()),
            diagnostics: vec![error(source, e)],
        },
    }
}

fn analyze_body_with_ranges(
    source: &str,
    mode: ClassMode,
    components: &[components::Component],
) -> BodyAnalysis {
    match syn::parse_str::<RsxBody>(source) {
        Ok(body) => {
            let semantic = gpui_rsx_core::analyze_semantics(&body, mode.clone());
            let mut result = analyze_parsed_body(source, &body, mode, semantic.diagnostics, true);
            components::diagnostics(source, &body, components, &mut result.diagnostics);
            result
        }
        Err(e) => BodyAnalysis {
            class_tokens: Vec::new(),
            literals: Vec::new(),
            diagnostics: vec![error(source, e)],
        },
    }
}

fn analyze_body_diagnostics_with_components(
    source: &str,
    mode: ClassMode,
    components: &[components::Component],
) -> Vec<Diagnostic> {
    match syn::parse_str::<RsxBody>(source) {
        Ok(body) => {
            let semantic = gpui_rsx_core::analyze_semantics(&body, mode.clone());
            let mut result = analyze_parsed_body(source, &body, mode, semantic.diagnostics, false);
            components::diagnostics(source, &body, components, &mut result.diagnostics);
            result.diagnostics
        }
        Err(e) => vec![error(source, e)],
    }
}

fn analyze_parsed_body(
    source: &str,
    body: &RsxBody,
    mode: ClassMode,
    semantic: Vec<gpui_rsx_core::SemanticDiagnostic>,
    collect_editor_tokens: bool,
) -> BodyAnalysis {
    let mut analysis = BodyAnalysis {
        class_tokens: Vec::new(),
        literals: Vec::new(),
        diagnostics: Vec::new(),
    };
    let mut classes = class_tokens::ClassAnalyzer::new(mode.clone(), collect_editor_tokens);
    walk_body(body, &mut |el| {
        for attr in &el.attributes {
            match attr {
                RsxAttribute::Value { name, value } if name == "class" => {
                    if let Some(literals) = class_literals(attr) {
                        for lit in literals {
                            lint_literal(
                                source,
                                lit,
                                &mut classes,
                                &mut analysis,
                                collect_editor_tokens,
                            );
                        }
                    } else {
                        let mut message = "Dynamic class expression: values are checked at runtime; variants and theme tokens require static strings.".to_owned();
                        if mode.dynamic_runtime_path().is_none() {
                            message.push_str(" For many call sites, generate gpui_rsx::rsx_runtime!() once and set [options] dynamic-runtime = \"rsx_runtime\" in rsx.toml to reduce compilation time (50 call sites saved about 12s in a local release build).");
                        }
                        analysis.diagnostics.push(Diagnostic {
                            start: byte_offset(source, value.span(), false),
                            end: byte_offset(source, value.span(), true),
                            severity: DiagnosticSeverity::Information,
                            code: None,
                            message,
                            suggestion: None,
                        });
                    }
                }
                RsxAttribute::WhenClass { .. } | RsxAttribute::StateClass { .. } => {
                    for lit in class_literals(attr).into_iter().flatten() {
                        lint_literal(
                            source,
                            lit,
                            &mut classes,
                            &mut analysis,
                            collect_editor_tokens,
                        );
                    }
                }
                _ => {}
            }
        }
    });
    diagnostics::semantic_diagnostics(semantic, source, &mut analysis.diagnostics);
    analysis
}

pub(crate) fn class_literals(attr: &RsxAttribute) -> Option<Vec<&syn::LitStr>> {
    match attr {
        RsxAttribute::Value { name, value } if name == "class" => static_class_literals(value),
        RsxAttribute::WhenClass { class_lit, .. } | RsxAttribute::StateClass { class_lit, .. } => {
            Some(vec![class_lit])
        }
        _ => None,
    }
}

/// Returns the literal's source span and, when the content maps byte-for-byte (no escapes),
/// the span of its content. `value` must be `lit.value()`, passed in to avoid re-allocating it.
fn literal_source_range(
    source: &str,
    lit: &syn::LitStr,
    value: &str,
) -> (usize, usize, Option<(usize, usize)>) {
    let start = byte_offset(source, lit.span(), false);
    let end = byte_offset(source, lit.span(), true);
    let raw = &source[start..end];
    let range = raw
        .find('"')
        .map(|i| i + 1)
        .filter(|&prefix| raw.get(prefix..prefix + value.len()) == Some(value))
        .map(|prefix| (start + prefix, start + prefix + value.len()));
    (start, end, range)
}

fn lint_literal(
    source: &str,
    lit: &syn::LitStr,
    classes: &mut class_tokens::ClassAnalyzer,
    analysis: &mut BodyAnalysis,
    collect_editor_tokens: bool,
) {
    let value = lit.value();
    let (start, end, exact_range) = literal_source_range(source, lit, &value);
    classes.collect_literal(&value, (start, end), exact_range, analysis);
    if collect_editor_tokens && let Some(range) = exact_range {
        analysis.literals.push(range);
    }
}

pub fn walk_body(body: &RsxBody, visitor: &mut impl FnMut(&RsxElement)) {
    fn nodes(nodes: &[RsxNode], visitor: &mut impl FnMut(&RsxElement)) {
        for node in nodes {
            match node {
                RsxNode::Element(el) => element(el, visitor),
                RsxNode::For { body, .. } | RsxNode::Fragment(body) => self_nodes(body, visitor),
                _ => {}
            }
        }
    }
    fn self_nodes(body: &[RsxNode], visitor: &mut impl FnMut(&RsxElement)) {
        nodes(body, visitor);
    }
    fn element(el: &RsxElement, visitor: &mut impl FnMut(&RsxElement)) {
        visitor(el);
        nodes(&el.children, visitor);
    }
    match body {
        RsxBody::Single(el) => element(el, visitor),
        RsxBody::Fragment(children) => nodes(children, visitor),
        _ => {}
    }
}

pub fn literal_string(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Str(s) => Some(s.value()),
            _ => None,
        },
        _ => None,
    }
}

/// Pretty-print an expansion as a Rust expression (no GPUI runtime required).
/// Like [`expand`], but omits the dynamic class helper and notes where it is used; for hovers
/// and previews where its ~1,400 lines would bury the call site.
pub fn expand_summary(source: &str, mode: ClassMode) -> Result<String, String> {
    let body = syn::parse_str::<RsxBody>(source).map_err(|e| e.to_string())?;
    let (code, dynamic) = gpui_rsx_core::generate_body_without_runtime(&body, mode);
    pretty_expansion(code).map(|code| with_helper_note(code, dynamic))
}

pub fn expand_summary_for_macro(
    source: &str,
    name: &str,
    mode: ClassMode,
) -> Result<String, String> {
    let mode = mode_for(name, mode);
    if name != "rsx_fragment" {
        return expand_summary(source, mode);
    }
    let body = syn::parse_str::<RsxBody>(source).map_err(|e| e.to_string())?;
    let (code, dynamic) = gpui_rsx_core::generate_fragment_without_runtime(&body, mode);
    pretty_expansion(code).map(|code| with_helper_note(code, dynamic))
}

fn with_helper_note(code: String, dynamic: bool) -> String {
    if dynamic {
        format!(
            "// `__rsx_apply_class` is the dynamic class helper; `cargo rsx expand` shows it.\n{code}"
        )
    } else {
        code
    }
}

pub fn expand(source: &str, mode: ClassMode) -> Result<String, String> {
    pretty_expansion(gpui_rsx_core::expand_str(source, mode).map_err(|e| e.to_string())?)
}

fn pretty_expansion(tokens: TokenStream) -> Result<String, String> {
    let expr = syn::parse2::<Expr>(tokens).map_err(|e| e.to_string())?;
    let file: syn::File = syn::parse_quote! { fn expanded() { #expr; } };
    Ok(prettyplease::unparse(&file))
}

/// Unescaped class literal content ranges, for completions and color previews.
pub fn class_literal_ranges(source: &str) -> Result<Vec<(usize, usize)>, String> {
    let body = syn::parse_str::<RsxBody>(source).map_err(|e| e.to_string())?;
    let mut ranges = Vec::new();
    walk_body(&body, &mut |el| {
        for attr in &el.attributes {
            if let Some(literals) = class_literals(attr) {
                for lit in literals {
                    if let Some(range) = literal_source_range(source, lit, &lit.value()).2 {
                        ranges.push(range);
                    }
                }
            }
        }
    });
    Ok(ranges)
}
