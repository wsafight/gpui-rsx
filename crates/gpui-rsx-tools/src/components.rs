//! Local and workspace component signatures for editor hints; this is deliberately not Rust type resolution.
use crate::{Diagnostic, DiagnosticSeverity, byte_offset, walk_body};
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody};
use quote::ToTokens;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentProp {
    pub name: String,
    pub ty: String,
    pub required: bool,
    pub flag: bool,
    pub default: Option<String>,
    pub doc: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub name: String,
    pub props: Vec<ComponentProp>,
    pub doc: Option<String>,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Default)]
pub struct ComponentIndex {
    files: HashMap<PathBuf, Vec<Component>>,
}

impl ComponentIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_file(&mut self, path: impl Into<PathBuf>, source: &str) {
        let path = path.into();
        if !source.contains("component") {
            self.files.remove(&path);
            return;
        }
        let components = collect(source);
        if components.is_empty() {
            self.files.remove(&path);
        } else {
            self.files.insert(path, components);
        }
    }

    pub fn remove_file(&mut self, path: &Path) {
        self.files.remove(path);
    }

    pub fn files(&self) -> impl Iterator<Item = (&Path, &[Component])> {
        self.files.iter().map(|(p, c)| (p.as_path(), c.as_slice()))
    }

    pub fn find_by_name<'a>(&'a self, name: &str) -> Vec<(&'a Path, &'a Component)> {
        let mut out = Vec::new();
        for (path, comps) in &self.files {
            for comp in comps {
                if comp.name == name || comp.name.rsplit("::").next() == Some(name) {
                    out.push((path.as_path(), comp));
                }
            }
        }
        out
    }

    pub fn scan_directory(&mut self, root: &Path) {
        fn walk(dir: &Path, index: &mut ComponentIndex) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if matches!(name, "target" | ".git" | "node_modules" | "dist") {
                        continue;
                    }
                    walk(&path, index);
                } else if path.extension().and_then(|s| s.to_str()) == Some("rs")
                    && let Ok(source) = std::fs::read_to_string(&path)
                {
                    index.update_file(path, &source);
                }
            }
        }
        walk(root, self);
    }

    /// Resolves a component tag from `source` (and optional `source_path`), returning its
    /// defining file path and signature. Ambiguous matches return `None`.
    pub fn resolve<'a>(
        &'a self,
        source_path: Option<&Path>,
        source: &str,
        tag: &str,
    ) -> Option<(&'a Path, &'a Component)> {
        // 1. Check local file first.
        if let Some(path) = source_path
            && let Some((key, local)) = self.files.get_key_value(path)
            && let Some(comp) = find(local, tag)
        {
            return Some((key.as_path(), comp));
        }
        // 2. Resolve via explicit `use` imports in `source`.
        let imports = parse_use_imports(source);
        let mut tag_segments: Vec<&str> = tag.split("::").collect();
        if let Some(&first) = tag_segments.first()
            && let Some(imported) = imports.get(first)
        {
            let mut full = imported.clone();
            full.extend(tag_segments.drain(1..).map(str::to_owned));
            return self.find_unique_by_path(&full);
        }
        // 3. Qualified tag path without an explicit import (e.g. `components::user_card::UserCard`).
        if tag_segments.len() > 1 {
            let owned: Vec<String> = tag_segments.into_iter().map(str::to_owned).collect();
            return self.find_unique_by_path(&owned);
        }
        None
    }

    /// Returns all components visible in `source` (local + uniquely imported) with their
    /// local callable name (alias if renamed).
    pub fn visible_components(
        &self,
        source_path: Option<&Path>,
        source: &str,
    ) -> Vec<(String, PathBuf, Component)> {
        let mut result = Vec::new();
        if let Some(path) = source_path
            && let Some(local) = self.files.get(path)
        {
            for comp in local {
                result.push((comp.name.clone(), path.to_path_buf(), comp.clone()));
            }
        }
        let imports = parse_use_imports(source);
        for (local_name, segments) in imports {
            if let Some((path, comp)) = self.find_unique_by_path(&segments) {
                let mut aliased = comp.clone();
                aliased.name = local_name.clone();
                result.push((local_name, path.to_path_buf(), aliased));
            }
        }
        result
    }

    fn find_unique_by_path<'a>(&'a self, segments: &[String]) -> Option<(&'a Path, &'a Component)> {
        let target_name = segments.last()?.as_str();
        let module_hints: Vec<&str> = segments[..segments.len() - 1]
            .iter()
            .map(String::as_str)
            .filter(|s| !matches!(*s, "crate" | "self" | "super"))
            .collect();
        let mut matched: Option<(&Path, &Component)> = None;
        for (path, comps) in &self.files {
            let file_segs = file_module_segments(path);
            for comp in comps {
                let comp_segs: Vec<&str> = comp.name.split("::").collect();
                if comp_segs.last().copied() != Some(target_name) {
                    continue;
                }
                let mut combined: Vec<&str> = file_segs.iter().map(String::as_str).collect();
                combined.extend(&comp_segs[..comp_segs.len() - 1]);
                if !module_hints.is_empty() && !combined.ends_with(&module_hints) {
                    continue;
                }
                if matched.is_some() {
                    // Ambiguous: do not guess.
                    return None;
                }
                matched = Some((path.as_path(), comp));
            }
        }
        matched
    }
}

