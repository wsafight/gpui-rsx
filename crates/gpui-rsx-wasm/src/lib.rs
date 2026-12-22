use std::cell::RefCell;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

type CachedTheme = (String, Result<Arc<gpui_rsx_core::Theme>, String>);

thread_local! {
    static CACHED_THEME: RefCell<Option<CachedTheme>> = const { RefCell::new(None) };
}

fn parse_cached_theme(theme_source: &str) -> (Option<Arc<gpui_rsx_core::Theme>>, Vec<String>) {
    CACHED_THEME.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some((source, parsed)) = slot.as_ref()
            && source == theme_source
        {
            return match parsed {
                Ok(theme) => (Some(Arc::clone(theme)), Vec::new()),
                Err(error) => (None, vec![error.clone()]),
            };
        }
        let parsed = gpui_rsx_core::Theme::parse(theme_source).map(Arc::new);
        let result = match &parsed {
            Ok(theme) => (Some(Arc::clone(theme)), Vec::new()),
            Err(error) => (None, vec![error.clone()]),
        };
        *slot = Some((theme_source.to_owned(), parsed));
        result
    })
}

/// All operations use the same parser and code generator as the Rust macros.
#[wasm_bindgen]
pub fn analyze(source: &str, strict: bool, tailwind: bool) -> String {
    analyze_with_theme(source, strict, tailwind, "")
}

/// Parses an in-memory rsx.toml. Expressions are displayed but never executed.
#[wasm_bindgen]
pub fn analyze_with_theme(
    source: &str,
    strict: bool,
    tailwind: bool,
    theme_source: &str,
) -> String {
    analyze_with_theme_options(source, strict, tailwind, theme_source, true)
}

/// Like [`analyze_with_theme`], but allows skipping pretty-printed expansion when the
/// expansion panel is collapsed in the playground.
#[wasm_bindgen]
pub fn analyze_with_theme_options(
    source: &str,
    strict: bool,
    tailwind: bool,
    theme_source: &str,
    include_expansion: bool,
) -> String {
    let (theme, theme_diagnostics) = parse_cached_theme(theme_source);
    let scale = theme
        .as_ref()
        .and_then(|t| t.scale())
        .unwrap_or(if tailwind {
            gpui_rsx_core::SpacingScale::Tailwind
        } else {
            gpui_rsx_core::SpacingScale::Px
        });
    let mode = gpui_rsx_core::ClassMode::builder()
        .strict(strict)
        .scale(scale)
        .theme(theme)
        .build();
    let result = if include_expansion {
        let report = gpui_rsx_tools::report_body(source, mode);
        serde_json::json!({
            "diagnostics": report.diagnostics,
            "theme_diagnostics": theme_diagnostics,
            "tailwind": scale == gpui_rsx_core::SpacingScale::Tailwind,
            "expansion": report.expansion,
            "preview": report.preview,
        })
        .to_string()
    } else {
        let diagnostics = gpui_rsx_tools::analyze_body(source, mode.clone());
        let preview = gpui_rsx_tools::preview::render(source, mode);
        serde_json::json!({
            "diagnostics": diagnostics,
            "theme_diagnostics": theme_diagnostics,
            "tailwind": scale == gpui_rsx_core::SpacingScale::Tailwind,
            "expansion": null,
            "preview": preview,
        })
        .to_string()
    };
    // The playground calls this on every keystroke; span bookkeeping would otherwise grow forever.
    gpui_rsx_tools::release_span_memory();
    result
}

#[wasm_bindgen]
pub fn format(source: &str) -> Result<String, JsValue> {
    let result = gpui_rsx_tools::format::body(source).map_err(|e| JsValue::from_str(&e));
    gpui_rsx_tools::release_span_memory();
    result
}

#[wasm_bindgen]
pub fn convert(source: &str) -> String {
    convert_with_options(source, false)
}

