---
title: VS Code and Zed
description: Install `cargo-rsx` and confirm that `cargo rsx lsp` is available to the editor.
---

Install `cargo-rsx` and confirm that `cargo rsx lsp` is available to the editor.

## Install the extension

| Editor | Setup |
| --- | --- |
| **VS Code** | Download the `.vsix` from the [0.17.0 release](https://github.com/wsafight/gpui-rsx/releases/tag/v0.17.0) and run **Extensions: Install from VSIX**. |
| **Zed** | Install `editors/zed` from this repository as a development extension. If you customize Rust language servers, add `"gpui-rsx"` alongside `"rust-analyzer"`. |

Both extensions run `cargo rsx lsp` alongside `rust-analyzer` and provide:
- Static class, tag, GPUI method, and cross-file `#[component]` prop completions.
- Expansion & static inspector hover previews, component/prop hover docs, incremental semantic highlighting (`semanticTokens/full/delta`), and `rsx.toml` color swatches.
- Go to definition (`textDocument/definition`) for cross-file components and `rsx.toml` theme tokens, plus workspace references (`textDocument/references`) and safe rename (`textDocument/rename`) for components, props, and theme tokens.
- Diagnostics with quick fixes (bare text, mismatched closing tags, missing required props, missing loop keys, and unambiguous component auto-imports).
- Live file watching on `rsx.toml` and `Cargo.toml`.

:::tip[Enabling RSX formatting in your editor]
Editor formatting is off by default so it never overrides `rustfmt` for surrounding Rust code. Opt in explicitly:
- **VS Code:** `"gpuiRsx.format.enable": true` (set `gpuiRsx.serverPath` if `cargo-rsx` is not on `PATH`).
- **Zed:** `{"lsp": {"gpui-rsx": {"initialization_options": {"formatting": true}}}}`.
:::
