# Documentation site

The English and 简体中文 documentation uses Astro and Starlight. Use **Bun 1.4.5** (pinned in `.bun-version`, `package.json`, and CI). Keep TypeScript on 6.x until `@astrojs/check` supports 7.x.

See the [project roadmap (简体中文)](roadmap.md) for planned features, performance baselines, and acceptance criteria.

## Local development

Run from `docs/`:

```sh
bun install --frozen-lockfile
bun run build:wasm
bun run dev
```

The site uses the `/gpui-rsx/` base path. Open the URL reported by Astro with that path, for example `http://localhost:4321/gpui-rsx/`.

The playground build needs Rust 1.98.1, the `wasm32-unknown-unknown` target, and `wasm-pack`. Generated files in `public/playground/pkg/` are ignored by Git. Rebuild them after changing the Rust parser, tools, or WASM crate.

For changes to prose or CSS, reuse an existing WASM build with `bun run build:site`. For a clean checkout or changes to the parser, use `bun run build`.

## Validation

```sh
bun audit
bun run check
bun run build
node ../scripts/test-playground.mjs
bunx playwright install chromium
bun run test:browser
```

`build` compiles the actual WASM parser, generates both locales and the search index, then checks internal page links, anchors, and asset paths. It uses `astro build --force` so cached Markdown cannot retain obsolete code-theme asset paths after configuration changes. `bun run check:links` can repeat the link check against an existing `dist/` directory. `bun run preview` serves the production output locally.

Playwright tests desktop and mobile in both languages and themes. The preview server uses port 4326. To use an existing browser, set `RSX_CHROMIUM_EXECUTABLE` to its executable path.

## Editing the site

- Content lives in `src/content/docs/`. Mirror paths under `zh-cn/` and keep examples, links, and version guidance aligned.
- Edit the sidebar groups in `astro.config.mjs`. Article titles supply link labels. Put each group's introductory article first, since other articles in the group link to it from their breadcrumbs.
- When moving a section, update links in both locales and add the old heading ID under its original page in `src/legacy-headings.json`. Targets are relative to that locale's homepage. `check:links` checks each destination against the generated HTML.
- The RSX, Rust and install tabs live in `src/components/HomeHero.astro`. Keep the annotated layout and the shared Playground source in sync.
- `NativeShowcase.astro` uses lossless WebP captures of the four macOS demo windows at their default sizes. Set `RSX_DEMO_ROWS=100000` for `incident_console`. Capture only the app window, without its shadow.
- Use `src/styles/custom.css` for shared reading styles, colors and fonts. The site uses system fonts without external requests.
- Run `cargo xtask bump --check` and `cargo xtask compat-matrix --check` from the repository root when changing version guidance. The marked compatibility tables are generated from the demo lockfile.

CI caches wasm-pack 0.15.1, wasm-bindgen-cli 0.2.130 and Binaryen 130.0.0. See `../.github/workflows/docs.yml` for the build and browser checks.

For API changes, update both root changelogs, the macro table in each API reference,
the relevant guides, and any Rustdoc examples under `../src/docs/`. Keep generated
`../spec/prompt.md` aligned by editing `../xtask/data/spec-prompt.md` and running
`cargo xtask spec` from the repository root. Describe validation scope explicitly:
stub compilation, native backend tests and desktop checks provide different evidence.