fn file_module_segments(path: &Path) -> Vec<String> {
    let mut segs = Vec::new();
    for component in path.components() {
        if let std::path::Component::Normal(os) = component
            && let Some(s) = os.to_str()
        {
            segs.push(s.to_owned());
        }
    }
    if let Some(last) = segs.last_mut() {
        if let Some(stem) = last.strip_suffix(".rs") {
            *last = stem.to_owned();
        }
        if matches!(last.as_str(), "mod" | "lib" | "main") {
            segs.pop();
        }
    }
    segs
}

/// Extracts `use` bindings mapping local name -> imported path segments.
pub fn parse_use_imports(source: &str) -> HashMap<String, Vec<String>> {
    let mut map = HashMap::new();
    if !source.contains("use") {
        return map;
    }
    fn walk_tree(
        tree: &syn::UseTree,
        prefix: &mut Vec<String>,
        out: &mut HashMap<String, Vec<String>>,
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                walk_tree(&path.tree, prefix, out);
                prefix.pop();
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    walk_tree(item, prefix, out);
                }
            }
            syn::UseTree::Name(name) => {
                let local = name.ident.to_string();
                let mut full = prefix.clone();
                if local != "self" {
                    full.push(local.clone());
                    out.insert(local, full);
                } else if let Some(last) = prefix.last().cloned() {
                    out.insert(last, full);
                }
            }
            syn::UseTree::Rename(rename) => {
                let local = rename.rename.to_string();
                if local != "_" {
                    let mut full = prefix.clone();
                    full.push(rename.ident.to_string());
                    out.insert(local, full);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }
    let Ok(tokens) = source.parse::<proc_macro2::TokenStream>() else {
        return map;
    };
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        if matches!(token, proc_macro2::TokenTree::Ident(id) if id == "use")
            && let Some(end) = tokens[i..]
                .iter()
                .position(|t| matches!(t, proc_macro2::TokenTree::Punct(p) if p.as_char() == ';'))
        {
            let item: proc_macro2::TokenStream = tokens[i..=i + end].iter().cloned().collect();
            if let Ok(item) = syn::parse2::<syn::ItemUse>(item) {
                walk_tree(&item.tree, &mut Vec::new(), &mut map);
            }
        }
    }
    map
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedComponent {
    pub path: PathBuf,
    pub module_path: Vec<String>,
    pub component: Component,
}

fn annotated(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs
        .iter()
        .any(|attr| attr.path().segments.last().is_some_and(|s| s.ident == name))
}

