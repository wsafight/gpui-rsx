//! Optional static accessibility (a11y) checks for RSX.
//! Never blocks existing projects by default; enabled explicitly via `--a11y`.
use crate::{
    Diagnostic, DiagnosticSeverity, byte_offset, class_literals, discovery, mode_for, walk_body,
};
use gpui_rsx_core::syntax::{RsxAttribute, RsxBody, RsxElement, RsxNode};
use gpui_rsx_core::{ClassMode, StyleValue, resolve_style};

pub fn check_rust(source: &str, mode: ClassMode) -> Vec<Diagnostic> {
    if !source.contains("rsx") {
        return Vec::new();
    }
    let (calls, _) = discovery::scan(source, true);
    let mut out = Vec::new();
    for call in &calls {
        let body = &source[call.start..call.end];
        let diags = check_body(body, mode_for(&call.name, mode.clone()));
        out.extend(diags.into_iter().map(|mut d| {
            d.start += call.start;
            d.end += call.start;
            d
        }));
    }
    out
}

pub fn check_body(source: &str, mode: ClassMode) -> Vec<Diagnostic> {
    let Ok(body) = syn::parse_str::<RsxBody>(source) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    walk_body(&body, &mut |el| check_element(source, el, &mode, &mut out));
    out
}

fn check_element(source: &str, el: &RsxElement, mode: &ClassMode, out: &mut Vec<Diagnostic>) {
    let tag = el.name.to_string();
    let start = byte_offset(source, el.name.span(), false);
    let end = byte_offset(source, el.name.span(), true);

    let mut has_label = false;
    let mut has_role = None::<String>;
    let mut has_aria_checked = false;
    let mut bg_rgba = None::<(String, u32)>;
    let mut text_rgba = None::<(String, u32)>;

    for attr in &el.attributes {
        match attr {
            RsxAttribute::Value { name, value } => {
                let attr_name = name.to_string();
                if matches!(
                    attr_name.as_str(),
                    "ariaLabel"
                        | "aria_label"
                        | "ariaLabelledby"
                        | "aria_labelledby"
                        | "title"
                        | "tooltip"
                ) {
                    has_label = true;
                }
                if attr_name == "role" {
                    has_role = Some(quote::ToTokens::to_token_stream(value).to_string());
                }
                if matches!(attr_name.as_str(), "ariaChecked" | "aria_checked") {
                    has_aria_checked = true;
                }
                if attr_name == "class"
                    && let Some(lits) = class_literals(attr)
                    && matches!(value, syn::Expr::Lit(_))
                {
                    for lit in lits {
                        for class in lit.value().split_ascii_whitespace() {
                            if class.contains(':') {
                                continue;
                            }
                            if let Some(Ok(op)) = resolve_style(class, mode.clone())
                                && let Some(StyleValue::Color { hex, alpha }) = op.value()
                            {
                                let rgba = if *alpha { *hex } else { (*hex << 8) | 0xff };
                                if class.starts_with("bg-") {
                                    bg_rgba = Some((class.to_owned(), rgba));
                                } else if class.starts_with("text-") {
                                    text_rgba = Some((class.to_owned(), rgba));
                                }
                            }
                        }
                    }
                }
            }
            RsxAttribute::Flag(name) => {
                let attr_name = name.to_string();
                if matches!(attr_name.as_str(), "ariaChecked" | "aria_checked") {
                    has_aria_checked = true;
                }
            }
            _ => {}
        }
    }

    // 1. Icon-only button without an accessible name.
    if tag == "button" && !has_label && is_icon_only_or_empty(&el.children) {
        out.push(Diagnostic {
            start,
            end,
            severity: DiagnosticSeverity::Warning,
            code: Some("rsx/a11y-button-name".into()),
            message: "Icon or empty `<button>` is missing an accessible name; add `ariaLabel={...}` or visible text.".into(),
            suggestion: None,
        });
    }

    // 2. Role and attribute combination check.
    if has_aria_checked {
        let valid_role = has_role.as_deref().is_some_and(|r| {
            r.contains("CheckBox")
                || r.contains("Checkbox")
                || r.contains("Radio")
                || r.contains("Switch")
                || r.contains("MenuItem")
        });
        if !valid_role {
            out.push(Diagnostic {
                start,
                end,
                severity: DiagnosticSeverity::Warning,
                code: Some("rsx/a11y-role-attribute".into()),
                message: "`ariaChecked` should be paired with a checkable `role` (e.g. Checkbox, Radio, Switch).".into(),
                suggestion: None,
            });
        }
    }

    // 3. Static foreground/background contrast check (only when both colors are opaque and statically known).
    if let (Some((bg_cls, bg)), Some((fg_cls, fg))) = (bg_rgba, text_rgba)
        && (bg & 0xff) == 0xff
        && (fg & 0xff) == 0xff
    {
        let ratio = contrast_ratio(bg, fg);
        if ratio < 4.5 {
            out.push(Diagnostic {
                start,
                end,
                severity: DiagnosticSeverity::Warning,
                code: Some("rsx/a11y-contrast".into()),
                message: format!(
                    "Low static color contrast ({ratio:.2}:1 < 4.5:1) between `{fg_cls}` and `{bg_cls}`."
                ),
                suggestion: None,
            });
        }
    }
}

fn is_icon_only_or_empty(children: &[RsxNode]) -> bool {
    if children.is_empty() {
        return true;
    }
    children.iter().all(|child| match child {
        RsxNode::Element(el) => {
            let tag = el.name.to_string();
            matches!(tag.as_str(), "svg" | "img")
        }
        _ => false,
    })
}

