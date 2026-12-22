use super::{
    AttrAnalysis, ClassMode, RsxAttribute, RsxBody, RsxElement, RsxNode, SemanticDiagnostic,
    TagInputs, analyze_attr, generate_tag,
};
use crate::codegen::{attribute::static_class_literals, key::static_key_suffix};

fn assign_once<'ast>(
    target: &mut Option<&'ast syn::Expr>,
    name: &syn::Ident,
    value: &'ast syn::Expr,
    field: &str,
) -> Result<(), SemanticDiagnostic> {
    if target.is_some() {
        return Err(SemanticDiagnostic::conflicting_attribute(name, field));
    }
    *target = Some(value);
    Ok(())
}

pub(super) struct Plan<'ast> {
    pub tag_str: String,
    pub user_id: Option<&'ast syn::Expr>,
    pub user_key: Option<&'ast syn::Expr>,
    pub base_expr: Option<&'ast syn::Expr>,
    pub is_uniform_list: bool,
    pub needs_id: bool,
    pub has_styled: bool,
    pub inputs: TagInputs<'ast>,
}

pub(super) fn prepare<'ast>(
    element: &'ast RsxElement,
    skip_slot_attr: bool,
    require_loop_key: bool,
    mode: &ClassMode,
    mut cache: Option<&mut super::LiteralCache>,
    mut visit: impl FnMut(&'ast RsxAttribute, Option<AttrAnalysis>),
) -> Result<Plan<'ast>, SemanticDiagnostic> {
    let tag_str = element.name.to_string();
    let is_uniform_list = tag_str == "uniform_list" && element.name.as_single_ident().is_some();
    let mut user_id = None;
    let mut user_key = None;
    let mut base_expr = None;
    let mut handler = None;
    let mut slot = None;
    let mut constructor = None;
    let mut inputs = TagInputs {
        args: element.args.as_deref(),
        ..Default::default()
    };
    let mut has_styled = false;
    let mut needs_id = is_uniform_list;
    for attr in &element.attributes {
        match attr {
            RsxAttribute::Value { name, value } if name == "slot" => {
                assign_once(&mut slot, name, value, "slot")?;
                if !skip_slot_attr {
                    visit(
                        attr,
                        Some(analyze_attr(attr, mode.clone(), cache.as_deref_mut())),
                    );
                }
            }
            RsxAttribute::Value { name, value } if name == "id" => {
                assign_once(&mut user_id, name, value, "id")?;
            }
            RsxAttribute::Value { name, value } if name == "key" => {
                assign_once(&mut user_key, name, value, "key")?;
            }
            RsxAttribute::Value { name, value } if name == "base" => {
                if let Some(previous) = constructor {
                    return Err(SemanticDiagnostic::conflicting_attribute(name, previous));
                }
                assign_once(&mut base_expr, name, value, "base")?;
            }
            RsxAttribute::Value { name, value }
                if tag_str == "img" && (name == "src" || name == "source") =>
            {
                constructor = Some("src/source");
                assign_once(&mut inputs.img_source, name, value, "src/source")?;
            }
            RsxAttribute::Value { name, value } if tag_str == "canvas" && name == "prepaint" => {
                constructor = Some("prepaint");
                assign_once(&mut inputs.canvas_prepaint, name, value, "prepaint")?;
            }
            RsxAttribute::Value { name, value } if tag_str == "canvas" && name == "paint" => {
                constructor = Some("paint");
                assign_once(&mut inputs.canvas_paint, name, value, "paint")?;
            }
            RsxAttribute::Value { name, value }
                if is_uniform_list
                    && (name == "count" || name == "itemCount" || name == "item_count") =>
            {
                constructor = Some("count/itemCount/item_count");
                assign_once(
                    &mut inputs.list_count,
                    name,
                    value,
                    "count/itemCount/item_count",
                )?;
            }
            RsxAttribute::Value { name, value } if is_uniform_list && name == "render" => {
                constructor = Some("render");
                assign_once(&mut inputs.list_render, name, value, "render")?;
            }
            RsxAttribute::Value { name, .. } if tag_str == "svg" && name == "src" => {
                visit(attr, None);
            }
            RsxAttribute::Flag(name) if name == "styled" => {
                has_styled = true;
            }
            RsxAttribute::Value { name, value } if name == "onUnknownClass" => {
                assign_once(&mut handler, name, value, "onUnknownClass")?;
            }
            _ => {
                let analysis = analyze_attr(attr, mode.clone(), cache.as_deref_mut());
                if !needs_id && analysis.needs_id {
                    needs_id = true;
                }
                visit(attr, Some(analysis));
            }
        }
        if base_expr.is_some()
            && constructor.is_some()
            && let RsxAttribute::Value { name, .. } = attr
        {
            return Err(SemanticDiagnostic::conflicting_attribute(name, "base"));
        }
    }

    if require_loop_key && needs_id && user_id.is_none() && user_key.is_none() {
        return Err(SemanticDiagnostic::missing_loop_key(element, &tag_str));
    }
    Ok(Plan {
        tag_str,
        user_id,
        user_key,
        base_expr,
        is_uniform_list,
        needs_id,
        has_styled,
        inputs,
    })
}

#[non_exhaustive]
pub struct ElementSemantics<'ast> {
    pub element: &'ast RsxElement,
    pub tag_span: proc_macro2::Span,
    pub needs_id: bool,
    pub in_loop: bool,
    pub dynamic_class: bool,
}

#[non_exhaustive]
#[derive(Default)]
pub struct BodySemantics<'ast> {
    pub elements: Vec<ElementSemantics<'ast>>,
    pub diagnostics: Vec<SemanticDiagnostic>,
    pub uses_dynamic_runtime: bool,
    pub uses_inline_runtime: bool,
}

