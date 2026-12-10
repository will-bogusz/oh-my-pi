## What

I measured Gemini 4 Hydrogen across archive recall (Google AI Ultra and Devin) plus tool-output and imaged-read edit benchmarks (Google AI Ultra) and lowered Gemini 4 Hydrogen's default `snapcompact-frame-size` from 2048px to 1568px in `packages/catalog/src/compat/rules/classes/gemini.kdl`, leaving Gemini 4 Neon and Carbon at 2048px.

## Why

Commit `dd382abdbb0` unified all Gemini 4 models at 2048px based on Gemini 4 Neon measurements (`bench_tool.py` F1 0.998). Direct measurements on `google-ai-ultra` confirm Neon holds at 2048px (`bench_tool` 0.980 strict / 1.000 F1), but show that Gemini 4 Hydrogen hits a sharp 2048px legibility cliff (`effort=medium`):

| Benchmark | `8on22-bw@2048` | `8on22-bw@1568` | `8on16-bw@1568` | Delta (`1568` vs `2048`) |
|---|---:|---:|---:|---|
| `bench_tool` strict / F1 (`google-ai-ultra`, n=100) | 0.800 / 0.905 (63.7k thought, 24.4s/req, 3 frames) | **0.970 / 1.000** (33.8k thought, 13.2s/req, 6 frames) | 0.910 / 0.945 | **+0.170 strict** (18W/1L, p < 0.001), −47% thought, −46% latency |
| Real archives exact / IDs (`google-ai-ultra`, n=158 / 36) | 0.538 / 0.583 (4/15 `failed` across both 2048px arms; 0.842 / 0.778 substituting 3rd try) | **0.956 / 0.917** (0 `failed`) | 0.886 / 0.889 | **+0.114** [+0.057, +0.171] even vs 3rd try |
| Real archives exact / IDs (`devin`, n=158 / 36) | 0.842 / 0.694 | **0.968 / 0.944** | 0.924 / 0.972 | **+0.127** [+0.070, +0.184], IDs **+0.250** |
| Exact-first-edit `read` frames (`google-ai-ultra`, n=40, fixed glyphs) | 29/40 (vs 38/40 text) | **37/40** (0 indent/range errors) | – | **+8/40** |

Archive recall was replicated on both Google AI Ultra and Devin: overall accuracy agreed within ±0.038 on regular 2048px (after substituting the 3rd attempt on Ultra) and on both 1568px arms (dense 2048px diverged by −0.065 overall and −0.208 on IDs even on answered archives); the tool-output and imaged-read runs were on Google AI Ultra. At 1568px, `8on16-bw` (`196x98`) stays legible (0.910 `bench_tool`, 0.886–0.924 real archives), so Hydrogen retains dense foveation at its default while regular-grid 2048px overrides stay in `256x93` instead of foveating into `256x128`.

**Tradeoff:** 1568px holds fewer characters per frame than 2048px (e.g., 6 regular frames vs 3 on the `bench_tool` fixture).

Related: #22388

## Testing

- Verified overflowing Hydrogen archives in `packages/snapcompact/test/snapcompact.test.ts`: default 1568px renders `196x71` + `196x98`; an explicit `8on22-bw@2048` override renders `256x93` only; `gemini-4-hydrogen-us/gemini-4-neon` and `acme-hydrogen/gemini-4-neon` stay 2048px.
- `bun run gen:compat`, `bun check`, and `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/agent-session-snapcompact-reader.test.ts` (2,047 passed, 0 failed).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
