//! Engineering-grade refactoring: find component references, auto-import, and safe
//! rename for components, props, and theme tokens. Stops without writing on ambiguity.
mod token;
pub use token::rename_theme_token;

use crate::components::{Component, ComponentIndex, parse_use_imports};
use crate::{byte_offset, discovery, walk_body};
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextEdit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceLocation {
    pub path: PathBuf,
    pub start: usize,
    pub end: usize,
    pub kind: ReferenceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReferenceKind {
    Definition,
    Import,
    ReExport,
    Usage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactorPlan {
    pub edits: BTreeMap<PathBuf, Vec<TextEdit>>,
    pub warnings: Vec<String>,
}

impl RefactorPlan {
    pub fn apply_to(&self, path: &Path, source: &str) -> Result<String, String> {
        let Some(edits) = self.edits.get(path) else {
            return Ok(source.to_owned());
        };
        apply_edits(source, edits)
    }
}

/// Applies non-overlapping edits to `source`.
pub fn apply_edits(source: &str, edits: &[TextEdit]) -> Result<String, String> {
    let mut sorted = edits.to_vec();
    sorted.sort_by_key(|e| (e.start, e.end));
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0;
    for edit in &sorted {
        if edit.start < cursor || edit.end > source.len() {
            return Err(format!(
                "overlapping or out-of-bounds edit {}..{}",
                edit.start, edit.end
            ));
        }
        out.push_str(&source[cursor..edit.start]);
        out.push_str(&edit.replacement);
        cursor = edit.end;
    }
    out.push_str(&source[cursor..]);
    Ok(out)
}

/// Finds all references to `target_component` defined in `target_path` across `files`.
/// Returns an error if any file has an ambiguous reference whose ownership cannot be proved.
pub fn find_component_references(
    index: &ComponentIndex,
    files: &[(PathBuf, String)],
    target_path: &Path,
    target_name: &str,
) -> Result<Vec<ReferenceLocation>, String> {
    let target_short = target_name.rsplit("::").next().unwrap_or(target_name);
    let target_comp = index
        .files()
        .find(|(p, _)| *p == target_path)
        .and_then(|(_, comps)| comps.iter().find(|c| c.name == target_name))
        .ok_or_else(|| {
            format!(
                "component `{target_name}` not found in {}",
                target_path.display()
            )
        })?;

    let mut refs = vec![ReferenceLocation {
        path: target_path.to_path_buf(),
        start: target_comp.start,
        end: target_comp.end,
        kind: ReferenceKind::Definition,
    }];

    for (path, source) in files {
        // 1. Scan `use` and `pub use` statements referencing the target.
        let imports = scan_use_spans(source);
        let mut aliased_locals: Vec<String> = Vec::new();
        let mut direct_locals: Vec<String> = Vec::new();
        for imp in &imports {
            if imp.original != target_short {
                continue;
            }
            if let Some((resolved_path, resolved_comp)) = resolve_import_path(index, &imp.segments)
            {
                if resolved_path == target_path && resolved_comp.name == target_name {
                    refs.push(ReferenceLocation {
                        path: path.clone(),
                        start: imp.original_start,
                        end: imp.original_end,
                        kind: if imp.is_pub {
                            ReferenceKind::ReExport
                        } else {
                            ReferenceKind::Import
                        },
                    });
                    if let Some(alias) = &imp.alias {
                        aliased_locals.push(alias.clone());
                    } else {
                        direct_locals.push(imp.original.clone());
                    }
                }
            } else if index.find_by_name(target_short).len() > 1 {
                return Err(format!(
                    "ambiguous import `{}` in {}; refusing to refactor",
                    imp.segments.join("::"),
                    path.display()
                ));
            }
        }

        // 2. Scan RSX macro calls for tag usages.
        if !source.contains("rsx") {
            continue;
        }
        let (calls, _) = discovery::scan(source, true);
        for call in calls {
            let body_src = &source[call.start..call.end];
            let Ok(body) = syn::parse_str::<RsxBody>(body_src) else {
                continue;
            };
            let mut ambiguous = None;
            walk_body(&body, &mut |el| {
                if ambiguous.is_some() {
                    return;
                }
                let tag = el.name.to_string();
                let tag_short = tag.rsplit("::").next().unwrap_or(&tag);
                if let Some((resolved_path, resolved_comp)) =
                    index.resolve(Some(path.as_path()), source, &tag)
                {
                    if resolved_path == target_path && resolved_comp.name == target_name {
                        // Only record tag usage span; callers decide whether to rename aliases.
                        let start = call.start + byte_offset(body_src, el.name.span(), false);
                        let end = call.start + byte_offset(body_src, el.name.span(), true);
                        // For qualified tags like `ui::UserCard`, point to the last segment.
                        let seg_start = if let Some(pos) = source[start..end].rfind("::") {
                            start + pos + 2
                        } else {
                            start
                        };
                        refs.push(ReferenceLocation {
                            path: path.clone(),
                            start: seg_start,
                            end,
                            kind: ReferenceKind::Usage,
                        });
                    }
                } else if tag_short == target_short
                    && !aliased_locals.iter().any(|a| a == &tag)
                    && index.find_by_name(target_short).len() > 1
                {
                    ambiguous = Some(format!(
                        "ambiguous component usage `<{tag}>` in {}; refusing to refactor",
                        path.display()
                    ));
                }
            });
            if let Some(err) = ambiguous {
                return Err(err);
            }
        }
    }
    Ok(refs)
}

/// Plans a safe rename of a component across the workspace.
/// Preserves explicit aliases (`use ...::Old as MyAlias` only renames `Old`).
pub fn rename_component(
    index: &ComponentIndex,
    files: &[(PathBuf, String)],
    target_path: &Path,
    target_name: &str,
    new_name: &str,
) -> Result<RefactorPlan, String> {
    validate_ident(new_name)?;
    let target_short = target_name.rsplit("::").next().unwrap_or(target_name);
    if target_short == new_name {
        return Ok(RefactorPlan {
            edits: BTreeMap::new(),
            warnings: Vec::new(),
        });
    }
    // Guard against collision with an existing component in the same file.
    if let Some((_, comps)) = index.files().find(|(p, _)| *p == target_path)
        && comps.iter().any(|c| c.name == new_name)
    {
        return Err(format!(
            "component `{new_name}` already exists in {}",
            target_path.display()
        ));
    }
    let refs = find_component_references(index, files, target_path, target_name)?;
    let source_map: BTreeMap<&Path, &str> = files
        .iter()
        .map(|(p, s)| (p.as_path(), s.as_str()))
        .collect();
    let mut edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();
    for loc in refs {
        let Some(&src) = source_map.get(loc.path.as_path()) else {
            continue;
        };
        // For aliased usages (e.g. `<ProfileCard />` where `use ...::UserCard as ProfileCard`),
        // the local alias text differs from `target_short`, so keep the alias intact.
        if loc.kind == ReferenceKind::Usage && src.get(loc.start..loc.end) != Some(target_short) {
            continue;
        }
        edits.entry(loc.path).or_default().push(TextEdit {
            start: loc.start,
            end: loc.end,
            replacement: new_name.to_owned(),
        });
    }
    Ok(RefactorPlan {
        edits,
        warnings: Vec::new(),
    })
}

/// Plans a safe rename of a component prop (snake_case) across definition and RSX call sites.
pub fn rename_prop(
    index: &ComponentIndex,
    files: &[(PathBuf, String)],
    target_path: &Path,
    target_name: &str,
    old_prop: &str,
    new_prop: &str,
) -> Result<RefactorPlan, String> {
    validate_ident(new_prop)?;
    let target_comp = index
        .files()
        .find(|(p, _)| *p == target_path)
        .and_then(|(_, comps)| comps.iter().find(|c| c.name == target_name))
        .ok_or_else(|| {
            format!(
                "component `{target_name}` not found in {}",
                target_path.display()
            )
        })?;
    if !target_comp.props.iter().any(|p| p.name == old_prop) {
        return Err(format!(
            "prop `{old_prop}` not found on component `{target_name}`"
        ));
    }
    if target_comp.props.iter().any(|p| p.name == new_prop) {
        return Err(format!(
            "prop `{new_prop}` already exists on component `{target_name}`"
        ));
    }
    // Ensure references are unambiguous before collecting edits.
    let _ = find_component_references(index, files, target_path, target_name)?;

    let mut edits: BTreeMap<PathBuf, Vec<TextEdit>> = BTreeMap::new();
    let old_camel = snake_to_camel(old_prop);
    let new_camel = snake_to_camel(new_prop);
    let old_flag_if = format!("{old_prop}_if");
    let new_flag_if = format!("{new_prop}_if");

    // 1. Update prop definition in target file.
    if let Some((_, def_src)) = files.iter().find(|(p, _)| p.as_path() == target_path)
        && let Some((start, end)) = find_prop_def_span(def_src, target_name, old_prop)
    {
        edits
            .entry(target_path.to_path_buf())
            .or_default()
            .push(TextEdit {
                start,
                end,
                replacement: new_prop.to_owned(),
            });
    }

    // 2. Update RSX attribute usages on resolved elements.
    for (path, source) in files {
        if !source.contains("rsx") {
            continue;
        }
        let (calls, _) = discovery::scan(source, true);
        for call in calls {
            let body_src = &source[call.start..call.end];
            let Ok(body) = syn::parse_str::<RsxBody>(body_src) else {
                continue;
            };
            walk_body(&body, &mut |el| {
                let tag = el.name.to_string();
                let Some((resolved_path, resolved_comp)) =
                    index.resolve(Some(path.as_path()), source, &tag)
                else {
                    return;
                };
                if resolved_path != target_path || resolved_comp.name != target_name {
                    return;
                }
                for attr in &el.attributes {
                    let ident = match attr {
                        RsxAttribute::Value { name, .. } | RsxAttribute::Flag(name) => name,
                        _ => continue,
                    };
                    let spelled = ident.to_string();
                    let replacement = if spelled == old_prop {
                        Some(new_prop.to_owned())
                    } else if spelled == old_camel {
                        Some(new_camel.clone())
                    } else if spelled == old_flag_if {
                        Some(new_flag_if.clone())
                    } else {
                        None
                    };
                    if let Some(replacement) = replacement {
                        edits.entry(path.clone()).or_default().push(TextEdit {
                            start: call.start + byte_offset(body_src, ident.span(), false),
                            end: call.start + byte_offset(body_src, ident.span(), true),
                            replacement,
                        });
                    }
                }
            });
        }
    }
    Ok(RefactorPlan {
        edits,
        warnings: Vec::new(),
    })
}

/// Suggests a `use` statement to auto-import an unambiguous workspace component.
pub fn suggest_component_import(
    index: &ComponentIndex,
    source_path: &Path,
    source: &str,
    tag: &str,
) -> Option<(String, TextEdit)> {
    if tag.contains("::") {
        return None;
    }
    // Already visible locally or imported.
    if index.resolve(Some(source_path), source, tag).is_some() {
        return None;
    }
    let matches = index.find_by_name(tag);
    if matches.len() != 1 {
        return None;
    }
    let (def_path, comp) = matches[0];
    if def_path == source_path {
        return None;
    }
    let import_path = crate_import_path(def_path, &comp.name)?;
    let stmt = format!("use {import_path};\n");
    let insert_at = import_insert_offset(source);
    Some((
        import_path,
        TextEdit {
            start: insert_at,
            end: insert_at,
            replacement: stmt,
        },
    ))
}

struct UseOccurrence {
    segments: Vec<String>,
    original: String,
    original_start: usize,
    original_end: usize,
    alias: Option<String>,
    is_pub: bool,
}

fn scan_use_spans(source: &str) -> Vec<UseOccurrence> {
    let mut out = Vec::new();
    if !source.contains("use") {
        return out;
    }
    let Ok(file) = syn::parse_file(source) else {
        return out;
    };
    fn walk_tree(
        source: &str,
        tree: &syn::UseTree,
        prefix: &mut Vec<String>,
        is_pub: bool,
        out: &mut Vec<UseOccurrence>,
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                walk_tree(source, &path.tree, prefix, is_pub, out);
                prefix.pop();
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    walk_tree(source, item, prefix, is_pub, out);
                }
            }
            syn::UseTree::Name(name) => {
                let original = name.ident.to_string();
                if original != "self" {
                    let mut segments = prefix.clone();
                    segments.push(original.clone());
                    out.push(UseOccurrence {
                        segments,
                        original,
                        original_start: byte_offset(source, name.ident.span(), false),
                        original_end: byte_offset(source, name.ident.span(), true),
                        alias: None,
                        is_pub,
                    });
                }
            }
            syn::UseTree::Rename(rename) => {
                let original = rename.ident.to_string();
                let alias = rename.rename.to_string();
                let mut segments = prefix.clone();
                segments.push(original.clone());
                out.push(UseOccurrence {
                    segments,
                    original,
                    original_start: byte_offset(source, rename.ident.span(), false),
                    original_end: byte_offset(source, rename.ident.span(), true),
                    alias: (alias != "_").then_some(alias),
                    is_pub,
                });
            }
            syn::UseTree::Glob(_) => {}
        }
    }
    fn walk_items(source: &str, items: &[syn::Item], out: &mut Vec<UseOccurrence>) {
        for item in items {
            match item {
                syn::Item::Use(u) => {
                    let is_pub = !matches!(u.vis, syn::Visibility::Inherited);
                    walk_tree(source, &u.tree, &mut Vec::new(), is_pub, out);
                }
                syn::Item::Mod(m) => {
                    if let Some((_, content)) = &m.content {
                        walk_items(source, content, out);
                    }
                }
                _ => {}
            }
        }
    }
    walk_items(source, &file.items, &mut out);
    out
}

