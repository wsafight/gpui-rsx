//! 运行时 class 处理
//!
//! 生成运行时动态 class 字符串解析和应用的代码。
//! 当 class 属性的值是表达式而非字符串字面量时使用。
//!
//! 优化：使用进程级缓存保存完整 helper 源码，避免多个动态 class 重复生成和分段解析。

use super::class::{ClassMode, ClassOutcome, SpacingScale, analyze_class};
use super::tables::{LENGTH_CLASS_SPECS, dynamic_common_classes, supports_negative_length};
mod color;
use color::generate_color_fallback_code;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use std::sync::OnceLock;
use syn::spanned::Spanned;

// 缓存所有 match 分支拼接后的字符串（每个进程和 spacing scale 只生成一次）
//
// 注意：不能缓存 proc_macro2::TokenStream，因为它的 token handle 绑定到
// 当前 proc macro 调用的 bridge 连接。每次调用结束后 bridge 失效，
// 下次调用时旧 handle 变成悬垂引用，导致 "use-after-free" panic。
//
// 优化：将完整 helper 缓存为单个字符串，每次宏调用只做 1 次 parse，
// 避免 common/color/numeric 三段代码分别重建和解析。
static PX_HELPER_STR: OnceLock<String> = OnceLock::new();
static TAILWIND_HELPER_STR: OnceLock<String> = OnceLock::new();

/// 获取完整动态 class helper（只与数值刻度有关，未知 class 的处理由调用点注入）。
///
/// 缓存字符串而非 `TokenStream`，避免跨 proc-macro bridge 保存失效的 token handle。
pub(crate) fn get_cached_dynamic_class_helper(mode: ClassMode) -> TokenStream {
    if mode
        .theme()
        .is_some_and(|theme| !theme.static_class_expansions().is_empty())
    {
        return generate_dynamic_class_helper(mode);
    }
    let cell = match mode.scale() {
        SpacingScale::Px => &PX_HELPER_STR,
        SpacingScale::Tailwind => &TAILWIND_HELPER_STR,
    };
    let source = cell.get_or_init(|| generate_dynamic_class_helper(mode).to_string());
    source
        .parse::<TokenStream>()
        .expect("cached dynamic class helper is valid")
}

