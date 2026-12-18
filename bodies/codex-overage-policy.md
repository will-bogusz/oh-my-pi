## What

like on my openai pro plan I have 0 usage remaining right now, but it burns through credits as a fallback … and would be nice if we could decide fallback routing based on that

When a Codex account's included usage runs out and it holds purchased credits, OMP keeps sending it requests and the credits pay, with nothing on screen saying so. This adds a per-account opt-in:

```yaml
auth:
  accountPolicies:
    - provider: openai-codex
      account: { email: me@example.com }
      overage: ask        # allow (default) | never | ask
      creditFloor: 50     # optional: keep at least this many credits
```

| Account on credits | `main` | this PR |
| --- | --- | --- |
| `overage: never` | spends credits | skipped; another account serves, or a clear error |
| `overage: ask`, interactive session | spends credits | one select prompt; approval holds for the session |
| `overage: ask`, subagent, print mode, gateway | spends credits | skipped (cannot ask); the gateway answers 429 |
| balance at or under `creditFloor`, or not reported | spends credits | skipped |
| report can't say who pays | spends credits | waits for a due refresh, then skipped |
| no policy | spends credits | unchanged |

When no account is left the request fails before anything is sent, e.g. `a@example.com has spent its included usage and its overage policy is "never". Nothing was sent. Included usage resets in 2d23h.` Accounts with included usage rank ahead of accounts on credits, an account the model's plan or a spent limit rules out is never asked about, and a withheld account is skipped in every pass, including as the session's chosen account and as a last resort.

Non-goals: providers whose reports carry no credit block (Claude extra usage, xAI on-demand); credit-billed seats, whose plan is the credits; redeeming saved resets; a hard billing cap (a request in flight when included usage runs out can still bill).

## Why

The usage report already says when credits pay (`UsageReport.credits.funding`), but nothing let a user say "not on credits" or "ask first". The gate sits in `CredentialSelector.tryOAuth`, which every resolve pass, pin and post-429 rotation goes through. `ask` is an `AuthApiKeyOptions.approveCreditSpend` callback that only the session's own request resolver passes, so probes and side calls never prompt; the prompt-time key check asks only after the missing-credential fallback chain finds no other model.

A model-level `@credits` rung (#14134) puts this in every model selector instead of on the account; a boolean `includedOnly` (#16290) has no ask or floor. This carries #16290's withhold-in-every-pass rule with credit.

Related: #20473, #16290, #14134, #21223.

Review first: `creditSpendState` and `#creditPolicyAllows` in `packages/ai/src/auth/select.ts`, then `#approveCreditSpendForPrompt` in `agent-session.ts`.

## Testing

Live: `omp` from this branch with an isolated agent dir, a fixture Codex login and a preload answering `chatgpt.com` with credits paying. No policy: requests go out. `never` and `ask` in print mode: the error above and zero requests. TUI with `ask`: "Don't spend credits" gives the error and zero requests; "Spend credits" sends, and its retries go out without a second prompt. With the gate disconnected, 10 of the 17 new routing tests fail.

<details><summary>Tests</summary>

- `bun test packages/ai/test/auth-storage-credit-policy.test.ts`: never, ask (no approver, declined, approved once), floor rows, fail-closed rows (no report, header-only snapshot), headers spending a window after an included verdict, a spent window reset since, included sibling first, plan-ineligible account never asked, explicit pin skipped, no policy unchanged.
- `bun test packages/coding-agent/test/agent-session-credit-spend.test.ts`: one prompt for concurrent requests, approval kept, decline asks again, `/new` asks again.
- `bun test packages/ai/test/auth-gateway-classify-error.test.ts`: the denial maps to 429.

</details>

Not run: `bun check`. Package typechecks of `ai` and `coding-agent` report only an existing error in `session-move-notice.ts`, which this PR does not touch.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