fn resolve_import_path<'a>(
    index: &'a ComponentIndex,
    segments: &[String],
) -> Option<(&'a Path, &'a Component)> {
    let tag = segments.join("::");
    let synthetic = format!("use {tag};");
    let imports = parse_use_imports(&synthetic);
    let local = segments.last()?.as_str();
    if imports.contains_key(local) {
        index.resolve(None, &synthetic, local)
    } else {
        None
    }
}

fn find_prop_def_span(
    source: &str,
    component_name: &str,
    prop_name: &str,
) -> Option<(usize, usize)> {
    let file = syn::parse_file(source).ok()?;
    let target_short = component_name.rsplit("::").next().unwrap_or(component_name);
    fn walk(source: &str, items: &[syn::Item], target: &str, prop: &str) -> Option<(usize, usize)> {
        for item in items {
            match item {
                syn::Item::Struct(s) if s.ident == target => {
                    for field in &s.fields {
                        if let Some(ident) = &field.ident
                            && ident == prop
                        {
                            return Some((
                                byte_offset(source, ident.span(), false),
                                byte_offset(source, ident.span(), true),
                            ));
                        }
                    }
                }
                syn::Item::Fn(f) if f.sig.ident == target => {
                    for arg in &f.sig.inputs {
                        if let syn::FnArg::Typed(pat_ty) = arg
                            && let syn::Pat::Ident(pat_ident) = &*pat_ty.pat
                            && pat_ident.ident == prop
                        {
                            return Some((
                                byte_offset(source, pat_ident.ident.span(), false),
                                byte_offset(source, pat_ident.ident.span(), true),
                            ));
                        }
                    }
                }
                syn::Item::Mod(m) => {
                    if let Some((_, content)) = &m.content
                        && let Some(found) = walk(source, content, target, prop)
                    {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }
    walk(source, &file.items, target_short, prop_name)
}

fn crate_import_path(def_path: &Path, comp_name: &str) -> Option<String> {
    let mut segs: Vec<String> = Vec::new();
    let mut after_src = false;
    for c in def_path.components() {
        if let std::path::Component::Normal(os) = c
            && let Some(s) = os.to_str()
        {
            if s == "src" {
                after_src = true;
                segs.clear();
                continue;
            }
            if after_src {
                segs.push(s.to_owned());
            }
        }
    }
    if !after_src {
        if let Some(stem) = def_path.file_stem().and_then(|s| s.to_str())
            && !matches!(stem, "mod" | "lib" | "main")
        {
            segs.push(stem.to_owned());
        }
    } else if let Some(last) = segs.last_mut() {
        if let Some(stem) = last.strip_suffix(".rs") {
            *last = stem.to_owned();
        }
        if matches!(last.as_str(), "mod" | "lib" | "main") {
            segs.pop();
        }
    }
    if segs.is_empty() {
        Some(format!("crate::{comp_name}"))
    } else {
        Some(format!("crate::{}::{comp_name}", segs.join("::")))
    }
}

fn import_insert_offset(source: &str) -> usize {
    let mut last_use_end = 0;
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("use ") || trimmed.starts_with("pub use ") {
            last_use_end = offset + line.len();
        }
        offset += line.len();
    }
    last_use_end
}

fn snake_to_camel(name: &str) -> String {
    let mut out = String::new();
    let mut parts = name.split('_');
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for part in parts {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            out.push(c.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn validate_ident(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let first = chars.next().ok_or("identifier cannot be empty")?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err(format!("invalid Rust identifier `{name}`"));
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("invalid Rust identifier `{name}`"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_rsx_core::Theme;

    #[test]
    fn renames_component_preserving_aliases_and_updating_reexports() {
        let card_path = PathBuf::from("src/components/user_card.rs");
        let mod_path = PathBuf::from("src/components/mod.rs");
        let view_path = PathBuf::from("src/view.rs");
        let card_src = "#[component]\npub struct UserCard { pub name: String }\n".to_owned();
        let mod_src = "pub use user_card::UserCard;\n".to_owned();
        let view_src = concat!(
            "use crate::components::user_card::UserCard as ProfileCard;\n",
            "fn view() { rsx! { <ProfileCard name={\"Ada\"} /> }; }\n",
        )
        .to_owned();
        let mut index = ComponentIndex::new();
        index.update_file(&card_path, &card_src);
        let files = vec![
            (card_path.clone(), card_src.clone()),
            (mod_path.clone(), mod_src.clone()),
            (view_path.clone(), view_src.clone()),
        ];
        let plan = rename_component(&index, &files, &card_path, "UserCard", "MemberCard").unwrap();
        assert!(
            plan.apply_to(&card_path, &card_src)
                .unwrap()
                .contains("pub struct MemberCard")
        );
        assert!(
            plan.apply_to(&mod_path, &mod_src)
                .unwrap()
                .contains("pub use user_card::MemberCard;")
        );
        let updated_view = plan.apply_to(&view_path, &view_src).unwrap();
        assert!(updated_view.contains("user_card::MemberCard as ProfileCard"));
        assert!(updated_view.contains("<ProfileCard name="));
    }

    #[test]
    fn renames_prop_across_snake_and_camel_case_usages() {
        let card_path = PathBuf::from("src/components/card.rs");
        let view_path = PathBuf::from("src/view.rs");
        let card_src = "#[component]\npub struct Card { pub user_name: String }\n".to_owned();
        let view_src =
            "use crate::components::card::Card;\nfn f() { rsx! { <Card userName={\"a\"} /> }; }\n"
                .to_owned();
        let mut index = ComponentIndex::new();
        index.update_file(&card_path, &card_src);
        let files = vec![
            (card_path.clone(), card_src.clone()),
            (view_path.clone(), view_src.clone()),
        ];
        let plan = rename_prop(
            &index,
            &files,
            &card_path,
            "Card",
            "user_name",
            "display_name",
        )
        .unwrap();
        assert!(
            plan.apply_to(&card_path, &card_src)
                .unwrap()
                .contains("pub display_name: String")
        );
        assert!(
            plan.apply_to(&view_path, &view_src)
                .unwrap()
                .contains("displayName={\"a\"}")
        );
    }

    #[test]
    fn suggests_auto_import_only_when_unambiguous() {
        let card_path = PathBuf::from("src/components/user_card.rs");
        let view_path = PathBuf::from("src/view.rs");
        let mut index = ComponentIndex::new();
        index.update_file(
            &card_path,
            "#[component] pub struct UserCard { name: String }",
        );
        let view_src = "use gpui_rsx::rsx;\nfn f() { rsx! { <UserCard /> }; }\n";
        let (path, edit) =
            suggest_component_import(&index, &view_path, view_src, "UserCard").unwrap();
        assert_eq!(path, "crate::components::user_card::UserCard");
        let updated = apply_edits(view_src, &[edit]).unwrap();
        assert!(updated.contains("use crate::components::user_card::UserCard;\n"));
    }

    #[test]
    fn renames_theme_token_in_toml_and_rsx_preserving_variants() {
        let toml_path = PathBuf::from("rsx.toml");
        let view_path = PathBuf::from("src/view.rs");
        let toml_src = "[colors]\nbrand = \"#123456\"\n".to_owned();
        let view_src =
            "fn f() { rsx! { <div class=\"bg-brand hover:text-brand\" /> }; }\n".to_owned();
        let theme = Theme::parse(&toml_src).unwrap();
        let plan = rename_theme_token(
            &theme,
            &toml_path,
            &toml_src,
            &[(view_path.clone(), view_src.clone())],
            "brand",
            "accent",
        )
        .unwrap();
        assert!(
            plan.apply_to(&toml_path, &toml_src)
                .unwrap()
                .contains("accent = \"#123456\"")
        );
        assert!(
            plan.apply_to(&view_path, &view_src)
                .unwrap()
                .contains("bg-accent hover:text-accent")
        );
    }

    #[test]
    fn stops_on_ambiguous_same_named_components() {
        let a_path = PathBuf::from("src/a/badge.rs");
        let b_path = PathBuf::from("src/b/badge.rs");
        let view_path = PathBuf::from("src/view.rs");
        let badge_src = "#[component] pub struct Badge { label: String }".to_owned();
        let view_src = "fn f() { rsx! { <Badge label={\"x\"} /> }; }".to_owned();
        let mut index = ComponentIndex::new();
        index.update_file(&a_path, &badge_src);
        index.update_file(&b_path, &badge_src);
        let files = vec![
            (a_path.clone(), badge_src.clone()),
            (b_path.clone(), badge_src),
            (view_path, view_src),
        ];
        assert!(rename_component(&index, &files, &a_path, "Badge", "Pill").is_err());
    }
}
