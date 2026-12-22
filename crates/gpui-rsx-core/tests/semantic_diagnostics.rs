use gpui_rsx_core::{ClassMode, RsxBody, SemanticDiagnosticCode, generate_body_with_diagnostics};

#[test]
fn constructor_conflicts_and_duplicate_attributes_point_to_the_second_name() {
    for (source, offending) in [
        ("<img base={image()} src={load()}/>", "src"),
        ("<img src={first()} source={second()}/>", "source"),
        ("<div id={first()} id={second()}/>", "id"),
        ("<div key={one} key={two}/>", "key"),
        ("<div base={one} base={two}/>", "base"),
        (
            "<canvas prepaint={before} paint={after} base={made()}/>",
            "base",
        ),
        (
            "<uniform_list base={list()} count={len} render={row}/>",
            "count",
        ),
        (
            "<uniform_list itemCount={a} item_count={b} render={row}/>",
            "item_count",
        ),
        (
            "<div onUnknownClass={a} onUnknownClass={b}/>",
            "onUnknownClass",
        ),
    ] {
        let body: RsxBody = syn::parse_str(source).unwrap();
        let expansion = generate_body_with_diagnostics(&body, ClassMode::PERMISSIVE);
        assert!(
            expansion.tokens.to_string().contains("compile_error"),
            "{source}"
        );
        let diagnostic = &expansion.diagnostics[0];
        assert_eq!(
            diagnostic.code,
            SemanticDiagnosticCode::ConflictingAttribute
        );
        assert_eq!(
            diagnostic.span.byte_range().start,
            source.rfind(offending).unwrap()
        );
    }
    let body =
        syn::parse_str(r#"<div base={view} whenClass={(a,"flex")} whenClass={(b,"hidden")}/>"#)
            .unwrap();
    assert!(
        generate_body_with_diagnostics(&body, ClassMode::PERMISSIVE)
            .diagnostics
            .is_empty()
    );
}

#[test]
fn custom_constructor_paths_and_base_expressions_bypass_native_requirements() {
    let source =
        "<><ui::img/><img base={make_image()}/><canvas prepaint={prepaint} paint={paint}/></>";
    let body: RsxBody = syn::parse_str(source).unwrap();
    let expansion = generate_body_with_diagnostics(&body, ClassMode::STRICT);
    assert!(expansion.diagnostics.is_empty());
    assert!(!expansion.tokens.to_string().contains("compile_error"));
}

#[test]
fn explicit_keys_and_ids_fix_nested_loop_errors() {
    let source = "<div>{for row in rows {<><button key={row.id} onClick={handler}/><div id={row.id} class=\"active:bg-red-500\"/></>}}</div>";
    let body: RsxBody = syn::parse_str(source).unwrap();
    let expansion = generate_body_with_diagnostics(&body, ClassMode::STRICT);
    assert!(expansion.diagnostics.is_empty());
    assert!(!expansion.tokens.to_string().contains("compile_error"));
}

#[test]
fn literal_keys_warn_only_when_used_for_loop_ids() {
    let source = r#"<div key="outside" onClick={handler}>{for item in items {
        <div key="ignored"/>
        <div key="overridden" id={item.id} onClick={handler}/>
        <div key={item.id} onClick={handler}/>
        <div key="same" onClick={handler}/>
        <uniform_list key={(-7)} count={10} render={render_rows}/>
        <div>{for cell in item.cells {<div key={true} class="active:opacity-50"/>}}</div>
    }}</div>"#;
    let body: RsxBody = syn::parse_str(source).unwrap();
    let expansion = generate_body_with_diagnostics(&body, ClassMode::STRICT);
    let spans = expansion
        .diagnostics
        .iter()
        .map(|diagnostic| {
            assert_eq!(diagnostic.code, SemanticDiagnosticCode::ConstantLoopKey);
            assert_eq!(diagnostic.code.severity(), gpui_rsx_core::Severity::Warning);
            assert!(diagnostic.suggestion.is_none());
            &source[diagnostic.span.byte_range()]
        })
        .collect::<Vec<_>>();
    assert_eq!(spans, [r#""same""#, "(-7)", "true"]);
    let tokens = expansion.tokens.to_string();
    assert_eq!(tokens.matches("deprecated").count(), 3);
    assert!(!tokens.contains("compile_error"));
}

#[test]
fn sibling_errors_share_codes_spans_and_compile_messages() {
    let source = "<><img/><canvas/>{for row in rows {<button onClick={handler}/><div onClick={handler}/>}}</>";
    let body: RsxBody = syn::parse_str(source).unwrap();
    let expansion = generate_body_with_diagnostics(&body, ClassMode::PERMISSIVE);
    assert_eq!(expansion.diagnostics.len(), 4);
    assert_eq!(
        expansion
            .tokens
            .to_string()
            .matches("compile_error")
            .count(),
        4
    );
    let codes = expansion
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect::<Vec<_>>();
    assert_eq!(
        codes,
        [
            SemanticDiagnosticCode::MissingRequiredAttribute,
            SemanticDiagnosticCode::MissingRequiredAttribute,
            SemanticDiagnosticCode::MissingLoopKey,
            SemanticDiagnosticCode::MissingLoopKey
        ]
    );
    let tags = expansion
        .diagnostics
        .iter()
        .map(|diagnostic| &source[diagnostic.span.byte_range()])
        .collect::<Vec<_>>();
    assert_eq!(tags, ["img", "canvas", "button", "div"]);
    for diagnostic in expansion.diagnostics {
        assert_eq!(
            syn::parse2::<syn::ItemMacro>(diagnostic.to_compile_error())
                .unwrap()
                .mac
                .path
                .segments
                .last()
                .unwrap()
                .ident,
            "compile_error"
        );
        assert!(!diagnostic.message.is_empty());
    }
}

#[test]
fn uniform_list_and_composable_class_arrays_participate_in_semantic_diagnostics() {
    let source = "<><uniform_list/><uniform_list count={10}/>{for item in items {<uniform_list count={10} render={render_rows}/><div class={[\"flex\", active && \"active:opacity-75\"]}/>}}</>";
    let body: RsxBody = syn::parse_str(source).unwrap();
    let expansion = generate_body_with_diagnostics(&body, ClassMode::STRICT);
    let codes: Vec<_> = expansion.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(
        codes,
        [
            SemanticDiagnosticCode::MissingRequiredAttribute,
            SemanticDiagnosticCode::MissingRequiredAttribute,
            SemanticDiagnosticCode::MissingLoopKey,
            SemanticDiagnosticCode::MissingLoopKey,
        ]
    );
    assert!(
        expansion.diagnostics[0]
            .message
            .contains("requires `count`")
    );
    assert!(
        expansion.diagnostics[1]
            .message
            .contains("requires `render`")
    );

    // Keyed uniform_list and keyed stateful class array pass cleanly.
    let valid = "<div>{for item in items {<uniform_list key={item.id} count={10} render={render_rows}/><div key={item.id} class={[\"flex\", active && \"active:opacity-75\"]}/>}}</div>";
    let valid_body: RsxBody = syn::parse_str(valid).unwrap();
    let valid_expansion = generate_body_with_diagnostics(&valid_body, ClassMode::STRICT);
    assert!(valid_expansion.diagnostics.is_empty());
}

#[test]
fn constructor_args_reject_base_conflicts_and_native_tags() {
    let conflict = syn::parse_str::<RsxBody>(r#"<Button("save") base={Button::new("other")} />"#)
        .err()
        .expect("conflicting args and base must fail")
        .to_string();
    assert!(
        conflict.contains("Cannot combine constructor arguments"),
        "{conflict}"
    );

    for native in [
        r#"<div("id") />"#,
        r#"<svg("icon.svg") />"#,
        "<img()/>",
        "<canvas()/>",
        "<uniform_list()/>",
    ] {
        let body: RsxBody = syn::parse_str(native).unwrap();
        let expansion = generate_body_with_diagnostics(&body, ClassMode::PERMISSIVE);
        assert_eq!(expansion.diagnostics.len(), 1);
        let diagnostic = &expansion.diagnostics[0];
        assert_eq!(
            diagnostic.code,
            SemanticDiagnosticCode::UnsupportedNativeConstructorArgs
        );
        assert_eq!(
            &native[diagnostic.span.byte_range()],
            &native[1..native.find('(').unwrap()]
        );
        let tokens = expansion.tokens.to_string();
        assert_eq!(tokens, diagnostic.to_compile_error().to_string());
        assert!(tokens.contains("compile_error"), "{native}: {tokens}");
        assert!(
            tokens.contains("does not accept parenthesized constructor arguments"),
            "{native}: {tokens}"
        );
    }
}

#[test]
fn inline_dynamic_helper_includes_static_theme_tokens() {
    let theme = std::sync::Arc::new(
        gpui_rsx_core::Theme::parse(
            "[colors]\nbrand = \"#2563eb\"\n[radius]\ncard = \"12px\"\n[spacing]\ngutter = \"18px\"\n",
        )
        .unwrap(),
    );
    let mode = ClassMode::STRICT.with_theme(Some(theme));
    let expanded = gpui_rsx_core::expand_str("<div class={cls} />", mode)
        .unwrap()
        .to_string();
    assert!(expanded.contains("\"bg-brand\""), "{expanded}");
    assert!(expanded.contains("\"rounded-card\""), "{expanded}");
    assert!(expanded.contains("\"p-gutter\""), "{expanded}");
}
