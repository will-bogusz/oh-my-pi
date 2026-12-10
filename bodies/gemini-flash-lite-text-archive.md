## What

I measured Gemini 3.5 Flash-Lite's snapcompact frame recall on Google AI Ultra and opted `gemini-3.5-flash-lite` into `snapcompact-text-archive #true` (`class "gemini" -> family "lite" -> revision ">=3.5 <3.6"`) so it receives compacted archives' kept text instead of image frames whenever kept source text is available.

## Why

On Google AI Ultra (`google-interactions`), Gemini 3.5 Flash-Lite suffers severe recall loss on snapcompact's 8px text frames across both real compacted archives and tool-output frames, even at 1568px, higher thinking effort, or `ultra_high` media resolution:

| Benchmark (`google-ai-ultra`) | Plain text | `8on22-bw@2048` | `8on22-bw@1568` | `8on16-bw@2048` |
|---|---:|---:|---:|---:|
| Real archives exact / IDs (n=158 / 36, effort `low`) | **0.835 / 1.000** (58,466 mean in-tok) | 0.019 / 0.000 (25,046 tok; `ultra_high`: 0.038) | 0.310 / 0.417 | 0.000 / 0.000 |
| Tool-output F1 / strict (n=100, effort `low`) | **0.932 / 0.900** | 0.276 / 0.220 (0.000 content strict) | 0.440 / 0.300 | 0.251 / 0.190 |
| Tool-output F1 / strict (n=100, effort `medium`) | **0.972 / 0.970** (19k thought) | 0.271 / 0.220 (70k thought, 21 abstentions) | 0.608 / 0.510 (59k thought) | – |

As a policy choice based on these Ultra measurements, the rule is scoped to `class "gemini" -> family "lite" -> revision ">=3.5 <3.6"` (matching DeepSeek V4.1 Flash's class-wide pattern) while leaving unmeasured lite revisions (`2.5`, `3.1`, future `3.6+`) on frames. Tradeoffs and boundaries: text archives cost ~2.3x more input tokens on the measured archives (58,466 vs 25,046 mean tokens), legacy archives without kept source text still fall back to frames, and over-budget text can trim its middle to fit the window share. Non-archive images stay images.

Related: #22388

## Testing

- Exercised the archive-reader request path in `packages/coding-agent/test/agent-session-snapcompact-reader.test.ts`: `main` sends 1 archive frame + 1 user image without the frame-only marker; HEAD sends 0 archive frames + 1 user image with the kept text marker.
- `bun run gen:compat`, `bun check`, and `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/agent-session-snapcompact-reader.test.ts` (2,046 passed, 0 failed).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
