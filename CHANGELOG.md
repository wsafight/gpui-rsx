# Changelog

English | [简体中文](./CHANGELOG_CN.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.18.0] - 2026-12-22

- **Responsive Layout Verification:** Added native GPUI window tests (`demo/tests/responsive_layout.rs`) verifying compact/wide breakpoint switches across continuous window resizes while preserving input focus, Unicode text, scroll position, and list selection.
- **Keyboard & Focus Verification:** Added native GPUI tests (`demo/tests/keyboard_focus.rs`) covering tab order (`focus_next` / `focus_prev`), Enter/Space keyboard activation, and assistive-technology metadata (`role`, `ariaLabel`, `ariaSelected`), explicitly contrasting plain `<button>` tags with accessible interactive controls.
- **Runtime Inspector:** Added `gpui_rsx_tools::runtime_inspect`, `cargo rsx inspect --runtime PATH [--json]`, and native element snapshot capture (`demo/tests/runtime_inspector.rs`) to correlate live window bounds, state, and computed styles with static RSX source definitions while keeping `runtime-observed` and `static-inferred` provenance explicit.
- **State-Preserving Hot Reload & Fallback:** Added `gpui_rsx_tools::hot_reload::check_state_compatibility`, `cargo rsx dev --baseline BEFORE AFTER [--json]`, and native state-retention tests (`demo/tests/hot_reload_state.rs`) verifying that style/layout patches preserve input, focus, selection, and scroll state while incompatible state schema changes emit explicit reasons and fall back to a clean restart.
- **CLI Performance:** Added a process-local `cargo metadata` cache (`metadata_cache`) reusing full metadata for `--no-deps` queries, and switched `fmt --write` / `migrate --write` to sibling temp-file staging (`StagedBatch`) with fingerprint verification to lower peak memory on large workspaces.

## [0.17.0] - 2026-12-22

- **Native Component Workbench:** Added `cargo rsx stories` (with `--check`, `--theme`, `--state`, `--width`, and `--json`) and a native GPUI `stories` workbench binary in `demo/src/bin/stories.rs` to inspect components across light/dark themes, width presets, and default/loading/disabled/error states.
- **Visual Regression:** Added zero-dependency pixel comparison and PNG diff generation (`gpui_rsx_tools::visual`) plus `cargo rsx visual compare` and `cargo rsx visual approve` to manage baselines and `.spec.json` metadata under fixed platform, font, scale, and window specs.
- **Workspace Refactoring:** Added `gpui_rsx_tools::refactor`, `cargo rsx refactor` (`references`, `rename-component`, `rename-prop`, `rename-token`), and LSP `textDocument/references`, `textDocument/rename`, and auto-import code actions. Preserves aliases, updates re-exports and `rsx.toml`, and aborts safely on ambiguous symbols.
- **Performance Comparison & CI Budgets:** Added `demo/src/bin/perf_compare.rs` comparing handwritten GPUI and RSX on identical data and layout, and extended `cargo rsx perf --check [--baseline PATH]` with static `PerfBudget` and baseline regression checks.

## [0.16.0] - 2026-12-22

- **Breaking:** The macro, CLI and language server report `rsx/conflicting-attribute` instead of silently discarding expressions. Remove duplicate single-value attributes, choose one constructor alias (e.g. `src` or `source`), and use `base` without native constructor inputs. Repeated `whenClass` remains valid.
- **Incremental & Performance:** Cache macro discovery bindings and per-macro relative analysis for incremental LSP edits, add a diagnostics-only lint path with streaming text and batched JSON output, cache sorted theme completions, support `textDocument/semanticTokens/full/delta`, cache unchanged themes with on-demand expansion in the Playground WASM worker, and reduce allocations while recording `first_frame_ms` in `incident_console`.
- **Cross-File Components & Static Tooling:** Add a lightweight workspace `ComponentIndex` for cross-file prop diagnostics, hover, and go-to-definition; add static RSX inspection (`cargo rsx inspect` and LSP tag hover) and static project performance reports (`cargo rsx perf`).
- **Diff, Safe Fixes, Theme Analysis & A11y:** Add unified diff previews (`cargo rsx fmt --diff`, `migrate --diff`), safe automatic lint fixes (`cargo rsx lint --fix` / `--dry-run`), theme reference/unused/audit commands with LSP hover and go-to-definition into `rsx.toml`, and opt-in static accessibility checks (`cargo rsx lint --a11y`).
- `cargo rsx migrate` preserves numeric theme keys and emits explicit pixels when a converted value would collide with a token. Library callers can use `format::migrate_rust_with_mode`. `leading-*` now prefers `[line-height]` over `[spacing]` when both define the same key.
- Formatting, linting and migration recognize absolute macro paths after `return` and skip `stringify!` examples. JSX string expressions such as `className={"p-4"}` follow the same conversion as quoted attributes.
- The demo and integration fixtures use GPUI Kit and Component 1.1.0 with official GPUI 0.3.0. The legacy 0.2.2 regression test remains. Updated Rust and Bun lockfiles address `heapless`, `parse5` and `semver` advisories.

## [0.15.0] - 2026-12-15

- The demo and hot-reload fixture use Kit/Component 1.0.0 and official GPUI 0.3.0. Use `#[derive(gpui::IntoElement)]` when glob imports conflict. The separate GPUI 0.2.2 regression target remains.
- `gpui_rsx_core::analyze_semantics` and `queries` expose element, ID, runtime, style and diagnostic information without requiring a full expansion. Repeated static classes reuse clean results only within their macro invocation.
- The language server batches versioned changes, flushes on save and cancels queued work on close. CLI and editor positions use the same line index. Debug builds report at most 256 distinct unknown names of up to 256 bytes per site.
- `fmt --write` and `migrate --write` now reject malformed RSX, links, read-only files and detected concurrent edits. Replacements are atomic per file, not per workspace. A failure lists completed and pending paths.
- Optional conversion moves to SWC common 28, AST/visit 31 and parser 48. The public AST stays on syn 2. See the [migration guide](docs/src/content/docs/guides/migration.md) for rollback steps.

## [0.14.1] - 2026-12-14

### Fixed

- `cargo rsx migrate` preserves the pixel size of negative spacing, including variants such as `hover:-ml-4`.
- Chained methods and IDs now apply to the entire `base={...}` expression, including dereferences and binary operations.
- The missing loop key quick fix preserves component constructor arguments and comments.
- Native tag constructor arguments now produce `rsx/unsupported-native-constructor-args` in tooling as well as a compile error.
- `hoverClass`, `focusClass` and `activeClass` reject nested variants and element-only group classes before generating invalid style calls.

### Added

- The macro and tools warn about literal keys reused for automatic IDs inside loops (`rsx/constant-loop-key`). Use a stable per-item key. Explicit IDs and ignored keys are unaffected.

### Dependencies

- The workspace lockfile uses `serde` / `serde_core` / `serde_derive` 1.0.230 and `pin-project-lite` 0.2.19 to avoid yanked releases in locked CLI installs. The docs build pins `css-what` 8.1.0 to address three dependency advisories.

## [0.14.0] - 2026-12-08

### Breaking Changes

- `GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` advance to `gpui-pre@0.3.16` / `gpui-component@0.13.0`. The RSX macro syntax and generated code are unchanged.

### Changed

- Upgrade the primary generated API target, demo, and standalone fixtures to GPUI Kit 0.13.0, `gpui-component` 0.13.0, and `gpui-pre` 0.3.16. All five RSX-facing traits (`Styled`, `InteractiveElement`, `StatefulInteractiveElement`, `ParentElement`, `FluentBuilder`) are unchanged between `gpui-pre` 0.3.12 and 0.3.16, so generated method tables carry only the new revision pins.
- Migrating an application to Kit 0.13.0: Kit's `gpui::open_window` is now asynchronous and returns `Task<Result<(AnyWindowHandle, Entity<V>)>>`. Await it inside `cx.spawn` to handle the error, or call `.detach_and_log_err(cx)` when a logged failure is enough. Tests should call `cx.run_until_parked()` before polling it to completion. Demo applications now print the error and quit when their window fails to open.
- Document the Rust 1.100+ requirement of GPUI Kit 0.13.0 on the compatibility pages and add a troubleshooting entry for the `E0658` `trim_prefix_suffix` error, since `gpui-pre` declares no `rust-version`.
- The demo toolchain pin moves to Rust 1.100.1 because `gpui-pre` 0.3.16 uses `str::trim_prefix`/`trim_suffix` (stable since Rust 1.100). The macro/core MSRV (Rust 1.88) and tooling MSRV (Rust 1.98) are unchanged.

### Security

