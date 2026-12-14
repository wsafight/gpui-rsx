#![cfg(debug_assertions)]

use gpui::*;

#[test]
fn debug_reports_keep_only_the_first_256_short_distinct_names() {
    const CHILD: &str = "RSX_TEST_UNKNOWN_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let classes = std::iter::once("x".repeat(257))
            .chain((0..10_000).map(|index| format!("unknown-{index:05}")))
            .chain(std::iter::once("unknown-00000".into()));
        for class in classes {
            let _ = gpui_rsx::rsx! { <div class={class} /> };
        }
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .env(CHILD, "1")
        .arg("--nocapture")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("unknown-00000") && text.contains("unknown-00255"));
    assert!(!text.contains("unknown-00256") && !text.contains("unknown-09999"));
    assert!(!text.contains(&"x".repeat(257)));
    if cfg!(feature = "dynamic-class-report") {
        assert!(text.contains("256 dynamic class(es) ignored"));
    } else {
        assert_eq!(text.matches("warning: dynamic class").count(), 256);
    }
}
