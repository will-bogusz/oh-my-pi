## What

I made the auth-gateway pass on how long to wait when a provider rate-limits a chat request, because clients were getting a bare 429 and had to guess when to come back.

A non-streaming request to `/v1/chat/completions`, `/v1/messages`, `/v1/responses` or `/v1/pi/stream` now gets `Retry-After` in whole seconds with its `429`:

| The provider answered 429 with | `main` | This PR |
|---|---|---|
| `Retry-After: 3600` | no header | `Retry-After: 3600` |
| `retry-after-ms: 90500` | no header | `Retry-After: 91` |
| "Please try again in 20s", no header | no header | `Retry-After: 20` |
| no wait at all | no header | no header |

Error bodies and status codes are unchanged.

**Beyond the chat routes:** `retry-after` joins the gateway's CORS expose list, which is shared by every route. Browser code can now also read the `Retry-After` that Spotlight already forwards; on `main` it can read neither.

**Not covered:** a streaming request has already been answered `200` when the provider refuses it, so it gets no header and its error event is the same as on `main`. Image, speech, embedding and other non-chat routes don't gain the header.

## Why

The gateway already knew the wait. It arrived as text at the end of the error message (`retry-after-ms=3600000`), which only omp reads. Standard clients look for the header.

- **Same reading as account rotation.** The wait comes from `extractProviderRetryHint`, which the gateway's credential rotation already uses to decide how long to rest an account. This PR doesn't change how it picks between several hints in one error.
- **Nothing is guessed.** With no wait from the provider, a wait of zero, or one too large to write as a whole number, there is no header and clients keep their own backoff.
- **Only on 429.** A 503 with a wait still gets no `Retry-After`, as on `main`.

Related: #21223, which sends `Retry-After` for a different refusal, the gateway's own per-client reserve.

## Testing

A gateway running the real OpenAI and Anthropic provider code was sent each 429 in the table from a stubbed upstream, on `main` and on this branch. All four routes gave the results shown for both providers. A streaming request returned `200` without the header on both.

The new cases in `auth-gateway-response-headers.test.ts` cover a wait, no wait, and a provider stream that throws a 429, a 503, or a 429 whose error also holds request text naming a different wait. With the source change reverted, the three that expect a header fail.

```sh
cd packages/ai && bun test test/auth-gateway-response-headers.test.ts
```

`bun run check:ts` and all `packages/ai/test/auth-gateway*.test.ts` files pass on Bun 1.5.0. `bun check` is unticked because its Rust half was not run; no Rust changed.

Review `turnErrorResponse` in `packages/ai/src/auth-gateway/server.ts` first; both non-streaming failure paths go through it.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
