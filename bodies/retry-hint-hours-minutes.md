## What

I was checking our fallbacks for Devin's per-model rate limit, and omp only reads the hours out of "reset in 9 hours 45 minutes", so the model's block ends up to 59 minutes before Devin's reset.

A rate-limit reset written out as hours and minutes now counts the minutes. That relative hint is what omp blocks the refused model or login for, and what a session waits on or reports as `Provider requested Nms wait`.

| Reset text | `main` | This PR |
|---|---|---|
| `will reset in 9 hours 45 minutes (at Dec 3 05:01 UTC)` | 9 h | 9 h 45 min |
| `will reset in 2 hours 42 minutes (at 01:00 UTC)` | 2 h | 2 h 42 min |
| `will reset in 24 hours 23 minutes` | 24 h | 24 h 23 min |
| `will reset in 1 hour 1 minute` | 1 h | 1 h 1 min |
| `will reset in 57 minutes` | 57 min | 57 min |

`extractRetryHint` (`packages/utils/src/fetch-retry.ts`) already added the trailing minutes of OpenCode Go's `Resets in 2hr 15min`; that compound pattern now also takes `hour`/`hours`/`h` and `minute`/`minutes`/`m`. Rotation, one-shot retries and turn recovery read it through `extractProviderRetryHint`, and the shared fetch retry calls it directly. Nothing becomes removable: the single-unit pattern still reads `57 minutes` and `3 days`.

Non-goals: the absolute `(at Dec 3 05:01 UTC)` stamp stays unread (no year, sometimes no date, and nothing consults it today), and how long a model-scoped block lasts beyond the stated reset is unchanged.

## Why

Devin states its per-model limit as `You have reached the rate limit for this model. ... Your limit will reset in 9 hours 45 minutes (at Dec 3 05:01 UTC).` On 2026-12-02 a refusal at 19:14:43 UTC left a `model-limit:gemini-4-neon` block ending 04:14:43, while Devin went on refusing with reset 05:01. Any session that waits out that block, or that fell back and later returns to the model, sends again before Devin's reset and is refused again.

## Testing

- `packages/ai/test/devin-model-rate-limit.test.ts` rotates a login on Devin's `20 hours 2 minutes` refusal under a frozen clock and checks the model block's length: 1202 minutes here; with the `fetch-retry.ts` change reverted it fails with 1200. The OpenCode Go (`2hr 15min`, `45min`) and Cloud Code (`71h48m47s`) rows in `packages/utils/test/fetch-retry.test.ts` still pass.
- `bun test packages/utils/test/fetch-retry.test.ts packages/ai/test/extract-retry-hint.test.ts packages/ai/test/devin-model-rate-limit.test.ts packages/ai/test/devin-trailer-evidence.test.ts packages/ai/test/rate-limit-utils.test.ts`: 359 pass. `bun check` was not run; oxlint and oxfmt pass on the changed files.
- Live on `devin/gemini-4-neon` while Devin refused it on two logins (the trace records zero usage): this branch at 21:43:32 UTC got `reset in 7 hours 16 minutes (at Dec 3 05:01 UTC)` and stored a block until 04:59:32, inside the minute Devin rounds to. The other login's block, stored at 21:34:39 by released omp from `reset in 7 hours ...`, ends at 04:34:39, and that run's reported wait followed it (`Retry requires 24667903ms wait`, 6 h 51 min): a wait follows the earliest sibling block, so it is right once each block comes from this parser.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
