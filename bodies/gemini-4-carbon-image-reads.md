## What

I benchmarked exact first-try edits from imaged `read` results on Google AI Ultra (`google-interactions`) and opted Google AI Ultra's `gemini-4-carbon` into `snapcompact-image-reads #true` (`class "gemini" -> on "google-ai-ultra" -> on-api "google-interactions" -> models "gemini-4-carbon"`).

## Why

Following the same exact-first-edit bar used for Opus 5.5 (frames within 1/40 of text), we evaluated 40 real-repo ranged `read` tasks (46k–76k chars: deep-tab, space-indented, punctuation-dense, and frame-boundary/`[0]` probes) on `google-ai-ultra` (`google-interactions`) at effort `medium` with `8on22-bw@2048` frames:

| Model | Text | Imaged `read` frames (glyph-corrected) | Gap / 40 | Mean input tok (text → frames) |
|---|---:|---:|---:|---:|
| **gemini-4-carbon** (2 runs, n=80) | **79/80** (40, 39) | **77/80** (38, 39) | **1.0** | 22,637 → 3,941 (**−82.6%**) |
| gemini-4-neon (2 runs, n=80) | 77/80 (39, 38) | 72/80 (37, 35) | 2.5 | 22,637 → 3,941 |
| gemini-4-hydrogen (1 run, n=40) | 38/40 | 29/40 | 9.0 | 22,637 → 3,941 |

- Carbon scored 35/36 across 3 glyph-corrected frame runs on deep tabs with zero `[»N]`/`[·N]`/`[0]` bracket leaks, **38/40** in its one full run on shipping macOS frames at 2048px, and **39/40** in a separate glyph-corrected run at 1568px, saving 18,696 input tokens (82.6%) per read.
- Neon missed the strict first-try bar (6 of 8 misses were safe narrow re-reads) and Hydrogen failed at 2048px, so both stay opted out.
- Scoped strictly to `on "google-ai-ultra" -> on-api "google-interactions" -> models "gemini-4-carbon"` so custom adapter overlays on the same provider/id and unmeasured routes (such as `antigravity-cli` ACP/MCP or `devin`) stay opted out until validated on their transports.

Related: #22388, #22390

## Testing

- Exercised `SnapcompactInlineTransformer` in `packages/coding-agent/test/snapcompact-inline.test.ts` (`google-ai-ultra/gemini-4-carbon` images large `read` results where `main` leaves them text; `gemini-4-neon` and `acme-carbon/gemini-4-neon` stay text), and verified in `packages/catalog/test/gemini-4-carbon-image-reads.test.ts` that non-Interactions adapters and unmeasured hosts (`antigravity-cli`, `devin`) stay opted out.
- `bun run gen:compat`, `bun check`, and `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/snapcompact-inline.test.ts` (2,051 passed, 0 failed).

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
