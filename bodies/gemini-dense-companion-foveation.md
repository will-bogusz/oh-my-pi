## What

I measured Gemini 4's foveated dense-middle layout (`8on16-bw@2048`) across Google AI Ultra and Devin and added a catalog `snapcompact-dense-max-frame-size` axis set to `1568` for `class "gemini"` so default overflowing 2048px Gemini archives keep their middle frames in `8on22-bw` (`256x93`) instead of dropping into unreadable `8on16-bw` (`256x128`) grids, while smaller Gemini frames (<= 1568px) keep dense foveation and user-selected main grids are still respected. The session render cache is also keyed on the effective dense shape so readers with the same primary shape (`8on22-bw@2048`) and different dense cutoffs (e.g., Gemma vs Gemini) cannot share incompatible renders.

## Why

Gemini 3+ bills a fixed ~1,089–1,120 tokens per default-resolution frame across the measured frame sizes, and `classes/gemini.kdl` already notes `8on16-bw` at 2048px exhausts reasoning. However, `denseCompanion()` unconditionally fell back to `8on16-bw`, silently drawing overflowing 2048px Gemini middle frames in `256x128` (32,768 chars/frame).

Measured at `effort=medium` (`bench_tool` on `google-ai-ultra`; real archives on `google-ai-ultra` and `devin`):

| Model | `bench_tool` strict on Ultra (`8on22@2048` → `8on16@2048`, n=100) | Real archives exact (`8on22@2048` → `8on16@2048`, n=158 / 36 IDs) |
|---|---|---|
| gemini-4-neon | 0.980 → **0.770** (−0.210, paired permutation across 10 reqs p = 0.0059; thought 49k → 75k) | ultra: 0.930 (0.861 IDs) → **0.690 (0.500 IDs)**; devin: 0.943 → **0.709** |
| gemini-4-carbon | 0.930 → **0.650** (2/10 timed out at 90s; 1/10 at 300s) | ultra: 0.924 (0.722 IDs) → **0.259 (0.194 IDs)** (hit 65k thinking cap on 2/3 archives) |
| gemini-4-hydrogen | 0.800 → **0.650** (thought 70k) | ultra primary: 0.538 → **0.462** (answered subsets: 0.859 → 0.682; 3rd-try sensitivity: 0.842); devin: 0.842 → **0.677 (0.500 IDs)** |

At 1568px, `8on16-bw` (`196x98`) stays legible (Hydrogen `bench_tool` 0.910; real archives 0.886 Ultra / 0.924 Devin), so `snapcompact-dense-max-frame-size 1568` prevents the 2048px collapse across all Gemini hosts while preserving foveation at <=1568px and on Anthropic/OpenAI. Existing archives with `256x128` middle frames are recognized as out-of-shape and re-render when intact source text and budget are available.

**Tradeoff:** keeping 2048px middle frames in `256x93` instead of `256x128` reduces middle-frame capacity (in a 20,000-line, 10-frame 2048px reproduction, truncated chars rise from 491,520 to 523,776).

Related: #21880, #22388

## Testing

- Before/after reproduction on overflowing 2048px Gemini compaction: `main` emitted `256x93` + `256x128` on Google AI Ultra and OpenRouter; HEAD emits only `256x93` at 2048px, keeps `196x71` + `196x98` at 1568px, and isolates Gemma's cached `256x128` render from Gemini 4 Neon.
- `bun run gen:compat`, `bun check`, and `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/agent-session-snapcompact-reader.test.ts` (2,046 passed, 0 failed).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