fn relative_luminance(rgba: u32) -> f64 {
    let channel = |shift: u32| -> f64 {
        let c = ((rgba >> shift) & 0xff) as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(24) + 0.7152 * channel(16) + 0.0722 * channel(8)
}

fn contrast_ratio(a: u32, b: u32) -> f64 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_icon_button_without_accessible_name() {
        let diags = check_body(
            "<button><svg src=\"icon.svg\"/></button>",
            ClassMode::PERMISSIVE,
        );
        assert!(
            diags
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-button-name"))
        );
        let ok = check_body(
            "<button ariaLabel=\"Close\"><svg src=\"icon.svg\"/></button>",
            ClassMode::PERMISSIVE,
        );
        assert!(ok.is_empty());
    }

    #[test]
    fn flags_low_static_contrast_and_allows_high_contrast() {
        let low = check_body(
            "<div class=\"bg-white text-zinc-200\">{\"hi\"}</div>",
            ClassMode::PERMISSIVE,
        );
        assert!(
            low.iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-contrast"))
        );
        let high = check_body(
            "<div class=\"bg-white text-zinc-900\">{\"hi\"}</div>",
            ClassMode::PERMISSIVE,
        );
        assert!(high.is_empty());
    }

    #[test]
    fn flags_aria_checked_without_checkable_role() {
        let bad = check_body("<div ariaChecked={true} />", ClassMode::PERMISSIVE);
        assert!(
            bad.iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-role-attribute"))
        );
        let ok = check_body(
            "<div role={Role::CheckBox} ariaChecked={true} />",
            ClassMode::PERMISSIVE,
        );
        assert!(ok.is_empty());
    }

    #[test]
    fn buttons_with_text_or_label_variants_are_not_flagged() {
        // Visible text content is an accessible name.
        assert!(check_body("<button>{\"Save\"}</button>", ClassMode::PERMISSIVE).is_empty());
        // title / tooltip / aria_labelledby all count as names.
        for attr in [
            "title=\"Save\"",
            "tooltip={tip}",
            "aria_labelledby={id}",
            "ariaLabelledby={id}",
        ] {
            let body = format!("<button {attr}><svg src=\"i.svg\"/></button>");
            assert!(
                check_body(&body, ClassMode::PERMISSIVE).is_empty(),
                "{attr}"
            );
        }
        // An empty button is icon-only-or-empty too.
        let empty = check_body("<button/>", ClassMode::PERMISSIVE);
        assert!(
            empty
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-button-name"))
        );
        // Non-icon content (a plain div child) is not flagged.
        let div_child = check_body("<button><div/></button>", ClassMode::PERMISSIVE);
        assert!(
            !div_child
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-button-name"))
        );
    }

    #[test]
    fn contrast_skips_transparent_prefixed_and_dynamic_classes() {
        // Alpha-blended colors are not statically opaque: no verdict.
        let alpha = check_body(
            "<div class=\"bg-black/50 text-white\">{\"hi\"}</div>",
            ClassMode::PERMISSIVE,
        );
        assert!(
            !alpha
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-contrast"))
        );
        // Variant-prefixed classes apply conditionally, so they are skipped entirely —
        // even together they must not produce a contrast verdict.
        let prefixed = check_body(
            "<div class=\"bg-black hover:text-zinc-200\">{\"hi\"}</div>",
            ClassMode::PERMISSIVE,
        );
        assert!(
            !prefixed
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-contrast"))
        );
        // Class lists built at runtime are not statically known.
        let dynamic = check_body(
            "<div class={computed}>{\"hi\"}</div>",
            ClassMode::PERMISSIVE,
        );
        assert!(dynamic.is_empty());
    }

    #[test]
    fn check_rust_offsets_point_into_the_original_source() {
        let source = "fn view() { rsx! { <button><svg src=\"i.svg\"/></button> }; }";
        let diags = check_rust(source, ClassMode::PERMISSIVE);
        assert_eq!(diags.len(), 1);
        let d = &diags[0];
        // The span covers the `button` tag name within the original source text.
        assert_eq!(&source[d.start..d.end], "button");
        assert!(source[..d.start].ends_with('<'));

        // Sources without any macro produce nothing and never panic.
        assert!(check_rust("fn plain() {}", ClassMode::PERMISSIVE).is_empty());
        // Unparsable RSX bodies yield no diagnostics rather than panicking.
        assert!(check_body("<div class=", ClassMode::PERMISSIVE).is_empty());
    }

    #[test]
    fn aria_checked_flag_form_and_other_checkable_roles_pass() {
        // Bare flag attribute form is also checked...
        let flag = check_body("<div ariaChecked />", ClassMode::PERMISSIVE);
        assert!(
            flag.iter()
                .any(|d| d.code.as_deref() == Some("rsx/a11y-role-attribute"))
        );
        // ...and Radio/Switch/MenuItem roles are all acceptable pairings.
        for role in ["Role::Radio", "Role::Switch", "Role::MenuItemCheckBox"] {
            let body = format!("<div role={{{role}}} ariaChecked={{true}} />");
            let ok = check_body(&body, ClassMode::PERMISSIVE);
            assert!(
                !ok.iter()
                    .any(|d| d.code.as_deref() == Some("rsx/a11y-role-attribute")),
                "{role}"
            );
        }
    }
}
