use crate::{Diagnostic, DiagnosticSeverity, MACROS, MacroCall, byte_offset};
use proc_macro2::{TokenStream, TokenTree};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Aliases = HashMap<String, &'static str>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bindings {
    aliases: Aliases,
    shadowed: HashSet<String>,
    foreign_imports: HashSet<String>,
}

fn canonical(name: &str) -> Option<&'static str> {
    MACROS.iter().copied().find(|candidate| *candidate == name)
}

fn identifier(ident: &proc_macro2::Ident) -> String {
    let mut name = ident.to_string();
    if name.starts_with("r#") {
        name.replace_range(..2, "");
    }
    name
}

fn imports(tree: &syn::UseTree, prefix: &mut Vec<String>, bindings: &mut Bindings) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(identifier(&path.ident));
            imports(&path.tree, prefix, bindings);
            prefix.pop();
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                imports(item, prefix, bindings);
            }
        }
        syn::UseTree::Name(name) => bind(&name.ident, &name.ident, prefix, bindings),
        syn::UseTree::Rename(rename) => bind(&rename.ident, &rename.rename, prefix, bindings),
        syn::UseTree::Glob(_) => {}
    }
}

fn bind(
    original: &proc_macro2::Ident,
    local: &proc_macro2::Ident,
    prefix: &[String],
    bindings: &mut Bindings,
) {
    let local = identifier(local);
    bindings.aliases.remove(&local);
    bindings.foreign_imports.remove(&local);
    if local == "_" {
        return;
    }
    if prefix == ["gpui_rsx"]
        && let Some(name) = canonical(&identifier(original))
    {
        bindings.aliases.insert(local, name);
    } else {
        // An explicit foreign binding must not fall back to a same-named GPUI-RSX macro.
        bindings.foreign_imports.insert(local);
    }
}

fn double_colon_before(tokens: &[TokenTree], index: usize) -> bool {
    index >= 2
        && tokens[index - 2..index]
            .iter()
            .all(|token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ':'))
}

/// Returns whether a macro path is absolute and its identifier segments, including the macro.
fn invocation_path(tokens: &[TokenTree], index: usize) -> (bool, Vec<String>) {
    let TokenTree::Ident(name) = &tokens[index] else {
        unreachable!("macro names are identifiers")
    };
    let mut segments = vec![identifier(name)];
    let mut start = index;
    let mut absolute = false;
    while double_colon_before(tokens, start) {
        if start >= 3
            && let TokenTree::Ident(segment) = &tokens[start - 3]
            && !matches!(
                segment.to_string().as_str(),
                "return" | "break" | "yield" | "if" | "else" | "while" | "match" | "in"
            )
        {
            segments.push(identifier(segment));
            start -= 3;
        } else {
            absolute = true;
            break;
        }
    }
    segments.reverse();
    (absolute, segments)
}

fn scan_scope(
    tokens: TokenStream,
    source: &str,
    nested: bool,
    mut bindings: Arc<Bindings>,
    spelled: bool,
    calls: &mut Vec<MacroCall>,
    mut scopes: Option<&mut Vec<Arc<Bindings>>>,
) {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(name) if name == "use")
            && let Some(end) = tokens[index..].iter().position(
                |token| matches!(token, TokenTree::Punct(punct) if punct.as_char() == ';'),
            )
        {
            let item: TokenStream = tokens[index..=index + end].iter().cloned().collect();
            if let Ok(item) = syn::parse2::<syn::ItemUse>(item) {
                imports(&item.tree, &mut Vec::new(), Arc::make_mut(&mut bindings));
            }
        }
    }
    let mut index = 0;
    while index < tokens.len() {
        if let TokenTree::Ident(name) = &tokens[index] {
            if name == "macro_rules"
                && let Some(TokenTree::Punct(bang)) = tokens.get(index + 1)
                && bang.as_char() == '!'
                && let Some(TokenTree::Ident(local)) = tokens.get(index + 2)
                && let Some(TokenTree::Group(_)) = tokens.get(index + 3)
            {
                Arc::make_mut(&mut bindings)
                    .shadowed
                    .insert(identifier(local));
            }
            if let Some(TokenTree::Punct(bang)) = tokens.get(index + 1)
                && bang.as_char() == '!'
                && let Some(TokenTree::Group(group)) = tokens.get(index + 2)
            {
                let local = identifier(name);
                let (absolute, segments) = invocation_path(&tokens, index);
                if local == "stringify"
                    && ((segments.len() == 1
                        && !bindings.shadowed.contains(&local)
                        && !bindings.aliases.contains_key(&local))
                        || (segments.len() == 2 && matches!(segments[0].as_str(), "std" | "core")))
                {
                    index += 3;
                    continue;
                }
                let canonical = if absolute || segments.len() > 1 {
                    // Qualified calls are GPUI-RSX only at exactly `gpui_rsx::<macro>` or
                    // `::gpui_rsx::<macro>`, never merely because their last segment matches.
                    if segments.len() == 2 && segments[0] == "gpui_rsx" {
                        canonical(&local)
                    } else {
                        None
                    }
                } else if bindings.shadowed.contains(&local)
                    || bindings.foreign_imports.contains(&local)
                {
                    None
                } else {
                    bindings
                        .aliases
                        .get(&local)
                        .copied()
                        .or_else(|| canonical(&local))
                };
                if let Some(canonical_name) = canonical {
                    calls.push(MacroCall {
                        name: if spelled {
                            name.to_string()
                        } else {
                            canonical_name.into()
                        },
                        start: byte_offset(source, group.span_open(), true),
                        end: byte_offset(source, group.span_close(), false),
                    });
                    if let Some(scopes) = scopes.as_deref_mut() {
                        scopes.push(Arc::clone(&bindings));
                    }
                    if nested {
                        scan_scope(
                            group.stream(),
                            source,
                            nested,
                            Arc::clone(&bindings),
                            spelled,
                            calls,
                            scopes.as_deref_mut(),
                        );
                    }
                    index += 3;
                    continue;
                }
            }
        }
        if let TokenTree::Group(group) = &tokens[index] {
            let module =
                index >= 2 && matches!(&tokens[index - 2], TokenTree::Ident(name) if name == "mod");
            let inherited = if module
                && (!bindings.aliases.is_empty() || !bindings.foreign_imports.is_empty())
            {
                Arc::new(Bindings {
                    aliases: Aliases::new(),
                    shadowed: bindings.shadowed.clone(),
                    foreign_imports: HashSet::new(),
                })
            } else {
                Arc::clone(&bindings)
            };
            scan_scope(
                group.stream(),
                source,
                nested,
                inherited,
                spelled,
                calls,
                scopes.as_deref_mut(),
            );
        }
        index += 1;
    }
}