#[wasm_bindgen]
pub fn convert_with_options(source: &str, tailwind: bool) -> String {
    let mut options = gpui_rsx_tools::convert::ConversionOptions::default();
    options.tailwind = tailwind;
    let result = serde_json::to_string(&gpui_rsx_tools::convert::convert_with_options(
        source, options,
    ))
    .unwrap_or_else(|e| format!("{{\"Err\":{e:?}}}"));
    gpui_rsx_tools::release_span_memory();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn analyze_json(source: &str, strict: bool, tailwind: bool) -> Value {
        serde_json::from_str(&analyze(source, strict, tailwind)).unwrap()
    }

    #[test]
    fn analyze_reports_diagnostics_expansion_and_preview() {
        let report = analyze_json("<div class=\"flex-colum\"/>", false, false);
        let diagnostic = &report["diagnostics"][0];
        assert_eq!(diagnostic["severity"], "warning");
        assert_eq!(diagnostic["suggestion"], "flex-col");
        assert!(
            report["expansion"]["Ok"]
                .as_str()
                .unwrap()
                .contains("flex_colum")
        );
        assert!(
            report["preview"]["Ok"]
                .as_str()
                .unwrap()
                .contains("partial")
        );
    }

    #[test]
    fn analyze_flags_follow_the_requested_mode() {
        // Strict mode turns the unknown class into an error.
        let strict = analyze_json("<div class=\"nonsense\"/>", true, false);
        assert_eq!(strict["diagnostics"][0]["severity"], "error");

        // The tailwind flag rescales numeric lengths.
        let scaled = analyze_json("<div class=\"gap-4\"/>", false, true);
        assert!(
            scaled["expansion"]["Ok"]
                .as_str()
                .unwrap()
                .contains("16f32")
        );
        let unscaled = analyze_json("<div class=\"gap-4\"/>", false, false);
        assert!(
            unscaled["expansion"]["Ok"]
                .as_str()
                .unwrap()
                .contains("4f32")
        );
    }

    #[test]
    fn analyze_reports_parse_errors_instead_of_panicking() {
        let report = analyze_json("<div", false, false);
        assert!(report["expansion"]["Err"].is_string(), "{report}");
        assert!(report["preview"]["Err"].is_string(), "{report}");
    }

    #[test]
    fn convert_serializes_both_ok_and_err() {
        let converted: Value = serde_json::from_str(&convert("<div className=\"p-4\"/>")).unwrap();
        assert_eq!(converted["Ok"]["rsx"], "<div class=\"p-16\" />");
        assert_eq!(converted["Ok"]["diagnostics"].as_array().unwrap().len(), 0);

        let failed: Value = serde_json::from_str(&convert("not jsx")).unwrap();
        assert!(failed["Err"].is_string(), "{failed}");
    }

    #[test]
    fn analyze_with_theme_reports_theme_errors_without_panicking() {
        let source = "<div class=\"bg-brand\"/>";
        let themed = analyze_with_theme(source, false, false, "[colors]\nbrand = \"#123456\"\n");
        let report: Value = serde_json::from_str(&themed).unwrap();
        assert!(report["theme_diagnostics"].as_array().unwrap().is_empty());
        assert!(report["expansion"]["Ok"].as_str().unwrap().contains("rgb"));

        let broken = analyze_with_theme(source, false, false, "[nope]\n");
        let report: Value = serde_json::from_str(&broken).unwrap();
        assert_eq!(report["theme_diagnostics"].as_array().unwrap().len(), 1);
        assert!(
            report["theme_diagnostics"][0]
                .as_str()
                .unwrap()
                .contains("unknown section")
        );
    }

    #[test]
    fn analyze_with_theme_prefers_theme_scale_over_the_tailwind_flag() {
        let source = "<div class=\"gap-4\"/>";
        let report: Value = serde_json::from_str(&analyze_with_theme(
            source,
            false,
            false,
            "[options]\nspacing-scale = \"tailwind\"\n",
        ))
        .unwrap();
        assert_eq!(report["tailwind"], true);
        assert!(
            report["expansion"]["Ok"]
                .as_str()
                .unwrap()
                .contains("16f32")
        );
    }

    #[test]
    fn format_returns_formatted_bodies() {
        assert_eq!(
            format("<div class=\"flex\"><span /></div>").unwrap(),
            "<div class=\"flex\">\n    <span />\n</div>"
        );
        assert_eq!(format("<div />").unwrap(), "<div />");
    }

    #[test]
    fn convert_with_options_honours_tailwind() {
        // Tailwind conversion keeps numeric classes and switches to `rsx_tw!`.
        let converted: Value =
            serde_json::from_str(&convert_with_options("<div className=\"p-4\"/>", true)).unwrap();
        assert!(converted["Ok"]["rsx"].as_str().unwrap().contains("rsx_tw!"));
        assert!(converted["Ok"]["rsx"].as_str().unwrap().contains("p-4"));
        // The pixel-preserving conversion rewrites the class instead.
        let plain: Value =
            serde_json::from_str(&convert_with_options("<div className=\"p-4\"/>", false)).unwrap();
        assert_eq!(plain["Ok"]["rsx"], "<div class=\"p-16\" />");
    }

    #[test]
    fn analyze_with_theme_options_can_skip_the_expansion() {
        let source = "<div class=\"flex-colum\"/>";
        let report: Value =
            serde_json::from_str(&analyze_with_theme_options(source, false, false, "", false))
                .unwrap();
        // Diagnostics and the preview survive, but the expansion is a null placeholder.
        assert!(report["expansion"].is_null());
        assert_eq!(report["diagnostics"][0]["suggestion"], "flex-col");
        assert!(report["preview"]["Ok"].as_str().is_some());

        // The default path still includes the expansion.
        let full: Value =
            serde_json::from_str(&analyze_with_theme_options(source, false, false, "", true))
                .unwrap();
        assert!(full["expansion"]["Ok"].as_str().is_some());
    }

    #[test]
    fn cached_theme_parsing_is_consistent_across_calls_and_cache_states() {
        let theme_source = "[colors]\nbrand = \"#123456\"\n";
        let broken_source = "[nope]\n";

        // Valid, then identical repeat (cache hit), then broken (cache miss), then the
        // same broken source again (cached error) — every answer must stay consistent.
        for (source, expect_error) in [
            (theme_source, false),
            (theme_source, false),
            (broken_source, true),
            (broken_source, true),
            (theme_source, false),
        ] {
            let report: Value = serde_json::from_str(&analyze_with_theme(
                "<div class=\"bg-brand\"/>",
                false,
                false,
                source,
            ))
            .unwrap();
            assert_eq!(
                !report["theme_diagnostics"].as_array().unwrap().is_empty(),
                expect_error,
                "theme source: {source}"
            );
        }
    }
}
