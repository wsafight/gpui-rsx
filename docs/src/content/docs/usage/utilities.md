---
title: Utility classes and spacing
description: Look up layout utilities, lengths, fractions and negative values before switching spacing scales.
---

Look up layout utilities, lengths, fractions and negative values before switching spacing scales.

## Supported Utility Families

| Area | Examples |
| --- | --- |
| Layout | `flex`, `flex-col`, `flex-row`, `flex-wrap`, `grid`, `hidden`, `absolute`, `relative`, grow/shrink |
| Alignment | `items-*`, `justify-*`, `content-*`, `self-*` |
| Spacing | `gap-*`, `gap-x-*`, `gap-y-*`, `p-*`, `px-*`, `m-*`, directional variants, negative spacing (`-m-4`, `-mt-1.5`) |
| Sizing | `w-*`, `h-*`, `size-*`, `min-*`, `max-*`, `*-full`, `*-auto`, percentages, fractions, arbitrary lengths |
| Colors | Full Tailwind palette (`slate`..`rose` `50`–`950`, `black`, `white`), `#hex`, `rgb(...)`, `rgba(...)` |
| Typography | Text sizes, font weights, alignment, decoration, `truncate`, whitespace, line clamp |
| Borders | Width, directional width, color, `rounded-*`, dashed border helpers |
| Misc | Cursor helpers, `debug-outline`, shadows, opacity, grid placement (`col-span-full`) |

## Length Semantics & Spacing Scale

Numeric utilities use **direct pixel units by default**: `w-64 gap-4` expands to `.w(px(64.0)).gap(px(4.0))`.

- Opt into **Tailwind's 4px scale** (`gap-4` → `16px`) per block with `rsx_tw!`, via the `tailwind-scale` Cargo feature, or crate-wide with `[options] spacing-scale = "tailwind"` in `rsx.toml`.
- Arbitrary lengths (`w-[280px]`, `h-[18rem]`, `max-w-[37.5%]`) and fractions (`w-6/24`) always keep their exact declared values.
- Percentage spacing like `gap-[10%]` is rejected because GPUI spacing APIs require definite lengths.

## Negative Values

Spacing and sizing families with GPUI `*_neg_*` presets accept a leading minus sign (`-m-2`, `-mt-1.5`, `-ml-[13px]`, `hover:-gap-1`):

| Negative family | GPUI layout behavior |
| --- | --- |
| `-m-*`, `-mx-*`, `-my-*`, `-mt-*`, `-ml-*` | Shifts the element and following siblings toward the negative edge (overlapping neighbors) |
| `-mb-*`, `-mr-*` | Pulls the next sibling closer along the layout axis |
| `-gap-*`, `-gap-x-*`, `-gap-y-*` | Pulls siblings closer together along the matching axis |
| `-p-*`, `-px-*`, `-py-*`, `-pt-*`, `-pl-*` | Shifts content outward past the container edge |
| `-w-*`, `-h-*`, `-size-*`, `-max-w-*`, `-max-h-*` | Clamped to `0` (emits a compile-time warning) |
| `-min-w-*`, `-min-h-*` | Ignored by GPUI (emits a compile-time warning) |

`-auto`, `-full`, `rounded-*`, and `leading-*` cannot be negated. Preset names like `-mt-px` require a static literal (not supported in the dynamic runtime matcher).

[Switch spacing scales without changing the layout](/gpui-rsx/migration/spacing/)