pub(crate) fn scan_with_scopes(
    source: &str,
    nested: bool,
) -> (Vec<MacroCall>, Vec<Arc<Bindings>>, Option<Diagnostic>) {
    scan_source_with_scopes(source, nested, false, true)
}

pub(crate) fn scan_body_with_bindings(
    body: &str,
    bindings: Arc<Bindings>,
) -> Option<(Vec<MacroCall>, Vec<Arc<Bindings>>)> {
    let tokens: TokenStream = body.parse().ok()?;
    let mut calls = Vec::new();
    let mut scopes = Vec::new();
    scan_scope(
        tokens,
        body,
        true,
        bindings,
        false,
        &mut calls,
        Some(&mut scopes),
    );
    Some((calls, scopes))
}

pub(crate) fn scan(source: &str, nested: bool) -> (Vec<MacroCall>, Option<Diagnostic>) {
    scan_source(source, nested, false)
}

fn scan_source(source: &str, nested: bool, spelled: bool) -> (Vec<MacroCall>, Option<Diagnostic>) {
    let (calls, _, diagnostic) = scan_source_with_scopes(source, nested, spelled, false);
    (calls, diagnostic)
}

fn scan_source_with_scopes(
    source: &str,
    nested: bool,
    spelled: bool,
    collect_scopes: bool,
) -> (Vec<MacroCall>, Vec<Arc<Bindings>>, Option<Diagnostic>) {
    let mut repaired = Cow::Borrowed(source);
    let mut diagnostic = None;
    for _attempt in 0..32 {
        match repaired.parse::<TokenStream>() {
            Ok(tokens) => {
                let mut calls = Vec::new();
                let mut scopes = Vec::new();
                scan_scope(
                    tokens,
                    source,
                    nested,
                    Arc::new(Bindings::default()),
                    spelled,
                    &mut calls,
                    collect_scopes.then_some(&mut scopes),
                );
                return (calls, scopes, diagnostic);
            }
            Err(error) => {
                let offset = byte_offset(&repaired, error.span(), false);
                diagnostic.get_or_insert_with(|| Diagnostic {
                    start: offset,
                    end: offset + source[offset..].chars().next().map_or(0, char::len_utf8),
                    severity: DiagnosticSeverity::Error,
                    code: Some("rsx/rust-syntax".into()),
                    message: error.to_string(),
                    suggestion: None,
                });
                match repaired.as_bytes().get(offset) {
                    Some(b'(' | b')' | b'[' | b']' | b'{' | b'}') => {
                        repaired.to_mut().replace_range(offset..offset + 1, " ");
                    }
                    Some(_) => repaired.to_mut().truncate(offset),
                    None => break,
                }
            }
        }
    }
    (Vec::new(), Vec::new(), diagnostic)
}

pub(crate) fn calls(source: &str, nested: bool) -> Result<Vec<MacroCall>, String> {
    calls_with_spelling(source, nested, false)
}

pub(crate) fn calls_with_spelling(
    source: &str,
    nested: bool,
    spelled: bool,
) -> Result<Vec<MacroCall>, String> {
    let (calls, diagnostic) = scan_source(source, nested, spelled);
    if calls.is_empty()
        && let Some(diagnostic) = diagnostic
    {
        return Err(diagnostic.message);
    }
    Ok(calls)
}
