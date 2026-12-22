use crate::parser::{RsxAttribute, RsxElement};
use proc_macro2::{Span, TokenStream};
use syn::spanned::Spanned;

#[derive(Debug)]
pub(crate) struct CodegenErrors {
    pub(crate) tokens: TokenStream,
    pub(crate) diagnostics: Vec<SemanticDiagnostic>,
}

impl From<SemanticDiagnostic> for CodegenErrors {
    fn from(diagnostic: SemanticDiagnostic) -> Self {
        Self {
            tokens: diagnostic.to_compile_error(),
            diagnostics: vec![diagnostic],
        }
    }
}

/// Helper-free expansion with typed semantic diagnostics and runtime requirements.
pub struct BodyExpansion {
    pub tokens: TokenStream,
    pub uses_inline_runtime: bool,
    pub diagnostics: Vec<SemanticDiagnostic>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SemanticDiagnosticCode {
    ConflictingAttribute,
    MissingLoopKey,
    ConstantLoopKey,
    MissingRequiredAttribute,
    UnsupportedNativeConstructorArgs,
}

impl SemanticDiagnosticCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConflictingAttribute => "rsx/conflicting-attribute",
            Self::MissingLoopKey => "rsx/missing-loop-key",
            Self::ConstantLoopKey => "rsx/constant-loop-key",
            Self::MissingRequiredAttribute => "rsx/missing-required-attribute",
            Self::UnsupportedNativeConstructorArgs => "rsx/unsupported-native-constructor-args",
        }
    }

    pub const fn severity(self) -> crate::Severity {
        match self {
            Self::ConstantLoopKey => crate::Severity::Warning,
            Self::ConflictingAttribute
            | Self::MissingLoopKey
            | Self::MissingRequiredAttribute
            | Self::UnsupportedNativeConstructorArgs => crate::Severity::Error,
        }
    }
}

/// A semantic diagnostic shared by macro expansion and editor tooling.
#[derive(Clone, Debug)]
pub struct SemanticDiagnostic {
    pub code: SemanticDiagnosticCode,
    pub span: Span,
    pub message: String,
    /// Replacement text for `span`, when a quick fix is available.
    pub suggestion: Option<String>,
}

impl SemanticDiagnostic {
    pub(crate) fn conflicting_attribute(name: &syn::Ident, previous: &str) -> Self {
        Self {
            code: SemanticDiagnosticCode::ConflictingAttribute,
            span: name.span(),
            message: format!(
                "`{name}` conflicts with `{previous}` on the same element; supply only one value."
            ),
            suggestion: None,
        }
    }

    pub(crate) fn constant_loop_key(key: &syn::Expr) -> Self {
        Self {
            code: SemanticDiagnosticCode::ConstantLoopKey,
            span: key.span(),
            message: "A literal `key` in a for-loop produces the same ID on every iteration. Use a stable per-item value such as `key={item.id}`.".into(),
            suggestion: None,
        }
    }

    pub(crate) fn missing_loop_key(element: &RsxElement, name: &str) -> Self {
        let key = r#"key={todo!("choose a stable unique key") as usize}"#;
        let tag = &element.name.path;
        let (span, suggestion) = if element.args.is_some() {
            element
                .attributes
                .iter()
                .find_map(|attr| match attr {
                    RsxAttribute::Flag(ident) | RsxAttribute::Value { name: ident, .. } => {
                        Some((ident.span(), Some(format!("{key} {ident}"))))
                    }
                    RsxAttribute::StateClass { method, .. } => {
                        Some((method.span(), Some(format!("{key} {method}Class"))))
                    }
                    _ => None,
                })
                .unwrap_or((tag.span(), None))
        } else {
            (tag.span(), Some(format!("{name} {key}")))
        };
        Self {
            code: SemanticDiagnosticCode::MissingLoopKey,
            span,
            message: crate::diagnostics::for_loop_missing_key_error(tag, name).to_string(),
            suggestion,
        }
    }

    pub(crate) fn unsupported_native_constructor_args<T: Spanned>(tag: &T, name: &str) -> Self {
        Self {
            code: SemanticDiagnosticCode::UnsupportedNativeConstructorArgs,
            span: tag.span(),
            message: crate::diagnostics::unsupported_native_constructor_args_error(tag, name)
                .to_string(),
            suggestion: None,
        }
    }

    pub(crate) fn missing_required_attribute<T: Spanned>(
        tag: &T,
        name: &str,
        required: &str,
        example: &str,
    ) -> Self {
        Self {
            code: SemanticDiagnosticCode::MissingRequiredAttribute,
            span: tag.span(),
            message: crate::diagnostics::missing_required_attribute_error(
                tag, name, required, example,
            )
            .to_string(),
            suggestion: None,
        }
    }

    pub fn to_compile_error(&self) -> proc_macro2::TokenStream {
        syn::Error::new(self.span, &self.message).to_compile_error()
    }
}
