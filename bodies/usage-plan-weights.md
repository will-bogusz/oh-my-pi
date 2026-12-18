## What

right now if I have 2 accounts loaded with anthropic for example, and one is the $200/mo plan, and one is the $20 plan, their combined usage is displayed as equal. like it will show 55% used if the $20/mo plan is fully used even if the $200 is practically untouched, even though they contain wildly different amounts? wondering if there is some sort of way to roughly weight them so that the combined usage value shown is at least a bit more accurate?

With a Pro account at 95% of its week and a Max 20x account at 21%, the Anthropic card in `/usage` went from 42% left to 72% left.

| Surface, Claude 7 Day | `main` | this PR |
|---|---|---|
| `/usage` Anthropic card | 42% left | 72% left |
| `/usage` details | 42% free | 72.3% free |
| `omp usage` capacity line, and `capacity` in `--json` | 1.16/2 accounts used | 0.55/2 accounts used |

- **`plan-capacity`**, a new runtime rule in `behavior.kdl`: the usage a plan includes on one usage limit, as a multiple of the provider's base plan. Five Anthropic rows.
- **`poolUsage`** in `session/usage-display.ts`, the one place accounts are combined. Accounts on different plans count by their plan's multiple when every account in the pool has one. Any other pool is summed exactly as on `main`.

Not in this PR: other providers, the stats dashboard, per-account rows, credential selection.

## Why

Every view that combines a provider's accounts averaged their percentages, which is only right when the accounts are the same size.

- **Published multiples only.** Anthropic lists [Max](https://support.claude.com/en/articles/11049741) as 5x Pro per five hours and per week, and [Ultra](https://support.claude.com/en/articles/17728952) (the former Max 20x, still reported as tier `max_20x`) as 10x Pro per week. A pool with any plan or limit that has no row stays an equal mean: Team and Enterprise seats, the Fable weekly cap, Ultra's five-hour limit.
- **Derived when a view pools, not stored on the limit.** The report carries the plan label once the profile lookup has answered. A stored weight would be dropped each time limits are rebuilt from rate-limit headers.
- **In KDL, as provider policy.** When Anthropic resizes a plan the pooled figure is off until one row changes. An unknown plan label falls back to the mean.

**Review first:** `omp usage`'s capacity line keeps its accounts'-worth unit. With unequal plans one account's worth is the pool's average account, so `0.55/2` is 28% of the pooled week.

## Testing

- Ran `/usage` (cards, then `d` for details) and `omp usage --provider anthropic` from `main` and this branch on two live accounts, Pro at 95% and Max 20x at 21% of the week. The table is what each printed. Codex's line, with no listed plan, printed the same on both.
- New `coding-agent` tests: a Pro and a Max 20x account weight their shared week but not the five-hour window. The CLI reads that pair as 0.445 of 2 accounts used, keeps a Team seat beside a Max 20x account at `main`'s 1.10, and still prints `0.21/3` for three equal accounts summing to 0.215. With the source change reverted the two weighted cases fail.
- `bun check` passes.
- Not run: the native Tern dashboard. Its offscreen harness starts signed out, and it draws the same card model.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