/// 生成运行时 class 解析代码
///
/// 当 class 属性是动态表达式时，生成一个在运行时解析和应用 class 的闭包。
///
/// 解析顺序：
/// 1. **静态 match 表**（快速路径）：GPUI 无参样式方法 + 常用语义 class
/// 2. **颜色前缀解析**：完整 Tailwind 色板 + arbitrary hex / rgb() / rgba()
/// 3. **数值前缀解析**：间距/尺寸/透明度/grid 等任意数值
/// 4. **未知 class**：交给 `on_unknown` 回调
///
/// 未知 class 的默认处理：宽松模式在 debug 构建中提示（逐条一次，或开启
/// `dynamic-class-report` 后在进程退出时汇总），严格模式 panic。
/// 元素上的 `onUnknownClass={|class| ...}` 可替换默认处理，避免生产环境崩溃。
///
/// # 代码体积优化
///
/// 一次 RSX 宏调用内的所有动态 class 共享外层块中的一个泛型 helper。
/// 各属性仍保留自己的表达式求值、未知 class 回调和诊断位置。
pub(crate) fn generate_dynamic_class_code_with_mode(
    class_expr: &syn::Expr,
    mode: ClassMode,
    unknown_class_handler: Option<&syn::Expr>,
    el: &syn::Ident,
) -> TokenStream {
    let style = syn::Ident::new("__style", Span::mixed_site());
    let class = syn::Ident::new("__class", Span::mixed_site());
    let class_str = syn::Ident::new("__class_str", Span::mixed_site());
    let class_value = syn::Ident::new("__class_expr", Span::mixed_site());
    let on_unknown = syn::Ident::new("__on_unknown", Span::mixed_site());
    let unknown_handler = syn::Ident::new("__rsx_unknown_class_handler", Span::mixed_site());
    let handler_arg = syn::Ident::new("__handler", Span::mixed_site());
    let handler = match unknown_class_handler {
        Some(handler) => quote! { #handler },
        None => default_unknown_handler(mode.clone()),
    };

    let apply = if let Some(path) = mode.dynamic_runtime_path() {
        let helper = match mode.scale() {
            SpacingScale::Px => quote! { px },
            SpacingScale::Tailwind => quote! { tailwind },
        };
        quote! {
            let mut #el = #el;
            let #style = Styled::style(&mut #el);
            *#style = #path::#helper(std::mem::take(#style), #class_str, &mut #on_unknown);
            #el
        }
    } else {
        quote! {
            let mut #el = #el;
            let #style = Styled::style(&mut #el);
            *#style = #class_str
                .split_ascii_whitespace()
                .fold(::core::mem::take(#style), |#style, #class| {
                    __rsx_apply_class(#style, #class, &mut #on_unknown)
                });
            #el
        }
    };

    let result = quote! { if #class_str.is_empty() { #el } else { #apply } };
    let result = if let Some(edges) = super::format_class::static_edges(class_expr, mode.clone()) {
        let prefix = super::class::parse_class_string_with_mode(
            &edges.prefix,
            mode.clone(),
            class_expr.span(),
        );
        let suffix =
            super::class::parse_class_string_with_mode(&edges.suffix, mode, class_expr.span());
        let prefix_len = edges.prefix.len();
        let suffix_len = edges.suffix.len();
        let prefix_text = &edges.prefix;
        let suffix_text = &edges.suffix;
        let min_len = prefix_len + suffix_len;
        quote! {
            // An unqualified format! can be shadowed by a user macro. Verify its
            // actual output before assuming literal edges or slicing byte offsets.
            if #class_str.len() >= #min_len
                && #class_str.starts_with(#prefix_text)
                && #class_str.ends_with(#suffix_text)
            {
                let #class_str = &#class_str[#prefix_len..#class_str.len() - #suffix_len];
                let #el = #el #(#prefix)*;
                let #el = #result;
                #el #(#suffix)*
            } else {
                #result
            }
        }
    } else {
        result
    };

    quote! {
        {
            fn #unknown_handler<F: FnMut(&str)>(#handler_arg: F) -> F {
                #handler_arg
            }
            #[allow(unused_mut)]
            let mut #on_unknown = #unknown_handler(#handler);
            let #class_value = #class_expr;
            // AsRef<str>：&str、String、Cow<str> 均零拷贝通过
            let #class_str: &str = #class_value.as_ref();
            #result
        }
    }
}

fn default_unknown_handler(mode: ClassMode) -> TokenStream {
    let class = syn::Ident::new("__class", Span::mixed_site());
    if mode.is_strict() {
        return quote! {
            |#class: &str| {
                panic!(
                    "[gpui-rsx] unsupported dynamic class {:?} in strict mode. \
                     Pass onUnknownClass={{|class| ...}} to handle it without panicking, \
                     or use rsx! / rsx_permissive! to ignore unsupported dynamic classes.",
                    #class
                );
            }
        };
    }

    let report = if mode.reports_dynamic_at_exit() {
        quote! {
            static __RSX_IGNORED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> =
                std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashSet::new()));
            static __RSX_REGISTER: std::sync::Once = std::sync::Once::new();

            extern "C" fn __rsx_report_ignored_classes() {
                if let Ok(ignored) = __RSX_IGNORED.lock() {
                    if !ignored.is_empty() {
                        let mut names: Vec<_> = ignored.iter().cloned().collect();
                        names.sort();
                        eprintln!(
                            "[gpui-rsx] {} dynamic class(es) ignored at {}: {}",
                            ignored.len(),
                            concat!(file!(), ":", line!()),
                            names.join(", ")
                        );
                    }
                }
            }

            __RSX_REGISTER.call_once(|| {
                unsafe extern "C" {
                    fn atexit(callback: extern "C" fn()) -> i32;
                }
                // SAFETY: registers a plain `extern "C"` function without captured state.
                unsafe {
                    atexit(__rsx_report_ignored_classes);
                }
            });
            if let Ok(mut ignored) = __RSX_IGNORED.lock() {
                if ignored.len() < 256 && #class.len() <= 256 && !ignored.contains(#class) {
                    ignored.insert(#class.to_owned());
                }
            }
        }
    } else {
        quote! {
            // 同一生成点的同一未知 class 只提示一次，避免 render loop 反复刷 stderr。
            static __RSX_WARNED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> =
                std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashSet::new()));
            if let Ok(mut warned) = __RSX_WARNED.lock() {
                if warned.len() < 256 && #class.len() <= 256 && !warned.contains(#class) {
                    warned.insert(#class.to_owned());
                    eprintln!(
                        "[gpui-rsx] warning: dynamic class {:?} ignored at {} (unsupported class)\n  \
                         hint: static literals such as class=\"{}\" are checked at compile time",
                        #class,
                        concat!(file!(), ":", line!()),
                        #class
                    );
                }
            }
        }
    };

    quote! {
        |#class: &str| {
            // 仅在 debug 构建中提示，避免 release 中每帧触发 syscall 污染日志。
            #[cfg(debug_assertions)]
            {
                #report
            }
            let _ = #class;
        }
    }
}