- Update `serde_json` to 1.0.157 in the workspace, demo and Zed extension lockfiles (RUSTSEC-2026-0649, RUSTSEC-2026-0650). This applies to `cargo install cargo-rsx --locked`.
- Update the VS Code extension's `minimatch` override to 11.0.10 (GHSA-cf2h-pxjq-68xw, GHSA-c859-jr93-m5j4, GHSA-hqmv-qgp3-jx75, GHSA-3924-r96c-gp9w).

## [0.13.0] - 2026-11-21

### Breaking Changes

- `gpui_rsx_core::syntax::RsxElement` adds `pub args: Option<Vec<syn::Expr>>` to represent parenthesized constructor arguments (`<Tag(a, b)>`), and `GPUI_SOURCE_REV` / `GPUI_COMPONENT_REV` advance to `gpui-pre@0.3.12` / `gpui-component@0.10.0`. Downstream AST callers constructing `RsxElement` literals should add `args: None` (or `..` when destructuring).
- Generated runtime dynamic `class` helpers now mutate a `gpui::StyleRefinement` and call `.refine_style(&__rsx_style)` instead of rebuilding elements through boxed closures. Custom types using runtime `class={expr}` must implement `gpui::Styled`.

### Added

- Parenthesized constructor shorthand `<Tag(args...)>`: uppercase type paths expand `<Button("save") ... />` to `Button::new("save")` and `<Tab() ... />` to `Tab::new()`, while lowercase paths call `helper(args...)`. Conflicting combinations with `base={...}` or native HTML/SVG tags fail with targeted diagnostics.
- First-class `<uniform_list count={...} render={...} />` support with automatic or explicit element IDs, loop-key diagnostics, and `yFlipped` / `sizingBehavior` / `horizontal` attributes.
- SVG animation attributes: `animation` (`.with_animation(...)`) and `timedTransformation` (`.with_timed_transformation(...)`).
- Compile-time `clsx`-style conditional class arrays (`class={["flex", active.then_some("bg-blue-500"), disabled && "opacity-50", (selected, "border-1"), if open { "p-4" }]}`).
- `#[component]` enhancements:
  - `#[track_caller]` on generated constructors, builders, and `RenderOnce` implementations for caller-accurate GPUI auto-IDs and panic traces.
  - `#[children]` support for `Option<AnyElement>` (single-child without `Vec` heap allocation).
  - `#[style] style: StyleRefinement` to implement `gpui::Styled` on generated builders, forwarding static and dynamic `class` attributes.
  - `#[slot]` for optional single (`Option<AnyElement>`) and multi (`Vec<AnyElement>`) named slots via props or `<div slot="header">` children.
- `cargo rsx dev` subcommand in `cargo-rsx` to run hot-reload preflight checks, auto-detect `hotreload` / `hot-reload` features, inspect invocations via `--check [--json]`, and launch `dx serve --hot-patch`.
- Static `rsx.toml` theme token support (`[colors]` hex, `[radius]`, `[spacing]`, `[text-size]`, `[line-height]`, `[opacity]`) in generated runtime dynamic class helpers.

### Performance

- Replace per-macro-call `fs::canonicalize` syscalls in `rsx.toml` discovery with a two-tier raw-directory → canonical-path cache validated by `mtime`.
- Eliminate `Box<dyn FnMut(T) -> T>` heap allocations and repeated element moves in runtime dynamic `class` matching via length-prefixed `StyleRefinement` mutation.

### Changed

- Upgrade the primary generated API target, demo, and standalone fixtures to GPUI Kit 0.10.0, `gpui-component` 0.10.0, and `gpui-pre` 0.3.12.
- Refine README, Getting Started, Syntax Reference, Best Practices, and Migration documentation in English and Chinese for clearer structure and scannability.

## [0.12.1] - 2026-11-08

### Fixed

- Keep `class` and `visible` expressions in the outer function's control flow, preserving
  `?`, `return` and `.await`, single/source-ordered evaluation and lazy conditional branches.
  The documented `onUnknownClass` exception still evaluates immediately before its dynamic
  `class`; generated identifiers now retain macro hygiene.
- Avoid component builder typestate generic and internal state-field collisions with user
  type/const generics and props, including names that normalize to the same PascalCase form.
- Recognize RSX macros only through canonical imports or exact `gpui_rsx` paths. Foreign
  imports and qualified calls remain untouched, and binding-sensitive edits force full
  incremental scans instead of reusing incorrect macro boundaries.
- Release preview watch span memory through RAII after successful renders, parse failures
  and cache-hit early returns.
- Accept finite decimal opacity percentages from 0 through 100 in both static and dynamic
  classes, consistently rejecting negative, out-of-range, NaN and infinite values.
- Synchronize architecture, attribute, class, children and macro documentation with the
  current code generation and static/dynamic behavior.
- Install pinned CI tools from npm or locked crates.io packages with cached version checks,
  avoiding GitHub release-asset downloads.

## [0.12.0] - 2026-11-08

### Breaking Changes

- Rust callers constructing tools `Diagnostic` values must supply the new `code`
  field (`None` for uncategorized diagnostics). Existing JSON remains readable.
  This source-level change requires a new minor version rather than 0.11.1.

### Added

- Native Kit input/focus/Unicode regression coverage, 1k/10k/100k console datasets,
  and an opt-in real-window profiler with frame histograms and bounded-row checks.
- Tooling recognizes direct GPUI-RSX macro aliases and keeps balanced macros usable
  in incomplete Rust, with localized `rsx/rust-syntax` diagnostics.
- Structured core semantic diagnostics and optional diagnostic codes shared by CLI,
  LSP and WASM. Missing-loop-key fixes no longer depend on English error text.
- `doctor --hot-reload --features FEATURES`, a Kit 0.9.0 hot-patch fixture and an
  isolated native probe with revision, process and state observations.
- Persistent bilingual docs/Playground browser tests, console click-through tests,
  a compiled README starter and isolated Cargo build measurements.

### Fixed

- Respect textual `macro_rules!` shadowing of RSX names and import aliases, so lint,
  formatting and spacing migration leave custom macro calls untouched.
- Decode split UTF-8 output correctly in native profiling and hot-reload probes.
  Only accept complete render log lines when verifying hot patches.

### Changed

- Upgrade the primary generated API target, demo and renamed-dependency fixture to
  GPUI Kit 0.9.0 / GPUI Pre 0.3.11. Regenerate contracts and compatibility documentation.
- Virtualize the incident queue, cache filtered/sorted snapshots and replace
  per-row linear ID searches with direct record indices.
- Select PR checks by changed paths, reuse one Playground WASM artifact for docs,
  and gate editor-analysis benchmarks alongside expansion benchmarks. Main,
  scheduled and manual runs retain the full checks.

## [0.11.0] - 2026-11-05

### Added

- Support negative Tailwind spacing and sizing classes (`-m-4`, `-mt-1.5`, `-ml-[13px]`,
  `-w-1/2`, `-m-px`, `hover:-mt-2`) in static literals and dynamic class expressions.
  Negative classes expand to negated lengths (`.m(px(-4.0))`) or GPUI's `*_neg_*` preset
  methods, matching the families for which GPUI itself ships negated presets. Percentages,
  fractions, Tailwind scale and the dynamic runtime matcher all respect the sign.
- Warn when a static class resolves to a negative size: width, height, size and maximum
  sizes are clamped to 0 by GPUI's layout, and negative minimum sizes are ignored.
  This includes `w-[-4px]`; zero and positive results such as `-w-[-4px]` do not warn.
  Strict mode does not promote the warning to an error. The warning also
  appears in `cargo rsx lint` and the language server. `demo/tests/negative_layout.rs`
  checks every negatable family against GPUI's real layout engine.
- Project-level `[options] gpui-path` configures generated GPUI references across markup,
  components, IDs, listener/update helpers and the default shared runtime. A real Kit
  fixture verifies a renamed dependency without a `gpui` alias.
- Add `rsx_update!(view, cx, update)` to run a synchronous update closure and call
  `cx.notify()` after normal return, preserving the result and supporting `FnOnce` captures.
- A development build/restart prototype with failure recovery and render-marker timing;
  it restarts the application and does not preserve state or patch code in process.
- Optional `rsx_listener!(cx, handler)` and `rsx_listener!(cx, notify, handler)`
  preserve GPUI's view callback signature with explicit notification responsibility.
  Real backend tests cover click/mouse events, move captures and early returns.

### Fixed

- Development reload detects readiness in large output chunks and skips outdated
  launches when source changes while the previous application is stopping.
- Report independent semantic failures in sibling RSX nodes together, and keep
  separate source ranges and LSP quick fixes for repeated errors such as missing loop keys.

