//! Pretty-printed RSX expansion helpers used by the CLI, LSP hover and playground.
use crate::mode_for;
use gpui_rsx_core::ClassMode;
use gpui_rsx_core::syntax::RsxBody;
use proc_macro2::TokenStream;
use syn::Expr;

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

pub(crate) fn with_helper_note(code: String, dynamic: bool) -> String {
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

pub(crate) fn pretty_expansion(tokens: TokenStream) -> Result<String, String> {
    let expr = syn::parse2::<Expr>(tokens).map_err(|e| e.to_string())?;
    let file: syn::File = syn::parse_quote! { fn expanded() { #expr; } };
    Ok(prettyplease::unparse(&file))
}
