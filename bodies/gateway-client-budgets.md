## What

I wanted someone else on my gateway to be able to use the accounts already behind it without being able to run up a runaway cost, so a client token can now carry spend budgets.

A client entry in `omp auth-gateway serve --clients` (the client tokens from #15900) takes an optional `budgets` list, each a dollar limit per rolling window:

```json
"guest": {
  "tokenSha256": "<hex SHA-256 of the guest's token>",
  "models": ["anthropic/claude-haiku-5-5"],
  "budgets": [{ "usd": 25, "window": "5h" }, { "usd": 150, "window": "7d" }]
}
```

| | Behavior |
|---|---|
| Spend | The cost the gateway already computes for each settled request: catalog price for tokens, the upstream's reported cost for images and Spotlight. A request the gateway computes no cost for is not metered: a model the catalog prices at zero, and today duration-priced transcription and xAI image responses; `models` keeps a client off expensive models. Speech wires report no cost and a video job's cost settles after its submit, outside any request, so a budgeted client gets `403` from `POST /v1/audio/speech` and `POST /v1/videos`. |
| Used up | Every other `POST` from the client gets `429 rate_limit_error`, in the route's error format, before any credential lookup, with `Retry-After` set to when enough spend ages out of the window. Reads stay open. |
| Overshoot | Nothing is reserved before a request runs: requests admitted while the budget had room finish and count, so concurrent requests can take it past the limit by what they cost together. A spend the ledger fails to write is logged and not counted. |
| Kept | Spend is stored per client name in `<clients file>.spend.db` (SQLite, created once a client has a budget). A new token, an edited limit or a restart does not refill it. |
| Visible | `GET /v1/budgets` shows a client token its own budgets (limit, window, spent, `freesAt` while used up) and the gateway token every client's. Using up a budget logs a line naming the client and budget. |
| Unchanged | The gateway token, clients without `budgets`, and existing callers of the exported gateway functions (the new parameters are optional). |

Non-goals: budgets per model (a follow-up if someone needs one), a share of a provider's own usage windows per caller (providers report those per account), a management API.

## Why

The client tokens from #15900 limit a caller to models and accounts, but a token allowed to use an account can still drain it; that PR left quotas out on purpose. #15901 proposed an operator hook for an outside meter and was closed by its author. The cost per request is the one per-caller measure the gateway already has, so budgets meter that, and refuse at the router so one check covers every route that can spend.

**Maintainer decision:** should the gateway meter and enforce per-client spend itself, in dollars, instead of leaving it to an outside meter?

Related: #5098, #15901, #18406 (gateway-side fallback that retries `429`).

Reading order: `clients.ts` (`ClientScope.budgetRefusal`, `recordSpend`), `spend-ledger.ts`, then the refusal in `createAuthGatewayRouter` and `/v1/budgets` in `startAuthGateway` (`server.ts`).

## Testing

Live on macOS at this head (7083b3f), gateway on a loopback port, one client with `{ "usd": 0.005, "window": "5h" }`, real Haiku 5.5 requests of about $0.00075 each:

- Requests 1 to 7 got `200`; the 8th got `429` with `Retry-After: 17938` and `Client guest has used up its budget of $0.005 per 5h; it frees at 2026-12-01T07:22:44.648Z`. Spend at refusal was $0.0052815: the last admitted request went over by $0.0003. Its speech request got `403`; the gateway logged the crossing once.
- After a restart the client was still refused (`429`, `Retry-After: 17930`), while the gateway token and an unbudgeted client got `200`.
- `main` refuses the same file: `unknown field "budgets"`.

`bun test packages/ai/test/auth-gateway-clients.test.ts packages/ai/test/auth-gateway-spotlight.test.ts packages/ai/test/auth-gateway-video.test.ts packages/ai/test/auth-gateway-speech.test.ts` passes. New cases: refusal on four chat routes with no credential lookup, ten $0.01 requests filling $0.10 exactly, the window ageing out, spend kept across rotation, restart and a raised limit, a request settling after shutdown still counted, Spotlight's reported cost, a budgeted client's speech and video submits refused before any upstream call, five malformed budgets. With the router check removed, the three budget-refusal cases fail.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)