fn doc_comment(attrs: &[syn::Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &attr.meta
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
        {
            let text = s.value();
            lines.push(text.strip_prefix(' ').unwrap_or(&text).to_owned());
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

/// `#[prop(default)]` / `#[prop(default = ..)]`; `#[prop(callback)]` alone stays required.
fn default_value(attrs: &[syn::Attribute]) -> Option<String> {
    let mut result = None;
    for attr in attrs {
        if !attr.path().is_ident("prop") {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("default") {
                if meta.input.peek(syn::Token![=]) {
                    let expr: syn::Expr = meta.value()?.parse()?;
                    result = Some(expr.to_token_stream().to_string());
                } else {
                    result = Some("Default::default()".to_owned());
                }
            } else if meta.input.peek(syn::Token![=]) {
                let _: syn::Expr = meta.value()?.parse()?;
            }
            Ok(())
        });
    }
    result
}

fn prop(name: &syn::Ident, ty: &syn::Type, attrs: &[syn::Attribute]) -> Option<ComponentProp> {
    if annotated(attrs, "children") || annotated(attrs, "style") {
        return None;
    }
    let doc = doc_comment(attrs);
    if annotated(attrs, "slot") {
        return Some(ComponentProp {
            name: name.to_string(),
            ty: ty.to_token_stream().to_string(),
            required: false,
            flag: false,
            default: None,
            doc,
        });
    }
    let default = default_value(attrs);
    let has_default = default.is_some();
    Some(ComponentProp {
        name: name.to_string(),
        ty: ty.to_token_stream().to_string(),
        required: !has_default,
        flag: has_default && matches!(ty, syn::Type::Path(path) if path.path.is_ident("bool")),
        default,
        doc,
    })
}

pub fn collect(source: &str) -> Vec<Component> {
    fn items(source: &str, entries: &[syn::Item], prefix: &str, out: &mut Vec<Component>) {
        for item in entries {
            let (name, props, doc) = match item {
                syn::Item::Struct(item) if annotated(&item.attrs, "component") => (
                    &item.ident,
                    item.fields
                        .iter()
                        .filter_map(|f| prop(f.ident.as_ref()?, &f.ty, &f.attrs))
                        .collect(),
                    doc_comment(&item.attrs),
                ),
                syn::Item::Fn(item) if annotated(&item.attrs, "component") => (
                    &item.sig.ident,
                    item.sig
                        .inputs
                        .iter()
                        .filter_map(|arg| {
                            let syn::FnArg::Typed(arg) = arg else {
                                return None;
                            };
                            let syn::Pat::Ident(name) = &*arg.pat else {
                                return None;
                            };
                            // Window/App parameters are injected by the component macro.
                            if annotated(&arg.attrs, "context") {
                                return None;
                            }
                            prop(&name.ident, &arg.ty, &arg.attrs)
                        })
                        .collect(),
                    doc_comment(&item.attrs),
                ),
                syn::Item::Mod(item) => {
                    if let Some((_, content)) = &item.content {
                        items(source, content, &format!("{prefix}{}::", item.ident), out);
                    }
                    continue;
                }
                _ => continue,
            };
            out.push(Component {
                name: format!("{prefix}{name}"),
                props,
                doc,
                start: byte_offset(source, name.span(), false),
                end: byte_offset(source, name.span(), true),
            });
        }
    }
    let mut result = Vec::new();
    if let Ok(file) = syn::parse_file(source) {
        items(source, &file.items, "", &mut result);
    }
    result
}

pub fn find<'a>(components: &'a [Component], name: &str) -> Option<&'a Component> {
    if let Some(exact) = components.iter().find(|c| c.name == name) {
        return Some(exact);
    }
    let mut matches = components
        .iter()
        .filter(|c| c.name.rsplit("::").next() == Some(name));
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

pub(crate) fn diagnostics(
    source: &str,
    body: &RsxBody,
    components: &[Component],
    out: &mut Vec<Diagnostic>,
) {
    walk_body(body, &mut |el| {
        let name = el.name.to_string();
        let Some(component) = find(components, &name) else {
            return;
        };
        // A custom builder or constructor args may already contain props; avoid false missing-prop reports.
        if el.args.is_some()
            || el
                .attributes
                .iter()
                .any(|a| matches!(a, RsxAttribute::Value {name, ..} if name == "base"))
        {
            return;
        }
        let missing: Vec<_> = component
            .props
            .iter()
            .filter(|p| {
                p.required
                    && !el.attributes.iter().any(|a| match a {
                        RsxAttribute::Value { name, .. } | RsxAttribute::Flag(name) => {
                            prop_name(name) == p.name
                        }
                        _ => false,
                    })
            })
            .collect();
        if missing.is_empty() {
            return;
        }
        let additions = missing
            .iter()
            .map(|p| format!(" {}={{todo!(\"provide {}\")}}", p.name, p.name))
            .collect::<String>();
        out.push(Diagnostic {
            start: byte_offset(source, el.name.span(), false),
            end: byte_offset(source, el.name.span(), true),
            severity: DiagnosticSeverity::Error,
            code: Some("rsx/missing-component-prop".into()),
            message: format!(
                "Missing required prop(s) {} on `<{name}>`",
                missing
                    .iter()
                    .map(|p| format!("`{}`", p.name))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            suggestion: Some(format!("{name}{additions}")),
        });
    });
}

fn prop_name(name: &syn::Ident) -> String {
    let mut snake = String::new();
    for (i, c) in name.to_string().chars().enumerate() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DiagnosticSeverity;

    const SOURCE: &str = r#"
        #[component]
        #[derive(IntoElement)]
        pub struct Card {
            /// Shown at the top.
            title: String,
            #[prop(default)]
            elevated: bool,
            #[prop(default = 2)]
            depth: u8,
            #[children]
            children: Vec<AnyElement>,
        }

        #[component]
        fn Badge(
            label: String,
            #[prop(default)] active: bool,
            #[context] cx: &mut App,
        ) -> impl IntoElement { div() }

        mod ui {
            #[component]
            pub struct Row { id: u8 }
        }
    "#;

    fn body(source: &str) -> RsxBody {
        syn::parse_str(source).unwrap()
    }

    #[test]
    fn callback_props_stay_required_unless_they_have_a_default() {
        let components = collect(
            "#[component] fn Button(#[prop(callback)] on_press: Rc<dyn OnPress>, \
             #[prop(callback, default = noop())] on_hover: Rc<dyn OnPress>) -> impl IntoElement { div() }",
        );
        let required: Vec<_> = components[0].props.iter().map(|p| p.required).collect();
        assert_eq!(required, [true, false]);
    }

    #[test]
    fn collects_struct_function_and_nested_components() {
        let components = collect(SOURCE);
        let names: Vec<_> = components.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Card", "Badge", "ui::Row"]);

        assert_eq!(
            components[0].props,
            vec![
                ComponentProp {
                    name: "title".into(),
                    ty: "String".into(),
                    required: true,
                    flag: false,
                    default: None,
                    doc: Some("Shown at the top.".into()),
                },
                ComponentProp {
                    name: "elevated".into(),
                    ty: "bool".into(),
                    required: false,
                    flag: true,
                    default: Some("Default::default()".into()),
                    doc: None,
                },
                ComponentProp {
                    name: "depth".into(),
                    ty: "u8".into(),
                    required: false,
                    flag: false,
                    default: Some("2".into()),
                    doc: None,
                },
            ]
        );
        // `#[context]` parameters are injected by the macro, not props.
        assert_eq!(components[1].props.len(), 2);
        assert_eq!(components[2].name, "ui::Row");
    }

    #[test]
    fn ignores_items_that_are_not_components() {
        let source = "struct Plain { x: u8 } fn helper() {} #[component] enum E { A }";
        assert!(collect(source).is_empty());
        assert!(collect("not rust").is_empty());
    }

    #[test]
    fn find_prefers_exact_then_unique_short_names() {
        let components = collect(SOURCE);
        assert_eq!(find(&components, "Card").unwrap().name, "Card");
        assert_eq!(find(&components, "Row").unwrap().name, "ui::Row");
        assert!(find(&components, "Missing").is_none());

        let ambiguous = vec![
            Component {
                name: "a::Row".into(),
                props: vec![],
                doc: None,
                start: 0,
                end: 0,
            },
            Component {
                name: "b::Row".into(),
                props: vec![],
                doc: None,
                start: 0,
                end: 0,
            },
        ];
        assert!(find(&ambiguous, "Row").is_none());
        assert_eq!(find(&ambiguous, "a::Row").unwrap().name, "a::Row");
    }

    #[test]
    fn reports_missing_required_props_with_a_suggestion() {
        let components = collect(SOURCE);
        let mut out = Vec::new();
        diagnostics("<Card/>", &body("<Card/>"), &components, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].severity, DiagnosticSeverity::Error);
        assert!(out[0].message.contains("`title`"), "{}", out[0].message);
        assert!(
            out[0].suggestion.as_deref().unwrap().contains("title={"),
            "{:?}",
            out[0].suggestion
        );
        assert_eq!(&"<Card/>"[out[0].start..out[0].end], "Card");
    }

    #[test]
    fn satisfied_props_and_base_builders_are_not_reported() {
        let components = collect(SOURCE);
        let mut out = Vec::new();
        diagnostics(
            "<Card title={name}/>",
            &body("<Card title={name}/>"),
            &components,
            &mut out,
        );
        assert!(out.is_empty());

        // camelCase attributes map to snake_case props.
        diagnostics(
            "<Card title={name}/>",
            &body("<Card title={name}/>"),
            &components,
            &mut out,
        );
        assert!(out.is_empty());

        // `base` already seeded the builder, so missing props may be intentional.
        let mut out = Vec::new();
        diagnostics(
            "<Card base={Card::new()}/>",
            &body("<Card base={Card::new()}/>"),
            &components,
            &mut out,
        );
        assert!(out.is_empty());
    }

    #[test]
    fn camel_case_attribute_names_match_snake_case_props() {
        let components = collect("#[component] struct Form { first_name: String }");
        let mut out = Vec::new();
        diagnostics(
            "<Form firstName={name}/>",
            &body("<Form firstName={name}/>"),
            &components,
            &mut out,
        );
        assert!(out.is_empty(), "{out:?}");

        let mut out = Vec::new();
        diagnostics("<Form/>", &body("<Form/>"), &components, &mut out);
        assert_eq!(out.len(), 1);
        assert!(
            out[0].message.contains("`first_name`"),
            "{}",
            out[0].message
        );
    }

    #[test]
    fn flag_props_count_as_present() {
        let components = collect("#[component] struct Card { title: String }");
        let mut out = Vec::new();
        diagnostics(
            "<Card title />",
            &body("<Card title />"),
            &components,
            &mut out,
        );
        assert!(out.is_empty());
    }

    #[test]
    fn walks_nested_fragments_and_loops() {
        let components = collect("#[component] struct Card { title: String }");
        let source = "<><div>{for row in rows { <Card/> }}</div></>";
        let mut out = Vec::new();
        diagnostics(source, &body(source), &components, &mut out);
        assert_eq!(out.len(), 1);
    }
}