### Changed

- Index incremental analysis results by their owning macro instead of rescanning every
  previous result for each unchanged body. Reuse class diagnostics, classifications and
  colors within a body without retaining token streams across requests.
- Deduplicate overlapping development watch roots and skip unrelated files before `stat`;
  reduce intermediate allocations when escaping preview HTML.
- Skip config-path canonicalization when `rsx.toml` is absent, while retaining content-based
  invalidation for config edits, deletion and recreation.
- Unknown negative classes now report a specific reason instead of suggesting the
  sign-flipped positive class (`-mx-auto` explains that `auto` cannot be negative
  rather than recommending `mx-auto`).
- JSX/TSX conversion rescales negative spacing to keep sizes (`-mt-4` → `-mt-16`)
  instead of dropping the class as unsupported.
- Clarify HTML tag aliases, spacing scales, dynamic class limits, preview boundaries,
  explicit loop IDs, component construction and the scope of GPUI compatibility checks.
- Verify renamed GPUI dependencies through a separate Kit fixture; add headless
  regressions for explicit IDs after list reordering and focus-driven layout changes.
- Run shared identity and state-update regression tests against official GPUI 0.2.2.
- Add isolated VS Code extension-host tests alongside rust-analyzer, checking both
  language services and opt-in formatting across server restarts.

## [0.10.2] - 2026-10-31

### Fixed

- Expand `InteractiveText` click tuples through both `onClick` and `on_click` into
  `.on_click(ranges, listener)`, while preserving ordinary single-listener Div events.
  Regression tests compile the reported example against the real GPUI Kit backend.
- Keep fuzz and test fixture lockfile versions in sync with `cargo xtask bump`.
- Clone `ClassMode` before repeated analysis calls so the standalone fuzz target compiles.
- Build the playground with macOS Bash 3.2 when wasm-pack needs to install the
  matching wasm-bindgen CLI.

### Changed

- Update the documentation stack to Astro 7.4.4, Starlight 0.42.8 and sharp 0.35.5.
  Keep TypeScript 6 while the Astro checker requires it.
- Update the VS Code extension to language client 11, vsce 4.1, esbuild 0.28 and
  TypeScript 7, with explicit Node module resolution and types. Keep VS Code 1.96
  support and patch client glob validation for the fixed minimatch API.
- Update the converter's matching SWC packages and wasm-bindgen 0.2.130, including
  the playground CLI version check. Preserve the public syn 2 AST and Rust 1.88 MSRV.

### Security

- Refresh documentation, editor and demo transitive dependencies, including the
  demo's XML, HTTP, QUIC, TLS and crossbeam fixes, while retaining GPUI Kit 0.8.1.
- Audit all four active Rust lockfiles and both Bun lockfiles in CI.

## [0.10.1] - 2026-10-31

### Added

- Opt-in `rsx_fragment!` always returns `Vec<gpui::AnyElement>` for mixed root types,
  with formatting, macro discovery and expansion hover support. Ordinary `rsx!`
  fragments retain their existing concrete element types.
- A macOS regression fixture and CI compile check against published GPUI 0.2.2,
  sharing tests for keys, component defaults and fragments with the Kit demo.

### Fixed

- Dynamic `Display` keys convert formatted strings to GPUI's `SharedString`, so
  `String`, borrowed strings and `SharedString` compile with GPUI 0.2.2. Concrete
  integer keys keep their named-integer fast path and keys are still borrowed once.
- Unsuffixed numeric component defaults infer the declared primitive field type,
  including arithmetic and bitwise expressions. String, callback, suffixed numeric
  and other `Into` defaults retain their conversions.
- The quick comparison explicitly uses `rsx_tw!` for 16px spacing and documents
  the default pixel scale instead of claiming identical compiled output.

## [0.10.0] - 2026-10-29

### Added

- Interactive `demo` syntax gallery and real-GPUI tests for elements, components,
  callbacks, conditional styles, fragments, nested loops, IDs, themes and special tags.
  Headless tests dispatch input and check layout; compile-fail doctests cover rejected syntax.
- Optional `rsx_runtime!()` and `[options] dynamic-runtime = "rsx_runtime"` share
  non-generic dynamic class helpers across a crate, including its tests, examples and
  binaries. GPUI aliases and both spacing scales are supported; lint and LSP suggest
  the option for unconfigured dynamic classes. A local 50-call-site stub comparison
  reduced release compilation from 12.84 s to 0.89 s; see the performance guide.
- `#[component]` supports synchronous functions, sharing struct components' compile-time
  required-prop checks, defaults, boolean flags and children builders. Explicit `#[context]`
  parameters receive `&mut Window` / `&mut App` during GPUI rendering.
- Nested `<>...</>` fragments work inside elements, component children, root fragments and
  loops without adding wrapper elements or runtime fragment vectors. Formatting preserves
  the groups; diagnostics, class ranges, spacing migration and preview traverse them.
