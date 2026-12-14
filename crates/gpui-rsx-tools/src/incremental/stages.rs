use super::{common_edges, reuse_boundaries};
use crate::{analyze_body, analyze_rust_document, release_span_memory};
use criterion::Criterion;
use gpui_rsx_core::ClassMode;
use std::{hint::black_box, time::Duration};

#[test]
#[ignore = "run with cargo test --release -p gpui-rsx-tools --lib edit_stages -- --ignored --nocapture"]
fn edit_stages() {
    let mut criterion = Criterion::default()
        .sample_size(30)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(2));
    let original = (0..5000)
        .map(|index| {
            if index % 100 == 0 {
                format!("fn view_{index}(){{rsx!{{<div class=\"flex gap-4 bg-blue-500\"/>}};}}\n")
            } else {
                format!("// ordinary Rust source line {index}\n")
            }
        })
        .collect::<String>();
    let previous = analyze_rust_document(&original, ClassMode::PERMISSIVE);
    release_span_memory();
    for (name, index) in [("head", 0), ("middle", 25), ("tail", 49)] {
        let mut edited = original.clone();
        let start = original.match_indices("gap-4").nth(index).unwrap().0;
        edited.replace_range(start..start + 5, "gap-8");
        let (prefix, suffix) = common_edges(&edited, &original);
        let mut group = criterion.benchmark_group(format!("stages/{name}"));
        group.bench_function("edges", |bencher| {
            bencher.iter(|| common_edges(black_box(&edited), black_box(&original)));
        });
        group.bench_function("boundaries", |bencher| {
            bencher.iter(|| {
                let calls = reuse_boundaries(&edited, &original, &previous, prefix, suffix);
                black_box(calls.unwrap());
                release_span_memory();
            });
        });
        let call = &previous.calls[index];
        let body = &edited[call.start..call.end];
        group.bench_function("diagnostics", |bencher| {
            bencher.iter(|| {
                black_box(analyze_body(black_box(body), ClassMode::PERMISSIVE));
                release_span_memory();
            });
        });
    }
}
