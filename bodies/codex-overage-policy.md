## What

> like on my openai pro plan I have 0 usage remaining right now, but it burns through credits as a fallback … and would be nice if we could decide fallback routing based on that

A Codex account can keep answering on purchased credits after its included usage runs out. You can now tell omp to skip that account or ask before spending. The default stays `allow`.

This belongs on the account. `retry.fallbackChains` picks the next model; it can't tell two subscriptions for the same model apart.

```yaml
auth:
  accountPolicies:
    - provider: openai-codex
      account: { email: me@example.com }
      overage: ask        # allow (default) | never | ask
      creditFloor: 50     # optional: require a reported balance above 50
```

| When the next request would spend credits | `main` | This PR |
|---|---|---|
| `allow`, no floor | Can spend | Same |
| `never` | Can spend | Skips the account, even if pinned |
| `ask`, interactive | Can spend | Asks before spending. Approval lasts for the session; a decline doesn't. |
| `ask`, subagent, print mode or gateway | Can spend | Skips the account because it can't ask |
| Finite balance at or below the floor, or missing | Can spend | Skips the account before asking |

An eligible account with included usage can serve without a prompt. If no account or configured fallback can serve, omp explains why it sent nothing. The gateway returns HTTP 429 when the policy rules out every account.

**This is a check before sending, not a hard spending cap.** A request can cross the floor or finish after included usage runs out. The policy doesn't change credit-billed seats or redeem saved resets.

## Why

A reserve percentage says how much quota to protect, not whether purchased credits may pay. Putting that choice on the account covers every model using it, including retries after a 429. Only an interactive session can ask, and it checks for a usable fallback before prompting.

With `never`, `ask` or a floor, omp waits for a due usage refresh if it can't tell who pays. If the answer is still unknown, it skips the account. This matters with older brokers that report a spent plan as usable without saying why.

Review first: `creditSpendState` and `#creditPolicyAllows` in `packages/ai/src/auth/select.ts`, then `#approveCreditSpendForPrompt` in `agent-session.ts`.

This carries forward #16290's rule to skip a withheld account on every selection pass, with attribution. Related: #20473, #14134, #21223.

## Testing

With an isolated login and simulated Codex endpoint, the CLI sent requests by default. `never`, noninteractive `ask` and declining in the terminal sent none. Approval let the request and retries through without a second prompt.

A loopback broker served a spent plan with complete, partial and legacy reports. Noninteractive `ask` and `never` skipped it in all three cases; unrestricted `allow` still selected it. 171 tests passed across five files.

<details><summary>Reproduce the focused tests from the repo root</summary>

```sh
bun test \
  packages/ai/test/{auth-storage-credit-policy,auth-storage-codex-selection,auth-gateway-classify-error,openai-codex-usage}.test.ts \
  packages/coding-agent/test/agent-session-credit-spend.test.ts
```

</details>

Full `bun check` not run. Package typechecks reported only the existing `session-move-notice.ts` error on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
