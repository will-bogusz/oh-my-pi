## What

I want the people I share my subscriptions with to use them as they are without a runaway cost setup, and I think of their share as a slice of a 5-hour or 7-day window rather than dollars, so a gateway client token can now carry a `reservePct`.

`reservePct` on a client in `omp auth-gateway serve --clients` (the client tokens from #15900) is the share of each of its accounts' usage window the client is not served from. It means what an account policy's `reservePct` means, measured the same way from the provider's own usage report.

| | Behavior |
|---|---|
| A listed account is above the reserve | The client is served from it; its pin moves off an account that drops into reserve |
| None is | `429` in the route's own error format, before any upstream inference call, naming the client and reserve, with `Retry-After` at the earliest reset of a window holding one of them |
| Which reserve | The larger of the client's and the account's own (`accountPolicies`, else `retry.usageReservePct`); `0` makes the accounts' own reserves binding |
| Which windows | The ones account ranking reads for the requested model: a Fable request also reads the Fable weekly window |
| Can't be measured | An account with no usage report does not serve the client; `reservePct` without `accounts`, or on a provider with no usage reporting, rejects the file. A report is reused for about 5 minutes, and after a failed fetch the last good one (up to 24 hours old) counts; nothing is held back for requests in flight |
| Gateway token, clients without `reservePct` | Unchanged |

Two people on the owner's account and a spare:

```json
{
  "sam":   { "tokenSha256": "<sha256 of sam's token>", "reservePct": 61,
             "accounts": { "anthropic": ["email:owner@example.com|org:<org-a>"] } },
  "riley": { "tokenSha256": "<sha256 of riley's token>", "reservePct": 65,
             "accounts": { "anthropic": ["email:owner@example.com|org:<org-a>", "email:spare@example.com|org:<org-b>"] } }
}
```

With the owner's account at 63% of its week left (53% of the Fable week), Sam's Haiku request is served from it and Riley's goes to the spare (100% left). Sam asking for Fable gets:

```
$ curl -i $GATEWAY/v1/messages -H "Authorization: Bearer $SAM" \
    -d '{"model": "anthropic/claude-fable-5-2", ...}'
HTTP/1.1 429 Too Many Requests
Retry-After: 125718

{"type": "error", "error": {"type": "rate_limit_error", "message":
  "auth-gateway client sam: No anthropic account this session may use is measured above
   its usage reserve (61%, or the account's own reserve if larger); the earliest held
   window resets at 2026-12-02T14:00:00.083Z"}}
```

<picture>
  <source media="(min-width: 1244px) and (prefers-color-scheme: dark)" srcset="https://github.com/user-attachments/assets/63413285-1d53-40a4-8454-9e163a196399">
  <source media="(min-width: 1244px) and (prefers-color-scheme: light)" srcset="https://github.com/user-attachments/assets/121e61ba-a672-4fd0-89d2-63c04556333d">
  <source media="(prefers-color-scheme: dark)" width="440" srcset="https://github.com/user-attachments/assets/b35ec1fd-1b57-46de-8da6-714e892f47a8">
  <source media="(prefers-color-scheme: light)" width="440" srcset="https://github.com/user-attachments/assets/00ae3882-efba-40e7-869c-c58dc6afed67">
  <img width="780" alt="One Claude account's 7-day window from Nov 25: near empty until the Nov 25 reset, refilled to 100%, then drawn down by its owner to 63% by Dec 1. Replayed over the snapshots, a guest with reservePct 65 is refused before that reset and served after it. Live at Dec 1 03:05 UTC it got 429 with Retry-After 125718 s, which is the Dec 2 14:00 UTC reset, after which the replay serves it again." src="https://github.com/user-attachments/assets/121e61ba-a672-4fd0-89d2-63c04556333d" />
</picture>

## Why

A client token bound to an account can drain it: an account policy's `reservePct` only ranks the account last. #21211 capped guests in dollars at catalog price, but many models and routes have no price to meter, and operators allot by share of a usage window. It reuses the remaining-quota measure selection already has.

**Maintainer decision:** should a client token's reserve be a hard stop at the gateway, refusing the client once every account it may use is inside it?

Related: #15900, #21211 (superseded by this), #19700 (per-limit account reserves), #15901.

Reading order: `CredentialSelector.#rankOAuthSelections` (`hardReservePct`), `reserveResetAtMs`, `SessionAffinity.restrict`, then `ClientScope` and `AuthGatewayClientTable.set` (`clients.ts`) and the refusal in `resolveGatewayProviderKey` (`dispatch.ts`).

## Testing

Live, gateway from this branch, two real Claude accounts:

| Caller | Reserve, accounts | Result |
|---|---|---|
| sam, Haiku 4.5 | 61%, owner's | `200` from the owner's account |
| sam, Fable 5.2 | 61%, owner's | `429`, `Retry-After: 125718` (the reset, to the second) |
| riley, Haiku 4.5 | 65%, both | `200` from the spare |
| solo, Haiku 4.5 | 65%, owner's | `429`, same `Retry-After` |
| gateway token | none | `200` from the owner's account |

`reservePct` without an account, or on `stencil`, stops `serve` at load. `bun run check:ts` passes; no Rust changed.

New cases in `packages/ai/test/auth-gateway-clients.test.ts` (30 pass): a pin moving off an account in reserve; `429` with the earliest window's `Retry-After`, no upstream call, gateway token served; an account's own larger reserve; an unreported account; load rejections. Reverting `select.ts` fails the first two.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
