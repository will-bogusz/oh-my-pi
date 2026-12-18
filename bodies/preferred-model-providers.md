## What

I run Astra on my Codex plan and let it fall back to another provider when the plan runs low, and omp should come back to Codex by itself once the plan resets instead of staying on the fallback until I re-pick it.

With `retry.usageAwareFallback` on, a session the usage preflight moved to a fallback now returns to the model it left (a `/switch` pick or a role model) once that model's usage reads healthy again, and says what it stands in for meanwhile.

| | `main` | this PR |
|---|---|---|
| Left model's quota recovers | stays on the fallback until you pick a model | returns at the next prompt, with a "Back on …: its usage recovered." notice |
| When it looks | never | not before the earliest reset the accounts reported, then at the existing restore points |
| `/switch` picker head (terminal and Tern), `/switch` and `/model` with no arguments | generic hint, current model only | "Standing in for openai-codex/gpt-6.3-astra while its usage is low; switches back once it recovers (reset in 3m17s)" |
| Fallback warning | reason only | adds "The session returns to it once its usage recovers." when it will |
| Picking any row while it stands in, `/new`, `/resume` | the fallback stays | unchanged: the episode ends there |

`retry.fallbackRevertPolicy: never` keeps today's behaviour. Non-goals: no new setting, no status-line change (#20260 adds the fallback marker there), no change to error-driven fallbacks, no usage polling between prompts, nothing about paid credits, and no mirroring to a focused remote or peer agent's picker.

## Why

The preflight applied its fallback pinned, and a pinned fallback never restores, so a session moved off a weekly-limited Codex plan stayed on the fallback until the user noticed. Error-driven fallbacks already come back under `cooldown-expiry`; the usage fallback never got a cooldown to expire, so it never qualified (the gap behind #17671).

The decision this asks for: usage fallbacks follow `retry.fallbackRevertPolicy` like every other fallback, instead of the pin they got when the preflight landed ("complete usage-aware fallback integration", `db97103c32d`), which gave no reason for it.

The return asks the same question the preflight asks, with the same reserve, and goes back only on `healthy`, so the preflight that follows keeps the model and the session does not swap back and forth. Reserve, depleted, unknown or a failed lookup keep the fallback and move the next check to the reset that answer reports. A startup role fallback holds the same way when it skipped the role's own model.

Reading order: `#maybeApplyUsageAwareFallback` (`turn-recovery.ts`) records a `UsageHold`; `#maybeRestoreRetryFallbackPrimary` gates on `#usageRecovered`; `preferredModel` feeds the picker and `outputCurrentModel`.

Related: #17671, #20260, #17204, #5017, #16532.

## Testing

`bun test test/agent-session-retry-fallback.test.ts test/sdk-model-selection.test.ts test/retry-fallback-reason.test.ts test/model-picker.test.ts` in `packages/coding-agent`: 318 pass. oxlint and oxfmt are clean; the type check reports one error, the same one `main` has in `session-move-notice.ts`.

Live, in a 170x48 tmux PTY with `retry.fallbackChains: {openai-codex/gpt-6.3-astra: [stencil/openai/gpt-6.3-astra]}` and an extension that stubs usage health (Codex depleted with a reset, then healthy) and aborts before every provider request, so no inference ran:

| Step | `main` (228372bd) | this PR |
|---|---|---|
| `/switch` to the Codex row, prompt | falls back to Stencil | same, and the warning says it returns |
| `/switch` picker | generic hint | "Standing in for openai-codex/gpt-6.3-astra …" |
| Prompt before the reset, Codex healthy | not run | Stencil, Codex not asked |
| Prompt after the reset, Codex healthy | Stencil | Codex at thinking High, notice shown |
| RPC `/switch`, `/model` after the fallback | `Current model: stencil/openai/gpt-6.3-astra` | adds the standing-in line |

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
