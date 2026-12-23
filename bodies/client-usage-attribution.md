## What

When a few people or tools share the accounts behind one gateway, `omp usage clients` couldn't tell me who spent what on which account, so I made it record both. Here is one laptop using `sam`'s token and the main gateway token:

```
app  client  provider   account                        requests  ...
ide  —       anthropic  email:b@example.com|org:org-b         1
ide  sam     anthropic  email:b@example.com|org:org-b         1
```

| | Before | Now |
| --- | --- | --- |
| Which account served a request | not recorded | `account`, for requests through a gateway and for `omp` running directly against a broker |
| Whose gateway token sent it | only in the gateway's log, without tokens or cost | `client` |
| `omp usage clients` | one row per app and provider | those rows split by client and account when either is known |
| `omp usage clients --redact` | had no account to hide | masks the account |

> **Gateway context.** The auth broker holds the logins and keeps the usage record. An auth-gateway serves models from those logins, and its `--clients` file can give each person or tool a named token.

`GET /v1/usage/clients` and `omp usage clients --json` keep their one total per app and provider, and each total gains an optional `sources` list with the split. This only records usage: it adds no limits, pacing or alerts.

## Why

- **The client name comes from the token.** Install, hostname and app are headers any caller can set. The new name is the one the gateway authenticated, and no header can change it.
- **The account is the one that finished the request.** If the first account is out of quota and the gateway moves to another, the usage goes to the second. A System One judgment split into parallel chunks reports one total, credited to the last account it moved to.
- **The account is stored as its identity key**, the same string `omp usage accounts` prints and the clients file uses. API keys have none, so their rows leave `account` empty.
- **Older brokers keep working.** Brokers before 19.0 reject a report that has `client`, and the gateway then stops reporting until it restarts. So `client` is sent only to a broker that states its version in its responses (19.4.5 and later).

Usage recorded before this has neither field.

Related: #23871 and #23887 show a gateway's accounts to its callers; neither records them with the usage.

Review first: `resolveClientIdentity` (where the name is set), then `recordGatewayUsage` and its callers (which account is credited), then `recordClientUsage` (the 5-minute rows).

## Testing

- Ran a real broker, a gateway with a `sam` token and `omp -p` against a stand-in Anthropic server that answers 429 for the first account. Every request finished on the second account and was recorded there. A forged `x-omp-client` header was ignored. The example above is from that run.
- `main`'s broker accepts a report with both fields. v18.22.2 rejects `client` and accepts `account`.
- New tests cover the gateway path after a rotation (streaming and not), a non-chat route, separate rows within one 5-minute bucket, totals staying whole, an older broker, and `--redact`. All of them fail with the source change reverted.
- `bun run check:ts` passes, as do the auth and usage tests in `packages/ai` and `packages/coding-agent`. No Rust changed, so the Rust checks were not run.

`bun test packages/ai/test/auth-gateway-clients.test.ts packages/ai/test/auth-storage-usage-history.test.ts`

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
