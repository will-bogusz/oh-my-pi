## What

I tracked down why snapcompact frames on macOS drew the wrong glyphs for Latin-1 characters like `»` and `·` (including the `[»N]` and `[·N]` indent markers in `snapcompact-image-reads`) and switched glyph lookup from fontdue's merged cmap to the face's preferred Unicode `cmap` subtable via `ttf_parser`.

- **`select_unicode_subtable` & `unicode_glyph_index` (`crates/natives/src/snapcompact.rs`):** select the single preferred base Unicode `cmap` subtable per OpenType guidance — full-repertoire Unicode `(0,4)` / Windows `(3,10)` before BMP `(0,3)` / `(3,1)`, skipping Format 14 variation sequences and non-Unicode (e.g. Mac Roman) subtables — and filter `.notdef` (`0`).
- **`LoadedFace` (`SystemFace::outlines`):** copies the `cmap` table from the same font byte snapshot as `fontdue::Font`, keeping glyph IDs aligned with the loaded outlines.
- **Bounds-checked indexed lookup (`glyph_metrics`, `render_indexed`):** checks `index < font.glyph_count()` before calling `font.metrics_indexed`, preserves the glyph-0 `advance_width` fallback when Unicode `'M'` is absent, and leaves no character-based fontdue cmap lookups in snapcompact rendering.

## Why

`SystemFace::covers` already checked `subtable.is_unicode()`, so macOS selected Menlo for frames carrying `»`, `·`, `é`, or `ü`. `glyph_metrics` then called `fontdue::Font::lookup_glyph_index`, which merges every `cmap` subtable in table order. Menlo stores Unicode BMP `(0,3)` followed by Mac Roman `(1,0)`, so Mac Roman `0x80..=0xFF` overwrote `U+0080..=U+00FF` (`·` `U+00B7` drew Menlo's Mac Roman `0xB7` = `∑`, `»` `U+00BB` drew `ª`, `é` `U+00E9` drew `È`).

## Testing

- `cargo nextest run -p omp-natives -E 'test(snapcompact)'` (9/9 passed on macOS and Linux), covering:
  - `unicode_subtable_prefers_full_repertoire_and_ignores_mac_roman`: synthetic sfnt `cmap` fixtures verifying `(0,4)` full-repertoire precedence over `(0,3)` BMP and verifying trailing Mac Roman `(1,0)` never overrides Unicode.
  - `glyph_metrics_rejects_out_of_range_cmap_ids_without_panicking`: synthetic `cmap` with an out-of-range glyph ID (`index == font.glyph_count()`) returns `None` instead of panicking in `metrics_indexed`.
  - `middle_dot_renders_distinct_from_summation`: live system-font render of `"·"` vs `"∑"` (on macOS Menlo on `main`, both mapped to `∑` and rendered identical PNGs; on this branch they render distinct bitmaps).
- Cross-platform `rust-check` (`rustfmt` + `clippy --all-targets`) passed on macOS, Linux, and Windows (`cargo-xwin`).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
