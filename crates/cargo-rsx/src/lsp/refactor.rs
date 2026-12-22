//! LSP handlers for workspace references, safe rename, and auto-import code actions.
use super::document::{Document, class_at, mode_at};
use super::protocol::{LineIndex, path_uri, uri_path};
use gpui_rsx_tools::{
    completion::{self, CompletionContext},
    components::ComponentIndex,
    refactor::{
        RefactorPlan, find_component_references, rename_component, rename_prop, rename_theme_token,
        suggest_component_import,
    },
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn workspace_files(
    docs: &HashMap<String, Document>,
    index: &ComponentIndex,
) -> Vec<(PathBuf, String)> {
    let mut map: HashMap<PathBuf, String> = HashMap::new();
    for (path, _) in index.files() {
        if let Ok(src) = std::fs::read_to_string(path) {
            map.insert(path.to_path_buf(), src);
        }
    }
    for (uri, doc) in docs {
        if let Some(path) = uri_path(uri) {
            map.insert(path, doc.source.clone());
        }
    }
    map.into_iter().collect()
}

fn plan_to_workspace_edit(
    plan: &RefactorPlan,
    docs: &HashMap<String, Document>,
    files: &[(PathBuf, String)],
) -> Value {
    let mut changes = serde_json::Map::new();
    for (path, edits) in &plan.edits {
        let target_uri = path_uri(path);
        let source = docs
            .get(&target_uri)
            .map(|d| d.source.as_str())
            .or_else(|| {
                files
                    .iter()
                    .find(|(p, _)| p == path)
                    .map(|(_, s)| s.as_str())
            });
        let Some(source) = source else {
            continue;
        };
        let lines = LineIndex::new(source);
        let lsp_edits: Vec<Value> = edits
            .iter()
            .map(|e| {
                json!({
                    "range": lines.range(source, e.start, e.end),
                    "newText": e.replacement,
                })
            })
            .collect();
        changes.insert(target_uri, json!(lsp_edits));
    }
    json!({ "changes": changes })
}

pub(super) fn references(
    uri: &str,
    document: &Document,
    cursor: usize,
    docs: &HashMap<String, Document>,
    index: Option<&ComponentIndex>,
) -> Value {
    let Some(index) = index else {
        return json!([]);
    };
    let Some(call) = gpui_rsx_tools::call_at(&document.analysis.calls, cursor) else {
        return json!([]);
    };
    let Some(CompletionContext::Tag { start, end }) =
        completion::context(&document.source[call.start..call.end], cursor - call.start)
    else {
        return json!([]);
    };
    let tag = &document.source[call.start + start..call.start + end];
    let doc_path = uri_path(uri);
    let Some((target_path, comp)) = index.resolve(doc_path.as_deref(), &document.source, tag)
    else {
        return json!([]);
    };
    let files = workspace_files(docs, index);
    let Ok(locs) = find_component_references(index, &files, target_path, &comp.name) else {
        return json!([]);
    };
    let items: Vec<Value> = locs
        .iter()
        .filter_map(|loc| {
            let target_uri = path_uri(&loc.path);
            let src = docs
                .get(&target_uri)
                .map(|d| d.source.as_str())
                .or_else(|| {
                    files
                        .iter()
                        .find(|(p, _)| p == &loc.path)
                        .map(|(_, s)| s.as_str())
                })?;
            let lines = LineIndex::new(src);
            Some(json!({
                "uri": target_uri,
                "range": lines.range(src, loc.start, loc.end),
            }))
        })
        .collect();
    json!(items)
}

pub(super) fn rename(
    uri: &str,
    document: &Document,
    cursor: usize,
    new_name: &str,
    docs: &HashMap<String, Document>,
    index: Option<&ComponentIndex>,
) -> Value {
    // 1. Theme token rename when cursor is on a theme class.
    if let Some((_, _, class)) = class_at(document, cursor) {
        let class_mode = mode_at(Some(document), cursor, uri);
        let base = class.rsplit(':').next().unwrap_or(&class);
        if let Some(theme) = class_mode.theme()
            && let Some(exp) = theme.explain_class(base)
            && let Some(theme_path) = theme.path()
            && let Ok(theme_source) = std::fs::read_to_string(theme_path)
        {
            let mut files = index
                .map(|idx| workspace_files(docs, idx))
                .unwrap_or_else(|| {
                    docs.iter()
                        .filter_map(|(u, d)| uri_path(u).map(|p| (p, d.source.clone())))
                        .collect()
                });
            if let Ok(plan) = rename_theme_token(
                theme,
                theme_path,
                &theme_source,
                &files,
                &exp.token.name,
                new_name,
            ) {
                files.push((theme_path.to_path_buf(), theme_source));
                return plan_to_workspace_edit(&plan, docs, &files);
            }
        }
        return Value::Null;
    }
    // 2. Component or prop rename.
    let Some(index) = index else {
        return Value::Null;
    };
    let Some(call) = gpui_rsx_tools::call_at(&document.analysis.calls, cursor) else {
        return Value::Null;
    };
    let Some(ctx) =
        completion::context(&document.source[call.start..call.end], cursor - call.start)
    else {
        return Value::Null;
    };
    let doc_path = uri_path(uri);
    let files = workspace_files(docs, index);
    match ctx {
        CompletionContext::Tag { start, end } => {
            let tag = &document.source[call.start + start..call.start + end];
            let Some((target_path, comp)) =
                index.resolve(doc_path.as_deref(), &document.source, tag)
            else {
                return Value::Null;
            };
            rename_component(index, &files, target_path, &comp.name, new_name)
                .map(|plan| plan_to_workspace_edit(&plan, docs, &files))
                .unwrap_or(Value::Null)
        }
        CompletionContext::Attribute { tag, start, end } => {
            let attr_name = &document.source[call.start + start..call.start + end];
            let Some((target_path, comp)) =
                index.resolve(doc_path.as_deref(), &document.source, &tag)
            else {
                return Value::Null;
            };
            let snake = camel_to_snake(attr_name);
            let old_prop = comp
                .props
                .iter()
                .find(|p| p.name == attr_name || p.name == snake)
                .map(|p| p.name.as_str());
            let Some(old_prop) = old_prop else {
                return Value::Null;
            };
            rename_prop(index, &files, target_path, &comp.name, old_prop, new_name)
                .map(|plan| plan_to_workspace_edit(&plan, docs, &files))
                .unwrap_or(Value::Null)
        }
    }
}

pub(super) fn auto_import_actions(
    uri: &str,
    document: &Document,
    requested: Option<(usize, usize)>,
    index: Option<&ComponentIndex>,
) -> Vec<Value> {
    let (Some(index), Some(doc_path)) = (index, uri_path(uri)) else {
        return Vec::new();
    };
    let Some((start, _)) = requested else {
        return Vec::new();
    };
    let Some(call) = gpui_rsx_tools::call_at(&document.analysis.calls, start) else {
        return Vec::new();
    };
    let Some(CompletionContext::Tag {
        start: t_start,
        end: t_end,
    }) = completion::context(&document.source[call.start..call.end], start - call.start)
    else {
        return Vec::new();
    };
    let tag = &document.source[call.start + t_start..call.start + t_end];
    if tag.is_empty() || !tag.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
        return Vec::new();
    }
    let Some((import_path, edit)) =
        suggest_component_import(index, Path::new(&doc_path), &document.source, tag)
    else {
        return Vec::new();
    };
    let mut changes = serde_json::Map::new();
    changes.insert(
        uri.to_owned(),
        json!([{
            "range": document.range(edit.start, edit.end),
            "newText": edit.replacement,
        }]),
    );
    vec![json!({
        "title": format!("Import `{import_path}`"),
        "kind": "quickfix",
        "edit": { "changes": changes },
    })]
}

fn camel_to_snake(name: &str) -> String {
    let mut snake = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                snake.push('_');
            }
            snake.push(c.to_ascii_lowercase());
        } else {
            snake.push(c);
        }
    }
    snake
}