fn generate_dynamic_class_helper(mode: ClassMode) -> TokenStream {
    dynamic_class_helper(
        mode,
        quote! { fn __rsx_apply_class<E: Styled>(el: E, class: &str, on_unknown: &mut dyn FnMut(&str)) -> E },
    )
}

/// Generates the optional crate-wide runtime without depending on a particular GPUI crate.
pub fn generate_runtime_module(gpui: &syn::Path) -> TokenStream {
    generate_runtime_module_with_theme(gpui, None)
}

/// Generates the crate-wide runtime module, including static tokens from `rsx.toml` when present.
pub fn generate_runtime_module_with_theme(
    gpui: &syn::Path,
    theme: Option<&crate::theme::Theme>,
) -> TokenStream {
    let theme_arc = theme.cloned().map(std::sync::Arc::new);
    let helpers = [("px", SpacingScale::Px), ("tailwind", SpacingScale::Tailwind)]
        .into_iter()
        .map(|(name, scale)| {
            let name = syn::Ident::new(name, Span::call_site());
            let mode = ClassMode::PERMISSIVE
                .with_scale(scale)
                .with_theme(theme_arc.clone());
            let matcher = dynamic_class_helper(mode, quote! {
                fn __rsx_apply_class(el: StyleRefinement, class: &str, on_unknown: &mut dyn FnMut(&str)) -> StyleRefinement
            });
            quote! {
                #[doc(hidden)]
                pub fn #name(mut el: StyleRefinement, classes: &str, on_unknown: &mut dyn FnMut(&str)) -> StyleRefinement {
                    // The public `px` helper must not shadow GPUI's length constructor.
                    use #gpui::px;
                    #matcher
                    for class in classes.split_ascii_whitespace() {
                        el = __rsx_apply_class(el, class, on_unknown);
                    }
                    el
                }
            }
        });
    quote! {
        #[doc(hidden)]
        pub mod rsx_runtime {
            #[allow(unused_imports)]
            use #gpui::{prelude::*, *};
            #(#helpers)*
        }
    }
}

fn dynamic_class_helper(mode: ClassMode, signature: TokenStream) -> TokenStream {
    let common_classes = generate_common_class_matches(mode.clone());
    let color_fallbacks = generate_color_fallback_code();
    let numeric_fallbacks = generate_numeric_fallback_code(mode.scale());

    quote! {
        #[inline(never)]
        #signature {
            match class.as_bytes().first().copied() {
                #(#common_classes)*
                _ => {}
            }
            #color_fallbacks
            #numeric_fallbacks
            on_unknown(class);
            el
        }
    }
}

