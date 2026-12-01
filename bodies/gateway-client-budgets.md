## What

I wanted someone else on my gateway to be able to use the accounts already behind it without being able to run up a runaway cost, so a client token can now carry spend budgets.

A client entry in `omp auth-gateway serve --clients` (the client tokens from #15900) takes an optional `budgets` list. Each budget is a dollar limit per rolling window, optionally narrowed to model grants in the `models` syntax:

```json
"guest": {
  "tokenSha256": "<hex SHA-256 of the guest's token>",
  "budgets": [
    { "usd": 25, "window": "5h" },
    { "usd": 150, "window": "7d" },
    { "usd": 5, "window": "5h", "models": ["anthropic/*"] }
  ]
}
```

| | Behavior |
|---|---|
| Unit | The dollars the gateway already computes per settled request: catalog price for tokens, the upstream's reported cost for images, video and Spotlight. A request with no cost, such as one to a model the catalog prices at zero, is not metered. |
| Used up | A request the budget covers gets `429 rate_limit_error` in the route's own error format, before any credential lookup, with `Retry-After` set to when enough spend ages out of the window. Polling or downloading a video job already submitted still works. |
| Overshoot | Nothing is reserved before a request runs: requests admitted while the budget had room finish and count, so concurrent requests can take it past the limit by what they cost together. |
| Kept | Spend is stored per client name in `<clients file>.spend.db` (SQLite, created once a client has a budget). Rotating the token, editing a limit or restarting the gateway does not refill it. |
| Visible | `GET /v1/budgets` shows a client token its own budgets (limit, window, spent, `freesAt` while used up) and the gateway token every client's. Using up a budget logs one line naming the client and budget. |
| Unchanged | The gateway token, and clients without `budgets`. For library callers, `recordGatewayUsage` now takes `{ storage, client }` (a Breaking Changes entry). |

Non-goals: per-caller shares of a provider's own usage windows (reported per account), a management API, a reset command.

## Why

The client tokens from #15900 limit a caller to models and accounts, but a token allowed to use an account can still drain it; that PR left quotas out on purpose. #15901 proposed an operator hook for an outside meter and was closed by its author. The dollar cost per request is the one per-caller measure the gateway already has, so budgets meter that. Reserving an estimate up front would bound the concurrent overshoot, at the price of guessing each request's cost before it runs; this PR does not.

**Maintainer decision:** should the gateway meter and enforce per-client spend itself, in catalog dollars, instead of leaving it to an outside meter?

Related: #5098, #15901, #18406 (gateway-side fallback that retries `429`).

Reading order: `clients.ts` (`Budget`, `ClientScope.budgetRefusal`, `recordSpend`), `spend-ledger.ts`, `dispatch.ts` (`resolveGatewayApiKey`, `recordGatewayUsage`), `server.ts` (`/v1/budgets`).

## Testing

Live on macOS, gateway from this branch on a loopback port, one client with `{ "usd": 0.01, "window": "5h", "models": ["anthropic/claude-haiku-5-5"] }`, real Haiku 5.5 requests of about $0.00075 each:

- Requests 1 to 14 got `200`; the 15th got `429` with `Retry-After: 17868`. Spend at refusal was $0.0104325: the last admitted request went over by $0.0004.
- After a restart the client was still refused on `/v1/chat/completions` and `/v1/messages`: `Client guest has used up its budget of $0.01 per 5h on anthropic/claude-haiku-5-5; it frees at 2026-12-01T05:37:32.538Z`. The gateway token and an unbudgeted client got `200`.
- omp pointed at the gateway with that token printed the `429` with `retry-after-ms=17854000` and exited.
- `main` refuses the same file: `unknown field "budgets"`.

`bun test packages/ai/test/auth-gateway-clients.test.ts packages/ai/test/auth-gateway-spotlight.test.ts` passes. New cases: refusal on four chat routes with no credential lookup, ten $0.01 requests filling $0.10 exactly, the window ageing out, a narrowed budget, spend kept across rotation, restart and a raised limit, Spotlight's reported cost, six malformed budgets. With the check removed from `resolveGatewayApiKey`, the chat-route budget cases fail.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
