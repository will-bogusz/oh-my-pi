## What

I couldn't find out afterwards why omp had moved my session to another Claude or Codex account, so now each move leaves one info line in the log naming the rule that caused it.

```
{"timestamp":"…","level":"info","pid":99527,"message":"Session OAuth account switched","sessionId":"d75be4a1-…","provider":"anthropic","model":"claude-mythos-5-2","reason":"blocked","fromCredentialId":1,"toCredentialId":2}
```

A session's first account and every request that stays put write nothing. The log is the whole change: no setting, event, RPC field or TUI line, and routing picks the same account as before.

<details><summary>Reasons</summary>

| `reason` | The session left its account because |
|---|---|
| `blocked` | it was rate-limited, out of usage or already refused, here or in another session |
| `unavailable` | its token could not be refreshed for now, or it was tried first and could not serve |
| `model-unavailable` | its plan or discovered models are not confirmed to include the requested model |
| `idle` | the session sat past the provider's cache window, so the pool re-ranked |
| `reserve`, `reclaim`, `allowance-spent`, `service-tier` | that routing rule preferred another account |
| `auth-error`, `account-policy` | the provider rejected its token, or refused the account by policy |
| `accounts-changed` | a login was added, removed or disabled (a revoked grant included), which drops the provider's pins |
| `released`, `pinned` | its pin was released, or the user pinned another account |
| `concurrent-request` | another request moved the session while this one was choosing |

</details>

## Why

A move can cost a full prompt-cache write on the new account. On `main` the log never says which account a session moved to or why, and a dozen different rules can cause it, so the cause can't be recovered later. Saved-reset spends got the same kind of line in #19626.

- **The rule that decides supplies the reason.** The eviction check in `resolveOAuth` returned true or false and now returns which policy fired. The other reasons read the results selection already routed on, and code that drops a pin says why as it drops it.
- **Credential ids, not emails.** The `/logout` picker shows which account each id is, as `oauth #1`.
- **Limits.** Moves between an OAuth account and an API key are not logged. `released` covers `/session unpin`, and with `retry.usageAwareFallback` on (off by default) also an account left for its reserve or spent quota.

Supersedes #19623, which also added an RPC event, SDK types and a TUI line.

## Testing

- New cases in `auth-storage-account-reclaim.test.ts` move a session by reserve, a usage limit, a pinned account running out, idling and a rejected token. Each expects exactly one line with its reason and both ids, and none while the session stays. All five fail with the source change reverted.
- Routing is unchanged: 600 random sequences of usage changes, limits, 401s, pins, releases, idle gaps and refresh failures served the same accounts on `main` and here. Each of the 3,750 moves had a line with a reason; `main` wrote none.
- The `packages/ai` auth, credential, Codex and OAuth suites pass (1,497 tests).
- Lint, format and `check:types` pass for `packages/ai`. `bun check` is unticked because its `check:rs` and `check:defaults` steps were not run; the diff has no Rust.
- Not run: a live session hitting a real limit.

Review first: `automaticPinEviction` in `select.ts`, where a `some()` became a loop so it can return the rule.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
