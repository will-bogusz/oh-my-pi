## What

I lowered Gemini 4 Hydrogen's default snapcompact frame size from 2048px to 1568px across providers, because Hydrogen hits a sharp legibility cliff at 2048px that disappears at 1568px.

Recall (`2048px → 1568px`, effort `medium`): tool output `.800 → .970` strict (-47% thought tokens, -46% latency); real archives `.842 → .968` on Devin (`.694 → .944` on exact IDs) and `.842` 3rd-try → `.956` on Google AI Ultra (0 failed requests vs 4/15 across the 2048px arms); imaged `read` edits `29/40 → 37/40`.

| Model | Before | Now |
|---|---|---|
| Gemini 4 Hydrogen (all providers, including Devin effort UIDs) | 2048px frames (`256×93`) | 1568px frames (`196×71`, dense middle `196×98`) |
| Gemini 4 Hydrogen with explicit `8on22-bw@2048` override | 2048px (`256×93`, no `256×128`) | unchanged |
| Gemini 4 Neon and Carbon | 2048px frames (`256×93`) | unchanged |
| Namespace prefix containing "hydrogen" (`gemini-4-hydrogen-us/gemini-4-neon`) | 2048px frames | unchanged |

Non-goals: changing Neon or Carbon (both hold up well at 2048px), or opting Hydrogen into `snapcompact-image-reads`.

## Why

Commit `dd382abdbb0` set all Gemini 4 models to 2048px based on Gemini 4 Neon measurements (`bench_tool` F1 `.998`). Direct measurements confirm Neon holds at 2048px (`bench_tool` `.980` strict / `1.000` F1), while Hydrogen drops sharply at 2048px across all three benchmarks (`effort=medium`):

| Benchmark | `8on22-bw@2048` (before) | `8on22-bw@1568` (now) | `8on16-bw@1568` (dense middle) |
|---|---:|---:|---:|
| `bench_tool` strict / F1 (Ultra, n=100) | .800 / .905 (63.7k thought, 24.4s, 3 frames) | **.970 / 1.000** (33.8k thought, 13.2s, 6 frames) | .910 / .945 |
| Real archives exact / IDs (Ultra, n=158 / 36) | .538 / .583 (4/15 failed across 2048 arms; .842 / .778 on 3rd try) | **.956 / .917** (0 failed) | .886 / .889 |
| Real archives exact / IDs (Devin, n=158 / 36) | .842 / .694 | **.968 / .944** | .924 / .972 |
| Exact-first-edit `read` frames (Ultra, n=40, fixed glyphs) | 29/40 (vs 38/40 text) | **37/40** (0 indent/range errors) | - |

Archive recall was replicated on both Google AI Ultra and Devin: overall accuracy agreed within ±.038 on regular 2048px (after 3rd-attempt substitution on Ultra) and both 1568px arms (dense 2048px diverged -.065 overall / -.208 IDs even on answered archives); tool-output and imaged-read runs were on Ultra.

Decisions:
- Matched Hydrogen with explicit suffix patterns (`gemini-4-hydrogen`, `-low`/`-medium`/`-high`/`-xhigh`/`-1m`/`:batch`, and `*/...`) rather than trailing `*` wildcards so a provider prefix like `gemini-4-hydrogen-us/gemini-4-neon` never matches.
- Kept dense middle foveation active at 1568px (`snapcompact-dense-max-frame-size 1568`) because `8on16-bw@1568` (`196×98`) stays legible (`.910` tool output, `.886-.924` real archives).

Tradeoff: 1568px fits fewer characters per frame than 2048px (e.g. 6 regular frames vs 3 on `bench_tool`).

Related: #22388

## Testing

- `bun test packages/snapcompact/test/snapcompact.test.ts -t "Gemini 4 Hydrogen"`: Hydrogen resolves to 1568px across Google AI Ultra, Antigravity CLI, Google, Devin effort UIDs, and OpenRouter (failing on the parent branch, which gave 2048px); `gemini-4-hydrogen-us/gemini-4-neon` and `acme-hydrogen/gemini-4-neon` stay 2048px; overflowing Hydrogen archives render `196×71` + `196×98` at default 1568px and `256×93` only under an explicit `8on22-bw@2048` override.
- `bun run gen:compat`, `bun check`, and `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/agent-session-snapcompact-reader.test.ts` (2,047 passed, 0 failed).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