/// 生成数值前缀的回退匹配代码
///
/// 在静态 match 表未命中时，通过前缀识别 + `parse::<f32>()` 处理任意数值 class。
/// 每条 if-let 使用 `return` 提前返回；若全部未命中，执行流到达调用方的 `el`。
///
/// 优先检查较长前缀（`gap-x-` 先于 `gap-`），确保精确匹配：
/// `gap-x-4` 的 `strip_prefix("gap-")` 得 `"x-4"`，`parse::<f32>()` 失败，
/// 自然回退到 `gap-x-` 分支，无需额外排序。
fn generate_numeric_fallback_code(scale: SpacingScale) -> TokenStream {
    let factor = scale.factor();
    let length_fallbacks = LENGTH_CLASS_SPECS
        .iter()
        .map(|spec| generate_length_fallback(spec, factor));
    let negative_length_fallbacks = LENGTH_CLASS_SPECS
        .iter()
        .filter(|spec| supports_negative_length(spec.method))
        .map(|spec| generate_negative_length_fallback(spec, factor));
    let usize_fallbacks = [("line-clamp-", "line_clamp")]
        .into_iter()
        .map(|(prefix, method)| generate_integer_fallback(prefix, method, "usize"));
    let u16_fallbacks = [
        ("col-span-", "col_span"),
        ("row-span-", "row_span"),
        ("grid-cols-", "grid_cols"),
        ("grid-rows-", "grid_rows"),
    ]
    .into_iter()
    .map(|(prefix, method)| generate_integer_fallback(prefix, method, "u16"));
    let i16_fallbacks = [
        ("col-start-", "col_start"),
        ("col-end-", "col_end"),
        ("row-start-", "row_start"),
        ("row-end-", "row_end"),
    ]
    .into_iter()
    .map(|(prefix, method)| generate_integer_fallback(prefix, method, "i16"));

    quote! {
        trait __RsxFiniteFloat {
            fn __rsx_finite(self) -> Result<f32, ()>;
        }

        impl __RsxFiniteFloat for Result<f32, std::num::ParseFloatError> {
            fn __rsx_finite(self) -> Result<f32, ()> {
                match self {
                    Ok(n) if n.is_finite() => Ok(n),
                    _ => Err(()),
                }
            }
        }

        enum __RsxLength {
            Px(f32),
            Rem(f32),
            Relative(f32),
        }

        fn __rsx_parse_length(
            rest: &str,
            factor: f32,
            percent: bool,
            fraction: bool,
        ) -> Option<__RsxLength> {
            if let Some(inner) = rest.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                if let Some(raw) = inner.strip_suffix("px") {
                    return Some(__RsxLength::Px(raw.parse::<f32>().__rsx_finite().ok()?));
                }
                if let Some(raw) = inner.strip_suffix("rem") {
                    return Some(__RsxLength::Rem(raw.parse::<f32>().__rsx_finite().ok()?));
                }
                if percent {
                    if let Some(raw) = inner.strip_suffix('%') {
                        return Some(__RsxLength::Relative(raw.parse::<f32>().__rsx_finite().ok()? / 100.0));
                    }
                }
                return None;
            }
            if fraction {
                if let Some((num, den)) = rest.split_once('/') {
                    let num = num.parse::<f32>().__rsx_finite().ok()?;
                    let den = den.parse::<f32>().__rsx_finite().ok()?;
                    let ratio = num / den;
                    return (den > 0.0 && ratio.is_finite()).then_some(__RsxLength::Relative(ratio));
                }
            }
            let scaled = rest.parse::<f32>().__rsx_finite().ok()? * factor;
            scaled.is_finite().then_some(__RsxLength::Px(scaled))
        }

        #(#length_fallbacks)*
        #(#negative_length_fallbacks)*
        if let Some(inner) = class.strip_prefix("text-[").and_then(|rest| rest.strip_suffix(']')) {
            if let Some(raw) = inner.strip_suffix("px") {
                if let Ok(n) = raw.parse::<f32>().__rsx_finite() { return el.text_size(px(n)); }
            }
            if let Some(raw) = inner.strip_suffix("rem") {
                if let Ok(n) = raw.parse::<f32>().__rsx_finite() { return el.text_size(rems(n)); }
            }
        }
        // --- opacity: opacity-50 → 0.50 ---
        if let Some(rest) = class.strip_prefix("opacity-") {
            if let Ok(n) = rest.parse::<f32>().__rsx_finite() {
                if (0.0..=100.0).contains(&n) {
                    return el.opacity(n / 100.0);
                }
            }
        }
        #(#usize_fallbacks)*
        #(#u16_fallbacks)*
        #(#i16_fallbacks)*
    }
}

