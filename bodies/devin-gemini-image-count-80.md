## What

I raised the image count for Gemini 4 Carbon, Hydrogen and Neon on Devin's own host from 60 to 80 per request, so a snapcompact archive on 1568 px pages is no longer cut short by the count.

#21623 put Carbon and Hydrogen on Devin on 1568 px pages, which they read back far more exactly; 60 images then hold less history than 2048 px pages did. A real compaction of a 1.32M-character coding history at default budgets, nothing sent:

| Gemini 4 Carbon or Hydrogen on Devin | pages | frame bytes | history kept |
|---|---|---|---|
| `main` before #21623 (2048 px, 60 images) | 41 | 11.9 MB | all 1.32M |
| `main` (1568 px, 60 images) | 60 | 10.2 MB | 1.13M (192k dropped) |
| this PR (1568 px, 80 images) | 70 | 11.9 MB | all 1.32M |

This archive fits in 70 pages at 11.9 MB, under the unchanged 12 MB frame byte budget, so it never reaches 80. Neon stays on 2048 px pages (41) on `main`; #21880 puts it on 1568 px pages, where it draws the same 60 pages as Carbon so the same 70 apply (same frames, same text).

It is one rule in `providers/devin.kdl`: `official-image-count-budget 80` for those three lines and their effort uids on Devin's own endpoint. Other Gemini lines (Flash, Pro, Argon) were not tried past 60 and keep it, as do other Devin models; Claude keeps 20, a custom base URL 40.

## Why

Devin's own host accepted 80 snapcompact frames of Gemini 4 Hydrogen and Neon in one request, and 72 of Carbon (the largest tried); 60 is not a limit we measured there.

Each frame bills a flat ~1,089 tokens, so a full 70-page archive costs ~76k input tokens against ~65k at 60. Screenshots and imaged tool results share the 80; the byte budget still clamps them.

Limits: an enterprise account whose sign-in reroutes chat to another server gets 80 there, as it already gets 60; that server was not measured.

Non-goals: going past 80, where snapcompact's own `MAX_FRAMES_DEFAULT` binds as well.

## Testing

- The compaction above, through `session.compact` with snapcompact, on `main` and here: Carbon and Hydrogen 60 → 70 pages, 192k dropped → none.
- `agent-session-snapcompact-budget.test.ts`: a compaction on Devin's own host plans up to 80 Gemini frames; with the rule reverted, 60.
- `provider-image-budget.test.ts`: Gemini on Devin keeps the newest 80 images (fails with the rule reverted); Gemini Flash and GPT on Devin keep 60, Claude 20, a gateway 40.
- `bun test packages/catalog/test packages/snapcompact/test` plus both files above: 2,083 pass.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