pub fn analyze_semantics(body: &RsxBody, mode: ClassMode) -> BodySemantics<'_> {
    let mut result = BodySemantics::default();
    let mut errors = Vec::new();
    match body {
        RsxBody::Single(element) => result.element(element, false, &mode, &mut errors),
        RsxBody::Fragment(nodes) => result.nodes(nodes, false, &mode, &mut errors),
    }
    result.diagnostics.extend(errors);
    result.uses_inline_runtime =
        result.uses_dynamic_runtime && mode.dynamic_runtime_path().is_none();
    result
}

impl<'ast> BodySemantics<'ast> {
    fn nodes(
        &mut self,
        nodes: &'ast [RsxNode],
        in_loop: bool,
        mode: &ClassMode,
        errors: &mut Vec<SemanticDiagnostic>,
    ) {
        for node in nodes {
            match node {
                RsxNode::Element(element) => self.element(element, in_loop, mode, errors),
                RsxNode::Fragment(body) => self.nodes(body, in_loop, mode, errors),
                RsxNode::For { body, .. } => self.nodes(body, true, mode, errors),
                _ => {}
            }
        }
    }

    fn element(
        &mut self,
        element: &'ast RsxElement,
        in_loop: bool,
        mode: &ClassMode,
        errors: &mut Vec<SemanticDiagnostic>,
    ) {
        let mut dynamic_class = false;
        let plan = prepare(element, false, in_loop, mode, None, |attr, analysis| {
            if let RsxAttribute::Value { name, value } = attr
                && name == "class"
                && analysis.is_some_and(|facts| facts.static_class.is_none())
                && static_class_literals(value).is_none()
            {
                dynamic_class = true;
            }
        });
        self.uses_dynamic_runtime |= dynamic_class;
        self.elements.push(ElementSemantics {
            element,
            tag_span: element.name.span(),
            in_loop,
            dynamic_class,
            needs_id: plan.as_ref().map_or(true, |plan| plan.needs_id),
        });
        let plan = match plan {
            Ok(plan) => plan,
            Err(error) => {
                errors.push(error);
                return;
            }
        };
        let list = plan.is_uniform_list && plan.base_expr.is_none();
        let constant = plan.user_key.filter(|key| {
            in_loop && plan.needs_id && plan.user_id.is_none() && static_key_suffix(key).is_some()
        });
        if list && let Some(key) = constant {
            self.diagnostics
                .push(SemanticDiagnostic::constant_loop_key(key));
        }
        if plan.base_expr.is_none()
            && (element.args.is_some()
                || matches!(plan.tag_str.as_str(), "canvas" | "img" | "uniform_list"))
            && let Err(error) = generate_tag(&plan.tag_str, &element.name, plan.inputs)
        {
            errors.extend(error.diagnostics);
            return;
        }
        if !list && let Some(key) = constant {
            self.diagnostics
                .push(SemanticDiagnostic::constant_loop_key(key));
        }
        self.nodes(&element.children, in_loop, mode, errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_literal_reuses_id_and_variant_order_without_caching_diagnostics() {
        let mut cache = super::super::LiteralCache::new();
        let body: RsxBody =
            syn::parse_quote!(<div class="active:opacity-75 hover:bg-blue-500 active:bg-red-500"/>);
        let RsxBody::Single(element) = body else {
            unreachable!()
        };
        for _ in 0..2 {
            let facts = analyze_attr(&element.attributes[0], ClassMode::STRICT, Some(&mut cache));
            assert!(facts.needs_id);
            let tokens = facts.compiled.unwrap();
            assert_eq!(tokens.len(), 2);
            assert!(tokens[0].to_string().contains("active"));
            assert!(tokens[1].to_string().contains("hover"));
        }
        let body: RsxBody = syn::parse_quote!(<div class="not-a-real-class"/>);
        let RsxBody::Single(element) = body else {
            unreachable!()
        };
        analyze_attr(&element.attributes[0], ClassMode::STRICT, Some(&mut cache));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn analysis_matches_expansion_including_spans_and_error_order() {
        for source in [
            "<div><img/><canvas/><uniform_list/><div(1)/></div>",
            "<div>{for item in items { <div onClick={handler}/><div key=\"x\" onClick={handler}/><div key=\"unused\"/> }}</div>",
            "<div>{for item in items { <uniform_list key=\"x\"/><div key={item.id} class=\"active:opacity-75\"/> }}</div>",
            "<div class={classes}><img base={image}/><Button(1)/></div>",
            "<div class={if active {\"flex\"} else {\"grid\"}} />",
        ] {
            let body = syn::parse_str(source).unwrap();
            for mode in [
                ClassMode::STRICT,
                ClassMode::PERMISSIVE
                    .with_dynamic_runtime_path(syn::parse_quote!(crate::rsx_runtime)),
            ] {
                let semantic = analyze_semantics(&body, mode.clone());
                let expanded = crate::generate_body_with_diagnostics(&body, mode);
                let fields = |item: SemanticDiagnostic| {
                    (
                        item.code,
                        item.span.byte_range(),
                        item.message,
                        item.suggestion,
                    )
                };
                assert_eq!(
                    semantic
                        .diagnostics
                        .into_iter()
                        .map(fields)
                        .collect::<Vec<_>>(),
                    expanded
                        .diagnostics
                        .into_iter()
                        .map(fields)
                        .collect::<Vec<_>>(),
                    "{source}"
                );
                assert_eq!(
                    semantic.uses_inline_runtime, expanded.uses_inline_runtime,
                    "{source}"
                );
            }
        }
    }
}