fn generate_length_fallback(spec: &super::tables::LengthClassSpec, factor: f32) -> TokenStream {
    let prefix = spec.prefix;
    let method = syn::Ident::new(spec.method, Span::call_site());
    let percent = spec.family.allows_percent();
    let fraction = spec.family.allows_fraction();
    let relative = if percent || fraction {
        quote! {
            Some(__RsxLength::Relative(n)) => return el.#method(relative(n)),
        }
    } else {
        quote! {}
    };

    quote! {
        if let Some(rest) = class.strip_prefix(#prefix) {
            match __rsx_parse_length(rest, #factor, #percent, #fraction) {
                Some(__RsxLength::Px(n)) => return el.#method(px(n)),
                Some(__RsxLength::Rem(n)) => return el.#method(rems(n)),
                #relative
                _ => {}
            }
        }
    }
}

/// Numeric fallback for negated classes (`-m-4`): identical prefix matching with
/// negated values. Only families GPUI itself ships `*_neg_*` presets for are matched;
/// the spec order keeps longer prefixes (`-gap-x-` before `-gap-`) ahead.
fn generate_negative_length_fallback(
    spec: &super::tables::LengthClassSpec,
    factor: f32,
) -> TokenStream {
    let negative_prefix = format!("-{}", spec.prefix);
    let method = syn::Ident::new(spec.method, Span::call_site());
    let percent = spec.family.allows_percent();
    let fraction = spec.family.allows_fraction();
    let relative = if percent || fraction {
        quote! {
            Some(__RsxLength::Relative(n)) => return el.#method(relative(-n)),
        }
    } else {
        quote! {}
    };

    quote! {
        if let Some(rest) = class.strip_prefix(#negative_prefix) {
            match __rsx_parse_length(rest, #factor, #percent, #fraction) {
                Some(__RsxLength::Px(n)) => return el.#method(px(-n)),
                Some(__RsxLength::Rem(n)) => return el.#method(rems(-n)),
                #relative
                _ => {}
            }
        }
    }
}

fn generate_integer_fallback(prefix: &'static str, method: &'static str, ty: &str) -> TokenStream {
    let method = syn::Ident::new(method, Span::call_site());
    let ty: TokenStream = ty.parse().expect("integer fallback type is valid");

    quote! {
        if let Some(rest) = class.strip_prefix(#prefix) {
            if let Ok(n) = rest.parse::<#ty>() {
                return el.#method(n);
            }
        }
    }
}

/// 生成常用 class 的 match 分支
///
/// 返回一个 match arm 列表，每个 arm 匹配一个 class 字符串并应用相应的方法。
/// 通过 thread_local 缓存，整个编译过程只调用一次。
///
fn generate_common_class_matches(mode: ClassMode) -> Vec<TokenStream> {
    let mut table = std::collections::BTreeMap::<String, TokenStream>::new();
    for class in dynamic_common_classes() {
        table.insert(
            (*class).to_owned(),
            parse_dynamic_common_class(class, mode.clone()),
        );
    }
    if let Some(theme) = mode.theme() {
        for (class, tokens) in theme.static_class_expansions() {
            table.insert(class, quote! { el #tokens });
        }
    }
    let mut groups = std::collections::BTreeMap::<u8, Vec<TokenStream>>::new();
    for (class, method) in table {
        if let Some(&first) = class.as_bytes().first() {
            groups
                .entry(first)
                .or_default()
                .push(quote! { #class => return #method, });
        }
    }
    groups
        .into_iter()
        .map(|(first, arms)| {
            quote! {
                Some(#first) => match class { #(#arms)* _ => {} },
            }
        })
        .collect()
}

fn parse_dynamic_common_class(class: &str, mode: ClassMode) -> TokenStream {
    match class {
        "debug-outline" => quote! {
            {
                #[cfg(debug_assertions)]
                {
                    el.debug()
                }
                #[cfg(not(debug_assertions))]
                {
                    el
                }
            }
        },
        _ => {
            // 只用数值刻度；主题令牌需要渲染上下文，不进入动态 helper。
            let ClassOutcome::Supported(method_call) =
                analyze_class(class, ClassMode::PERMISSIVE.with_scale(mode.scale())).outcome
            else {
                panic!("unsupported dynamic common class `{class}`");
            };
            quote! { el #method_call }
        }
    }
}