- These capabilities were inspired by [#8](https://github.com/wsafight/gpui-rsx/pull/8)
  from [@ppmpreetham](https://github.com/ppmpreetham), adapted to the current architecture.

- Component props accept closures for boxed/shared callbacks, inner values for `Option<T>`,
  and type/const generics with inference and explicit constructors. Function props satisfy
  GPUI's `'static` requirements. `#[prop(callback)]` treats `Box`/`Rc` of a trait alias
  (`trait OnPress: Fn(..) {}`) as a callback so long handler types keep closure inference.
- Common Tailwind values: `bg-red-500/50`, `rounded-[4px]`, `text-[14px]` and `leading-6`,
  including runtime classes. CSS-only utilities explain the corresponding GPUI limitation.
- LSP tag, method and local component prop completion, plus quick fixes for quoted text,
  mismatched tags, missing props and loop keys. Configuration watches register with clients
  that support dynamic file watching, including VS Code and Zed.
- Every CLI command has help; stdin lint accepts bare bodies, and `--min-severity` / `--quiet`
  filter diagnostics without changing exit status. `convert --tailwind` emits `rsx_tw!`;
  conversion preserves simple identifiers/member access and keeps review notes for JS behavior.
- Playground themes are parsed as in-memory `rsx.toml`, included in share links and cached
  requests, with configuration diagnostics and static token preview. Rust expressions never run.

### Fixed

- Reduce expansion overhead by emitting integer-key implementations through a local macro
  and sharing dynamic length parsing across prefixes, retaining units and overflow checks.
- CLI spacing detection reports Cargo metadata failures before expansion or migration
  instead of assuming px. Failed resolutions can be retried; explicit scale settings
  still work without dependency resolution.
- Mixed root fragments and nested loop bodies consume loops/spreads in source order,
  allowing siblings to share mutable state without overlapping iterator borrows.
  Generated collection bindings do not shadow caller variables.
- `cargo rsx doctor` follows the selected Kit backend, ignores inactive test-support
  dependencies and still rejects multiple active engines or inconsistent backend features.
- CLI spacing detection reads Cargo's resolved features even when only a sibling
  workspace member enables `tailwind-scale`, so expansion matches the workspace build
  and migration refuses a second conversion. Explicit `expand - --manifest-path ...`
  reads the selected package's theme and spacing just like implicit stdin.
- Static grid and line-clamp integer classes use GPUI's typed setters and reject overflow.
  Dynamic lengths reject overflow after scaling or division, and shadowed `format!` macros
  fall back to their actual output instead of invalid static edges or out-of-bounds slicing.
- Nested RSX loops can borrow outer bindings and caller state. Nested iterators are collected
  once per outer iteration before returning from the closure; ordinary node loops keep their
  allocation-free map/array paths.
- GPUI dependency validation accepts inactive Fast test-support metadata while still rejecting
  an enabled Fast backend or mismatched GPUI types.
- Auto IDs on component tags and `base` expressions only wrap GPUI rendering elements.
  gpui-component `Button` and `#[component]` builders with `on_click` / `on_hover` props
  retain their own setters, while path functions returning native elements keep auto IDs.
- Callback defaults such as `#[prop(default = Box::new(|_, _, _| {}))]` infer their
  arguments and coerce to the declared boxed/shared callback type, including trait aliases.
- Dynamic colors reject repeated opacity modifiers (`bg-red-500/50/50`), matching static
  validation instead of silently applying the last modifier.
- Root fragments containing a `for` loop or `{...spread}` expand to a `Vec<AnyElement>`
  instead of a `vec!` holding iterators, which did not compile with mixed children.
- `#[deprecated]` components warn where they are used instead of inside their own
  generated code; generated builders use fully qualified `gpui` paths and accept raw
  identifiers such as `r#Card`.
- Lint, migration and the language server analyze `rsx!` calls nested inside another macro's
  body, using each nested macro's own mode.
- Tools honor the `tailwind-scale` feature of `gpui-rsx`, in the macro's priority order, so
  `migrate` refuses a second run and hovers show the compiled lengths.
- Code actions only cover the requested range; formatting answers unchanged or unparsable
  files with no edits instead of an error.
- LSP completion and hover keep valid UTF-8 ranges when class strings contain Unicode
  whitespace, preventing a language server crash.
- `preview` accepts a directory, and `--watch` refreshes after `rsx.toml` edits.
- Pass-through warnings for unknown classes inside a variant (`focus:ring-2`) show the generated
  call `.focus(|style| style.ring_2())` instead of an invalid method or flag attribute.
- Commands reject options they do not use, `lint` checks explicitly named files of any
  extension, and `doctor` prints plain text values.

- Concrete dynamic integer keys up to 64 bits use GPUI named integer IDs without a formatted
  string; other Display keys retain the borrowed, single-evaluation formatting fallback.
- Format class templates compile complete static edge tokens while evaluating the original
  format expression once and preserving style order. Interior tokens remain dynamic.
- LSP edits confined to a balanced macro scan only that body, consecutive queued changes are
  coalesced, and class classifications/colors are reused for semantic-token and color requests.
  A local 5000-line fixture measured 1.12ms full analysis vs 0.15ms for one edit.
- Runtime common-class matching dispatches by first byte; measured tradeoffs and reproducible
  benchmark commands are recorded in the performance guide.

### Changed

- Breaking class behavior: permissive static `z-*`, `space-x-*`, `space-y-*`, `divide-*`,
  `transition*`, `duration-*`, `ease-*`, `delay-*` and `animate-*` classes warn and are
  ignored instead of being passed through to extension methods. Strict mode rejects them.
  Call custom implementations with explicit attributes (`z_10`, `transition`) or `base={...}`.
- Conversion keeps `{items}` / `{item.title}` without a manual-conversion diagnostic.
  Review Rust types and ownership; collection children may need `{...items}` or `{for ...}`.
- The language server caches line offsets per document, keeps one analysis per document
  instead of cloning it on every edit, and its code is split into protocol, document and
  feature modules. `gpui-rsx-core`'s theme and component code are split into directory modules.
- `cargo xtask line-limit` (run by CI and `scripts/check.sh`) keeps hand-written Rust files
  under 600 non-blank, non-test lines.
- The VS Code extension derives its install version from itself, finds `~/.cargo/bin`
  when launched from the GUI, reports the real startup error, warns on version mismatches,
  restarts on setting changes and watches `Cargo.toml`.
- VS Code accepts server patch releases with the same major.minor version, and its
  install command selects the newest compatible patch instead of pinning an older one.
- Breaking API: `Rc<dyn Fn...>` component props take `impl Fn... + 'static`, like
  `Box<dyn Fn...>` props and GPUI's event setters, so closure arguments and lifetimes are
  inferred (`on_press={|_, _, _| ...}`). Existing `Rc` values must be forwarded:
  `on_press={{ let f = f.clone(); move |e, w, cx| f(e, w, cx) }}`.
- Breaking API: `gpui-rsx-tools` `Diagnostic::severity` is a `#[non_exhaustive]`
  `DiagnosticSeverity` enum that serializes to the same strings, and whole-file analysis
  includes nested macros (`macro_calls` stays top-level; see `nested_macro_calls` and
  `call_at`). `report_body` (`#[non_exhaustive]` `BodyReport`) returns diagnostics, expansion
  and preview from one parse; it and `expand_summary` omit the dynamic class helper. See the
  0.9 to 0.10 migration guide.
- Tool analysis, hovers and the playground skip the dynamic class helper: whole-file analysis
  of 80 dynamic-class macros drops from about 67 ms to 2 ms. `lint` resolves Cargo features
  once per workspace instead of once per member.
- `cargo xtask bump <version>` sets the release version in manifests, lockfiles, editor
  packages and install snippets; CI runs `cargo xtask bump --check`.
- `gpui-rsx-tools` no longer pins `serde` to an exact version.
- The language server advertises RSX formatting only when `initializationOptions.formatting`
  is `true` (VS Code: `gpuiRsx.format.enable`), so editors keep rustfmt as the Rust formatter.

## [0.9.0] - 2026-10-28

### Changed

- Theme loading now shares owned `Arc<Theme>` values instead of leaking one static theme for
  every configuration revision. The cache uses canonical paths, content fingerprints and a
  64-entry LRU bound; configuration read errors are reported.
- Breaking API: `ClassMode`, `Theme` and `MacroOptions` use private fields with builders and
  getters. `ClassMode` is `Clone` instead of `Copy`. Syntax, class outcome, severity and token
  enums are non-exhaustive; integrations can use the crate-root facade and `syntax` module.
- Theme tokens now support `[text-size]`, `[line-height]`, `[opacity]` and `[shadow]`.
  In-memory themes can be validated; duplicate keys and ambiguous class names are rejected.
  `cargo rsx theme check/list/explain` provides text and JSON inspection, including state variants.
- LSP incremental UTF-16 edits preserve document versions and reuse unchanged macro-body
  analysis. Semantic tokens distinguish utilities, theme tokens and invalid classes. Theme
  configuration failures remain visible as diagnostics, and static theme colors have swatches.
- Shared style operations drive class code generation and static preview. Preview now includes
  static theme tokens and `styled` defaults while keeping runtime expressions opaque.
- Breaking feature default: `gpui-rsx-tools` disables SWC conversion by default; use
  `features = ["convert"]` to enable it. CLI and WASM retain conversion explicitly, and CI
  tests tooling with and without the feature.
- Dynamic class attributes share one helper per macro invocation, preserving each expression
  and unknown-class callback. Local expansion benchmarks reduced a four-attribute example
  from about 1.99 ms to 0.495 ms. Reusing 79 of 80 macro bodies reduced analysis from about
  1.00 ms to 223 µs. These measurements do not establish whole-project cold build gains.
- Migration notes and benchmark commands are in the bilingual docs.

## [0.8.3] - 2026-10-27

### Fixed

- The LSP preserves rooted file URI paths on Windows, removes the extra slash only for
  drive-letter paths after percent decoding, and rejects truncated percent escapes.
- Static preview refreshes after same-size edits with unchanged filesystem timestamps,
  while reusing rendered output for unchanged source.

### Changed

- Expansion benchmarks reset span memory between invocations and use the same harness for
  both revisions. Performance CI isolates each run's reports and confirms an over-budget
  result with a fresh baseline and candidate measurement before failing the 10% gate.
- SWC-based JSX/TSX conversion is now behind the opt-in-capable `convert` feature while
  remaining enabled by default for compatibility; the CLI and WASM playground enable it
  explicitly.
- Preview content responses avoid copying the cached rendered fragment, and macro discovery
  no longer allocates temporary strings for every token.
- CI cancels superseded branch runs, isolates build caches by job and Rust channel, and checks
  the Rust 1.98 MSRV for the CLI tooling separately from the Rust 1.88 macro MSRV.

## [0.8.2] - 2026-10-25

### Fixed

- `rsx!` no longer panics on raw-identifier attributes with capitals (`r#myAttr`), on lengths
  that overflow `f32` after scaling (`w-1e38` under `rsx_tw!`), or on raw-identifier props in
  `#[component]` (`r#type`); props whose names collide after PascalCase get distinct generics.
- A nested `for` or a `{...spread}` directly inside a `for` body is now flattened instead of
  producing an iterator of iterators.
- The LSP and wasm playground release proc-macro2 span memory after each request, so memory no
  longer grows on every edit; a malformed LSP message returns `-32700` instead of stopping the
  server, and requests before `initialize`/after `shutdown` get the spec's error codes.
- `cargo rsx fmt` copies Rust expressions verbatim instead of re-spacing every token, keeps
  literal attributes unbraced, preserves CRLF, skips macros it cannot parse or that contain
  multi-line string literals, and only writes files once every file has formatted.
- `cargo rsx fmt`/`lint` accept `-` for stdin; `lint` reports character (not byte) columns.
- `cargo rsx convert` rescales Tailwind numeric classes to px (`p-4` → `p-16`) and drops
  attribute or tag names that are not Rust identifiers (`aria-label`, `type`) with a note.
- Theme tokens complete and suggest for every length prefix (`pt-`, `min-w-`, ...), `rsx.toml`
  comments after escaped quotes parse correctly, and `#+12345` is no longer accepted as a color.
- The preview server keeps running after a failed connection.

### Changed

- Editor color swatches and the static preview share the macro's color parser.
- The for-loop missing-key error now also names stateful classes as a cause.

## [0.8.1] - 2026-10-22

### Changed

- Cached parsed RSX document state in the LSP, including macro ranges, class literal ranges,
  diagnostics and mode resolution, so completion, hover, colors and code actions reuse one parse.
- Cached dynamic class helper source process-wide per spacing scale and switched unknown-class
  reporting to `HashSet` deduplication.
- Avoided re-rendering unchanged files during `cargo-rsx preview --watch`.
- Added a bounded Playground worker cache and stale-result guard for repeated or superseded edits.
- VS Code now starts the server only for workspaces that look like GPUI-RSX projects and provides
  commands to install or restart `cargo-rsx`.

### Fixed

- Updated all installation examples and compatibility snippets to `gpui-rsx`/`cargo-rsx` 0.8.1.
- Added CI validation that rejects stale `gpui-rsx` 0.x dependency examples in documentation.

## [0.8.0] - 2026-10-21

### Added

- A reusable `gpui-rsx-core` parser/code generator, generated GPUI method tables, five
  live API snapshots, expansion snapshots, fuzz target and Criterion regression gate.
- Tailwind spacing scale, static state variants, component props builders, theme tokens,
  and compile-time diagnostics for every unknown static class, including extension hints.
- `cargo-rsx`: project dependency doctor, workspace lint (text/JSON), RSX formatting,
  spacing migration, SWC-based JSX/TSX conversion, static preview with live refresh,
  and a stdio language server with completion, hover, quick fixes and color previews.
- A local WASM Playground with expansion, diagnostics, sharing, conversion and preview;
  installable VS Code and Zed extension packages.
- Generated syntax specification/prompt and bilingual compatibility matrices.

### Changed

- Demo now uses GPUI Kit 0.8.0 with its pinned gpui-pre 0.3.9 backend. The macro crate
  keeps Rust 1.88 and has no GPUI runtime dependency. CLI tools require Rust 1.98.
- Compatibility automation follows published Kit releases, verifies Linux/macOS before
  opening repair PRs, and consolidates historical bot issues into one tracker.

### Notes

- JSX conversion and browser preview require native application review for behavior.
  Formatting preserves commented macro bodies unchanged. Migration is explicit and runs
  once before enabling Tailwind scale. Extension marketplace review is separate from
  the downloadable packages. Model-generation success rate and repair latency require
  continued measurement; this release does not claim those outcome targets are proven.
- The VS Code VSIX and Zed extension archive are attached to the [v0.8.0 GitHub Release].
  Marketplace publication remains subject to publisher authentication and registry review.


## [0.7.0] - 2026-08-25

### Added

- Added a complete project dashboard demo with keyed filtering, selection state, conditional
  classes, dynamic progress, density controls, and item mutations.

### Changed

- Raised the proc-macro crate MSRV from Rust 1.85 to Rust 1.88 and updated its CI lane.
- Cached the complete dynamic class helper per mode so each macro expansion parses one token stream
  instead of parsing the common, color, and numeric sections separately.
- Upgraded the documentation stack to Astro 7 and migrated installs, scripts, and CI from pnpm to
  Bun 1.4 with a frozen Bun lockfile.
- Reduced repeated benchmark and test mock implementations with shared generation macros and added
  focused parser/codegen unit coverage.

### Fixed

- Prevented class benchmark setup from being constant-folded and added direct fast-path versus
  numeric-fallback dynamic spacing measurements.
- Made every demo report window creation failures instead of silently discarding them.

## [0.6.0] - 2026-06-12

### Added

- Added a pinned `demo/` crate that checks GPUI from the Zed git repository together with
  `gpui-component`, covering hello, counter, palette, task list, API-surface, and component
  integration examples.
- Added CI coverage for the demo crate with
  `cargo check --manifest-path demo/Cargo.toml --bins --locked`.
- Added GPUI compatibility workflow coverage against the demo manifest so future Zed GPUI changes
  are checked against the real GPUI API surface.
- Added static expansion for `class={match ...}` expressions whose arms all return class string
  literals.
- Added stricter static opacity validation and UI coverage for invalid `opacity-*` classes.
- Added `hoverClass`, `focusClass`, and `activeClass` attributes for GPUI state-style class
  expansion through `StyleRefinement` closures.
- Added more real GPUI interactive and accessibility mappings, including `focusVisible`,
  `tooltipShowDelay`, `onAuxClick`, `onA11yAction`, `role`, and `aria*` attributes.
- Added aliases and real GPUI contracts for the latest accessibility, scroll-axis, external-drag,
  mouse pressure, pinch, grid min/max-content, and text ellipsis APIs.
- Added a pinned 42-method `StatefulInteractiveElement` snapshot plus a live source drift check for
  the latest compatibility workflow.

### Changed

- Dynamic unknown class warnings in permissive mode now print at most once per generated call site
  and class value in debug builds, avoiding repeated stderr writes in render loops.
- Literal `key` values on stateful elements now use a compile-time `concat!` auto-ID path instead of
  runtime `format!`; dynamic `key={expr}` values keep the existing `Display`-based fallback.
- `visible={expr}` now evaluates the expression once while mapping to `.visible()` or `.invisible()`.
- Dynamic class documentation now calls out `if` and `match` literal expressions as preferred
  compile-time-expanded alternatives.
- Consolidated attribute method metadata so method mapping, auto-ID decisions, and tuple argument
  expansion share one lookup path.
- The Astro docs workflow now runs on documentation pull requests, performs `pnpm run check`, and
  only deploys Pages artifacts from `main` pushes with scoped Pages permissions.
- Documented the `groupHover` / `groupActive` ID boundary and the explicit
  `group_drag_over::<YourType>(...)` fallback required by GPUI.
- Reduced duplicate test mock implementations by generating `MockElement`'s `Styled` surface with
  the same helper macros used by `StyleRefinement`.
- Split shared test mock state and types into focused `tests/common` modules.
- Added `scripts/check.sh` to run the standard root and real-GPUI demo validation commands, with
  an extended `--release` mode for benchmark, docs, GPUI tree, and publish dry-run checks.
- Reduced the crates.io package contents to the files required to build and document the crate.
- Documented crates.io package content verification in the release checklist.
- Added troubleshooting guidance for state class attributes and the explicitly typed
  `group_drag_over` fallback.
- Clarified performance documentation for stateful auto-ID triggers introduced in 0.6.0.
- Linked compatibility and release-checklist pages from the main documentation entry points.
- Upgraded the demo lockfile to Zed GPUI `e9735934` and gpui-component / gpui-base `7885c416`.
- Declared Rust 1.85 as the root proc-macro MSRV and retained Rust 1.95 for demo compatibility.
- Made compatibility issue reporting aggregate both platform results before changing issue state.

### Fixed

- Fixed `benches/class_performance.rs` so the benchmark target compiles cleanly again.
- Fixed for-loop parsing so iterator block expressions such as `{for item in { items.iter() } { ... }}`
  are accepted.
- Fixed dynamic invalid opacity handling so invalid runtime `opacity-*` values are ignored instead of
  producing invalid GPUI opacity calls.
- Fixed demo dependency guidance to avoid duplicate GPUI crate instances when `gpui-component` is
  present.
- Fixed GPUI state-style compatibility so `hover`, `focus`, and `active` closures receive
  `StyleRefinement` consistently with current GPUI.
- Improved state class diagnostics with concrete guidance for element-level classes such as
  `overflow-scroll` and `debug-outline`.
- Rejected `groupDragOver` attributes with an actionable diagnostic because GPUI requires an
  explicit drag data type.
- Stopped treating `scrollbarWidth` as stateful, while preserving auto IDs for overflow scrolling.
- Restored `text-ellipsis-start` and added `text-ellipsis-middle` across static, strict, and dynamic
  class paths.
- Made class benchmarks consume observable non-zero builder results.

## [0.5.1] - 2026-06-09

### Added

- Added GPUI 0.2.2 element support for `<img src={...}>`, `<canvas prepaint={...} paint={...}>`,
  and `<svg src={...}>`.
- Added GPUI 0.2.2 image and prepaint-related attribute mappings such as `objectFit`,
  `withFallback`, `withLoading`, `imageCache`, and `onChildrenPrepainted`.
- Added static and strict-mode class support for GPUI 0.2.2 rounded radius variants.

### Changed

- Optimized conditional literal classes such as `class={if active { "flex" } else { "block" }}`
  so they expand through the static class path instead of the dynamic class matcher.
- Reduced macro expansion work by skipping attribute analysis for element-level attributes already
  consumed by the code generator.
- Reduced static class parser allocations by parsing common numeric length, color, opacity,
  line-clamp, and directional border classes before falling back to normalized method names.
- Updated examples and docs to import `gpui::prelude::*` where GPUI 0.2.2 requires it.

### Fixed

- Fixed GPUI 0.2.2 compatibility for `aspect-square` by mutating `style().aspect_ratio` instead of
  calling a removed GPUI helper method.
- Fixed permissive/strict handling for unsupported `text-ellipsis-start` after its GPUI helper was
  removed.
- Fixed benchmark mocks to match the current GPUI 0.2.2-compatible API surface.

## [0.5.0] - 2026-05-14

### Added

- Added path-qualified component tags such as `<ui::TaskCard />`, including matching closing
  tag validation and auto-ID generation for stateful path components.
- Added macro-only `base={expr}` support so component method chains can start from custom
  constructors or builders instead of the default tag constructor.
- Added `whenClass={(condition, "class string")}` for conditional static class application.
- Added camelCase aliases for `fontFamily`, `textColor`, `backgroundColor`, and `borderColor`.

### Changed

- Improved `whenClass`, path tag mismatch, for-loop key, and unsupported `whiteSpace`
  diagnostics with more precise spans and actionable hints.
- Documented dynamic class capability boundaries, builder-backed components, path tags, and
  mixed fragment element guidance across the README and API docs.

### Removed

- Removed the stale standalone `gpui-rsx-optimization.md` document.

## [0.4.4] - 2026-05-14

### Changed

- Consolidated common class support metadata so strict class validation and dynamic class fast
  paths share one source of truth while preserving dynamic-stateful class behavior.
- Refactored dynamic numeric class fallback generation to use shared length-prefix metadata.
- Removed crate-level release profile overrides so applications and workspaces keep control over
  LTO, codegen units, and panic strategy.

## [0.4.3] - 2026-05-14

### Added

- Added `rsx_strict!`, `rsx_permissive!`, and `rsx_expand!` macros for stricter class
  validation, explicit permissive mode, and generated-code previews.
- Added arbitrary length support for spacing and sizing classes, including `px`, `rem`,
  percentages for sizing, and fraction sizing such as `w-6/24`.
- Added arbitrary RGB/RGBA color support and GPUI 0.2 font weight mappings.

### Changed

- Improved dynamic class handling for arbitrary colors, lengths, fraction sizing,
  `debug-outline`, and GPUI 0.2 compatibility helpers.
- Preserved permissive handling for unknown static classes while making `rsx_strict!`
  report unsupported classes clearly.

### Fixed

- Fixed dynamic `font-extralight` support so it maps to `FontWeight::EXTRA_LIGHT`.
- Rejected non-finite numeric class values such as `NaN` and `inf` before they can be
  passed to GPUI length helpers.
- Fixed dynamic directional border class handling and several invalid arbitrary-value
  diagnostics.

## [0.4.2] - 2026-05-12

### Changed

- Reused attribute scan results during code generation to avoid repeated attribute-name and
  static class string allocations.
- Folded for-loop key validation into recursive code generation, removing the separate
  pre-generation traversal while preserving loop-safe auto-ID diagnostics.
- Kept styled default classes ordered before user-provided attributes while generating
  user attribute methods in a single pass.

## [0.4.0] - 2026-05-11

### Changed

- Updated GPUI compatibility documentation and examples for GPUI 0.2.
- Updated event and interaction mappings to match GPUI 0.2 method signatures, including
  multi-argument mouse and drag APIs.

### Fixed

- Fixed directional border flag generation for GPUI 0.2 preset width methods
  (`border_t` → `.border_t_1()` and related directions).
- Preserved directional border value attributes such as `border_t={px(1.0)}` as
  `.border_t(value)` instead of incorrectly mapping them to preset width methods.
- Avoided generating `.children([...])` for consecutive expression children so mixed child
  types compile correctly.
- Updated auto-ID detection for GPUI 0.2 stateful interaction methods and static overflow
  scroll classes.

## [0.3.2] - 2026-02-22

### 🐛 Fixed

#### `parse_single_class` — panic on Tailwind variant syntax
- **Defensive guard against non-identifier class names** (`class.rs`) — Classes containing
  characters that are not alphanumeric or `_` (e.g. `hover:bg-blue-500`, `focus:text-red-500`)
  previously caused `syn::Ident::new` to panic at compile time. The default branch now validates
  that `method_name` consists solely of ASCII alphanumeric characters and underscores before
  constructing an `Ident`; invalid names silently produce an empty `TokenStream` so valid
  sibling classes in the same `class="…"` string are still applied.

#### `Styled` trait — missing no-arg directional border methods
- **`border_t`, `border_b`, `border_l`, `border_r` added to `Styled` trait** (`tests/common/mod.rs`)
  — These four methods were defined only as generic `<T>` inherent methods on `MockElement` to
  support the `borderTop={val}` attribute form. However, `class="border-t"` (and the other three
  directions) correctly fell through `is_directional_border` to the default branch and generated
  `.border_t()` with **no arguments**, which would have failed to compile for any test using the
  class path. The four methods are now no-arg signatures in the `Styled` trait (matching real GPUI's
  API) and the generic inherent versions have been removed. The attribute tests were updated to use
  the flag form (`<div border_t />`), and four new tests (`test_class_border_t/b/l/r`) cover the
  previously untested code path.
- **`border-t`, `border-b`, `border-l`, `border-r` added to dynamic class match table** (`runtime.rs`)
  — These classes were absent from `static_classes`, so `class={expr}` containing e.g. `"border-t"`
  would silently emit a debug warning and do nothing at runtime. They are now in the pre-compiled
  match table alongside `border` and `border-2`.

#### `generate_numeric_fallback_code` — redundant `quote!` evaluation per call
- **Thread-local caching for numeric fallback** (`runtime.rs`) — `generate_numeric_fallback_code`
  re-executed `quote!` (~40 `if-let` statements) on every call to `generate_dynamic_class_code`,
  while `generate_common_class_matches` was already cached as a `thread_local` `String`. A new
  `NUMERIC_FALLBACK_STR` thread-local and `get_cached_numeric_fallback()` function apply the same
  caching pattern: the `TokenStream` is stringified once and re-parsed per proc-macro bridge
  invocation, eliminating repeated `quote!` allocation for files with multiple `class={expr}`
  attributes.

### ✨ Enhanced

#### Dynamic class match table — 8 additional classes
- **`rounded-none`, `rounded-xl`** — Added to the static match table in `runtime.rs`; these
  were previously only available in the static-string code path, causing silent no-ops when
  used in `class={expr}` expressions.
- **`cursor-default`, `cursor-text`** — Same as above.
- **`overflow-visible`** — Same as above.
- **`shadow-sm`, `shadow-md`, `shadow-lg`** — Same as above.
- The eight methods were simultaneously promoted from `impl MockElement` to the `Styled` trait
  in `tests/common/mod.rs`, ensuring they are reachable from the generic `E: Styled` bound used
  in the generated `__rsx_apply_class` helper.

### 📖 Documentation

- **Styled defaults table** (`lib.rs`, `README.md`) — Added missing entries: `li` → `flex items-center`,
  `p` → `text-base`, `label` → `text-sm`, `form` → `flex flex-col gap-4`. These defaults were
  already implemented in `tables::lookup_tag_default` but not documented.
- **Attribute mapping table** (`lib.rs`, `README.md`) — Added missing `roundedTop` → `.rounded_t()`
  and `roundedBottom` → `.rounded_b()` entries.
- **Dynamic class description** (`lib.rs`, `README.md`) — Replaced the inaccurate "~58 pre-compiled
  common classes" language with an accurate description: full Tailwind color palette (22 families ×
  11 shades × 3 prefixes = 726+ entries), common layout/spacing/typography utilities, and arbitrary
  numeric values for spacing/sizing/opacity/z-index via prefix fallback.
- **`overflowX` / `overflowY` method names** (`README.md`) — Fixed incorrect `.overflow_x_hidden()`
  / `.overflow_y_hidden()` to the actual GPUI methods `.overflow_x()` / `.overflow_y()`.
- **Text size list** (`README.md`) — Removed unsupported `text-4xl` and `text-5xl` from the
  supported class patterns (only `xs` through `3xl` are in `is_valid_text_size`).
- **Dynamic class diagnostic** (`tests/diagnostic_tests.rs`) — Renamed
  `test_class_dynamic_value` → `test_class_dynamic_value_is_supported` with a corrected
  commentary noting that `class={expr}` is valid RSX (not a compile error) and generates a
  runtime match.

### ✅ Testing
- All 293 tests pass (231 macro + 36 coverage + 24 unit + 2 diagnostic)
- Added `test_class_with_non_ident_chars_ignored` to `coverage_tests.rs`
- Added `test_class_border_t/b/l/r` to `macro_tests.rs` (previously untested code path)

---

## [0.3.1] - 2026-02-21

### 🐛 Fixed

#### Auto ID — `is_stateful_attr` misclassification
- **`hover`, `active`, `focus`, `group` removed from stateful attribute detection** —
  These are `Styled` trait methods (accept `StyleRefinement`), not `StatefulInteractiveElement`
  methods, and do not require `.id()`. Previously they caused unnecessary `.id()` injection,
  silently changing element types from `Div` to `Stateful<Div>`.
  Only `on_*` / `capture_*` event handlers, `tooltip`, and `track_focus` now trigger injection.

#### Auto ID — loop ID collisions
- **Compile error on stateful elements in `for` loops without `id` or `key`** —
  All iterations of a for-loop share the same source location, so auto-generated IDs would be
  identical across iterations, causing GPUI state conflicts. The macro now emits a clear
  compile-time error pointing to the offending element with actionable fix suggestions.

### ✨ Added

#### `key` attribute — composite auto ID for loops
- **`key={expr}` attribute** — A new macro-level attribute (never emitted as a `.key()` method
  call) that participates in auto ID generation for stateful elements inside for-loops:
  ```rust
  // ❌ compile error — all <li> would share the same auto ID
  {for item in &self.items { <li onClick={handler}>{item}</li> }}

  // ✅ key makes every ID unique per iteration
  {for item in &self.items { <li key={item.id} onClick={handler}>{item}</li> }}
  // → div().id(format!("src/list.rs::__rsx_li_L42C8_{}", item.id)).on_click(handler)…
  ```
  - ID format: `format!(concat!(file!(), "::{prefix}_{}"), key_expr)` — prefix is compile-time,
    key is runtime, no extra `String` allocation beyond the prefix.
  - `key` accepts any type implementing `Display` (integers, `&str`, UUIDs, …).
  - **`key` is only effective when the element has stateful attributes (`needs_id = true`).
    On non-stateful elements, `key` is silently ignored and no `.id()` is injected.**
  - Priority order: explicit `id` > stateful + `key` > stateful without `key` > not stateful.

### ♻️ Refactoring

- **`next_auto_id` renamed and split** — `next_auto_id` is replaced by:
  - `make_auto_id(tag_ident)` — source-location only, compile-time `concat!`
  - `make_keyed_auto_id(tag_ident, key_expr)` — source-location prefix + runtime key `format!`

### ✅ Testing
- All 288 tests pass (227 macro + 35 coverage + 24 unit + 2 diagnostic)
- Updated test assertions: `hover`/`active`/`focus`/`group` no longer assert stateful detection;
  new tests for `tooltip`/`track_focus` as true stateful attributes

---

## [0.3.0] - 2026-02-21

### ♻️ Refactoring

#### Test Infrastructure
- **Eliminated duplicate methods in `tests/common/mod.rs`** — `impl MockElement` previously
  defined ~60 methods that were already provided by `impl Styled for MockElement`. The direct
  `impl` block now contains only the methods that are *not* part of the `Styled` trait
  (event handlers, state-style methods, conditional helpers, etc.). File reduced from 823 to
  456 lines; a single source of truth per method removes any risk of silent divergence.

#### Code Generator
- **Simplified black/white entry generation in `runtime.rs`** — The loop that emits
  black/white color match arms previously used `class_str.starts_with("text-")` /
  `starts_with("bg-")` at runtime to select the method identifier. The method name is now
  encoded directly in the data array, eliminating the runtime branch entirely:
  ```rust
  // Before: method ident derived at runtime
  for (class_str, hex) in [("text-black", 0x000000u32), …] {
      let (method_ident, hex) = if class_str.starts_with("text-") { … };
  }
  // After: method ident encoded in data
  for (class_str, method_ident, hex) in [
      ("text-black", &text_color_ident, 0x000000u32), …
  ] { … }
  ```

- **Extracted `is_directional_border(rest)` in `class.rs`** — The logic distinguishing
  directional border classes (`border-t`, `border-t-2`) from color border classes
  (`border-red-500`) was inlined inside `parse_single_class`. It is now a dedicated
  `fn is_directional_border(rest: &str) -> bool` with its own doc comment explaining the
  edge cases, reducing the call-site from 11 lines of comment + code to a single readable
  predicate call.

### ✅ Testing
- All 287 tests pass (227 macro + 35 coverage + 23 unit + 2 diagnostic)
- Zero regressions

---

## [0.2.2] - 2026-02-18

### 🚀 Performance Optimizations

#### Compile-time Performance
- **`split_ascii_whitespace` in `parse_class_string`** - Class names are ASCII-only; replaced
  `split_whitespace` with `split_ascii_whitespace` to skip Unicode whitespace table lookups at
  every token boundary.
- **Unified `text_` prefix handling** - `parse_color_class` has been removed. Color lookup
  (`text-red-500`) and text-size lookup (`text-xl`) are now handled under a single
  `strip_prefix("text_")` call in `parse_single_class`, eliminating a redundant prefix strip for
  every `text-*` class.
- **Early fast-path for empty elements** - The "no attributes, no children" check in
  `generate_element` is now the very first operation, before any variable initialisation or loop
  entry. Bare self-closing tags like `<Icon />` return immediately without scanning attributes.
- **Larger `Vec::with_capacity` estimate** - The method buffer in `generate_element` now
  pre-allocates `attributes.len() * 2 + children.len()` instead of `attributes.len() +
  children.len()`. A single `class` attribute typically expands to 3-4 method calls, so the
  ×2 multiplier halves expected reallocation events on class-heavy elements.

#### Runtime Performance (Generated Code)
- **`.children([...])` aggregation threshold lowered 3 → 2** - Two or more consecutive `Expr`
  children are now batched into a single `.children([...])` call backed by a stack-allocated
  array. Arrays carry no heap-allocation cost, so the threshold of 3 was unnecessarily
  conservative; 2 reduces method dispatch count while keeping the same stack footprint.

#### Binary Size
- **Optional `panic = "abort"` for release builds** - applications may enable
  `panic = "abort"` in their own release profile to remove unwind tables when that tradeoff
  fits their workspace.

### ✅ Testing
- All 236 tests pass (203 macro + 31 coverage + 2 diagnostic)
- Zero regressions

---

## [0.2.1] - 2026-02-18

### 🚀 Performance Optimizations

#### Compile-time Performance
- **Match-based O(1) color lookup** - Replaced `COLOR_MAP` const array + `.iter().find()` linear
  scan with a `match` statement in `lookup_color()`. The compiler generates an efficient jump
  table/trie, reducing worst-case comparisons from O(242) to O(1).
- **Match-based attribute / spacing / text-size lookups** - Same pattern applied to
  `lookup_attr_method()`, `lookup_spacing_method()`, and `is_valid_text_size()`, replacing four
  separate linear-scan arrays.
- **Single-pass attribute scanning in `generate_element`** - `user_id`, `has_styled`, and
  `needs_id` are now extracted in one loop instead of separate passes.
- **Cached `Ident::to_string()` results** - Tag and attribute name strings are computed once and
  reused within each code-generation call, avoiding repeated heap allocations.

#### Runtime Performance
- **Zero-copy dynamic class strings** - Changed from `String::into()` to `AsRef<str>`.
  `&str` inputs pass through without any allocation; `String` and `Cow<str>` are also supported.
- **`Vec` reuse for consecutive child expressions** - `consecutive_exprs` is allocated once
  outside the loop and cleared with `.clear()` each iteration instead of being reallocated.
- **`split_ascii_whitespace` for dynamic class parsing** - Generated class iteration now uses
  `split_ascii_whitespace` instead of `split_whitespace`. Class names are ASCII-only, so this
  avoids the Unicode whitespace scanning overhead of the standard iterator.
- **Empty-string fast path for dynamic class** - An `is_empty()` guard before the fold skips
  iterator creation entirely for empty strings — the common case in patterns like
  `class={if cond { "flex" } else { "" }}`.

#### Memory / Allocation Improvements
- **`parse_class_string` returns an iterator** - Avoids an intermediate `Vec<TokenStream>`;
  callers consume via `.extend()` directly into the output buffer.
- **`generate_attr_methods` pushes directly into caller's `Vec`** - Eliminates one extra
  `Vec` allocation per attribute list.
- **`Vec::with_capacity` pre-allocation throughout** - Attribute lists, child lists, and method
  chains pre-allocate with realistic capacity hints.
- **`Cow<str>` for class string transformations** - Zero-copy borrow when the class name
  contains no hyphens; only allocates when a `-` → `_` replacement is needed.

#### Binary Size Optimization
- **Dynamic class match table extracted to `#[inline(never)]` local function** - Multiple
  `class={expr}` in the same component now share one function body. LLVM ICF can merge identical
  single-monomorphisation instances across components, reducing code bloat from repeated match
  table inlining.
- **Thread-local cache for common class match arms** - `generate_common_class_matches()` is
  called only once per compiler process (via `thread_local! + RefCell<Option<Rc<…>>>`). Shared
  ownership via `Rc` keeps subsequent calls to `get_cached_common_class_matches()` at O(1).

### ♻️ Code Quality Improvements
- **Merged `EVENT_HANDLERS` and `ATTRIBUTE_NAME_MAP`** into a single `lookup_attr_method()`
  match function, removing the redundant third tuple field (method name always equalled
  snake_case).
- **Unified color parsing** via `parse_color_with_method(color, method)` - Removed three
  near-identical implementations (text_color / bg / border_color) into one function.
- **`is_stateful_attr()` uses `starts_with` + `match`** instead of a two-step linear scan
  through `NEEDS_ID_ATTRS` and `EVENT_HANDLERS` arrays.
- **Removed dead code** - Deleted deprecated `class_dynamic_value_error()` diagnostic function.
- **Fixed `generate_for_loop` type constraint** (`element.rs`) - Multi-child for-loop bodies
  previously used a fixed-size array `[...]` in `flat_map`, which requires all elements to share
  the same type. Changed to `vec![...]` to correctly support mixed element types (e.g., `div()`
  alongside custom components) in the same for-loop body.
- **Zero-allocation 3-char hex expansion** (`class.rs`) - `parse_arbitrary_hex` now expands
  3-digit hex values (`[#rgb]` → `[#rrggbb]`) using bitwise arithmetic instead of allocating a
  `String`. Each nibble is duplicated via `d << 4 | d` without any heap allocation.
- **Refactored `border_` conditional logic** (`class.rs`) - Replaced the empty `if { }` +
  `else if` pattern with an explicit `is_directional` binding and a single `if !is_directional`
  guard, making the intent immediately clear without dead branches.
- **Idiomatic tuple extraction in `parse_condition_tuple`** (`parser.rs`) - Replaced iterator
  creation + two `.next().expect()` calls with `Punctuated::pop()`, which directly removes
  elements by index without constructing an intermediate iterator.

### 📖 Documentation
- **Dynamic class limitation now clearly documented** (`runtime.rs`) - The `generate_dynamic_class_code`
  doc comment and the `_ => el` wildcard arm now both explicitly state that only the ~58 pre-compiled
  common classes are recognised at runtime; unknown classes are silently ignored. Recommended
  alternatives (literal strings, conditional expressions) are listed in priority order.
- **`auto_id` counter incremental-compile caveat** (`element.rs`) - `AUTO_ID_COUNTER` and
  `next_auto_id` now document the known limitation: because the thread-local counter increments
  monotonically across all macro expansions in a single compile process, incremental rebuilds that
  change which files are recompiled may produce different IDs for the same element. Elements that
  rely on ID stability for focus/state tracking should use an explicit `id` attribute.

### ✅ Testing
- All 236 tests pass (203 macro + 31 coverage + 2 diagnostic)
- Zero regressions from optimisation changes

### 🔒 Security
- **Updated dependency** - Replaced unmaintained `proc-macro-error` with `proc-macro-error2`
  - Addresses RUSTSEC-2024-0370 advisory
  - Eliminates duplicate `syn 1.x` dependency tree
  - Fully compatible API (drop-in replacement)

---

## [0.2.0] - 2026-02-17

### ✨ Added

#### Core Features
- **For-loop syntax sugar** - Simplify list rendering with `{for item in items { ... }}` syntax
- **Styled flag** - Apply sensible default styles based on tag names (h1-h6, button, input, etc.)
- **Conditional styling** - `when` and `whenSome` attributes for dynamic styling
- **Fragment support** - Return multiple root elements with `<>...</>` syntax
- **Full Tailwind color palette** - 242 built-in colors (slate, gray, red, blue, etc.) + arbitrary hex values
- **Comprehensive event handling** - Support for onClick, onMouseDown, onKeyDown, onHover, etc. (15 event types)
- **Attribute mapping** - camelCase to snake_case conversion (zIndex → z_index, fontSize → font_size, etc.)

#### Documentation
- Complete documentation system: Getting Started, API Reference, Best Practices, Migration Guide, Troubleshooting
- Architecture documentation (`ARCHITECTURE.md` / `ARCHITECTURE_CN.md`)
- English as primary README; Chinese moved to `README_CN.md`

#### Infrastructure
- GitHub Actions CI, GPUI compatibility testing, and release automation workflows
- Codecov integration and local coverage script

#### Developer Experience
- Better error messages via `proc-macro-error` dependency
- Updated repository URL to `https://github.com/wsafight/gpui-rsx`
- Comprehensive test suite

### 🐛 Fixed
- **Auto ID injection for stateful events** - Added missing `onHover`/`on_hover`, `onDrag`/`on_drag`,
  `onDrop`/`on_drop` to stateful attribute detection, fixing compile failures when these event
  handlers were used without an explicit `id` attribute. Added 6 test cases to verify.

### ♻️ Refactored
- **Deduplicated child-node parsing** - Extracted `try_parse_child_node()`, eliminating duplicated
  logic between `parse_children()` and `parse_for_loop()`.
- **Deduplicated for-loop code generation** - Extracted `generate_for_loop()`, unifying
  `map`/`flat_map` generation logic.
- **Simplified color class parsing** - Replaced redundant `starts_with()` + `strip_prefix()`
  with a single `strip_prefix()` call.

### 🗑️ Removed
- `examples/` directory (required external GPUI dependency; functionality covered by tests)
- `trybuild` compile-fail tests (simplified test structure)

---

## [0.1.2] - 2026-02-16

### 🔧 Chore
- Updated repository URL
- Commented out todo_app example pending dependency resolution

## [0.1.1] - 2026-02-15

### 📖 Documentation
- Switched to English as primary README
- Added Chinese README (README_CN.md)
- Updated installation instructions

## [0.1.0] - 2026-02-15

### 🎉 Initial Release
- Basic RSX macro implementation
- Support for nested elements
- Attribute support (boolean and value attributes)
- Basic class attribute parsing
- Expression interpolation
- Event handling foundation

---

[Unreleased]: https://github.com/wsafight/gpui-rsx/compare/v0.15.0...HEAD
[0.15.0]: https://github.com/wsafight/gpui-rsx/compare/v0.14.1...v0.15.0
[0.14.1]: https://github.com/wsafight/gpui-rsx/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/wsafight/gpui-rsx/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/wsafight/gpui-rsx/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/wsafight/gpui-rsx/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/wsafight/gpui-rsx/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/wsafight/gpui-rsx/compare/v0.10.2...v0.11.0
[0.10.2]: https://github.com/wsafight/gpui-rsx/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/wsafight/gpui-rsx/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/wsafight/gpui-rsx/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/wsafight/gpui-rsx/compare/v0.8.3...v0.9.0
[0.8.3]: https://github.com/wsafight/gpui-rsx/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/wsafight/gpui-rsx/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/wsafight/gpui-rsx/compare/v0.8.0...v0.8.1
[v0.8.0 GitHub Release]: https://github.com/wsafight/gpui-rsx/releases/tag/v0.8.0
[0.8.0]: https://github.com/wsafight/gpui-rsx/releases/tag/v0.8.0
[0.7.0]: https://github.com/wsafight/gpui-rsx/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/wsafight/gpui-rsx/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/wsafight/gpui-rsx/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/wsafight/gpui-rsx/compare/v0.4.4...v0.5.0
[0.4.4]: https://github.com/wsafight/gpui-rsx/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/wsafight/gpui-rsx/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/wsafight/gpui-rsx/compare/v0.4.1...v0.4.2
[0.4.0]: https://github.com/wsafight/gpui-rsx/compare/v0.3.2...v0.4.0
[0.3.2]: https://github.com/wsafight/gpui-rsx/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/wsafight/gpui-rsx/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/wsafight/gpui-rsx/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/wsafight/gpui-rsx/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/wsafight/gpui-rsx/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/wsafight/gpui-rsx/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/wsafight/gpui-rsx/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/wsafight/gpui-rsx/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/wsafight/gpui-rsx/releases/tag/v0.1.0
