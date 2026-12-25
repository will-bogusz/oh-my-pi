## What

I keep more than one login per provider, and omp was going back to a rate-limited one too early, so I made it read the whole wait the provider gives.

When a provider says "try again in 6m50s", omp now waits the whole 6m50s before using that login again.

omp could not read a compact wait such as `6m50s` after "try again in", and of days and hours it counted only the days. With two logins, each refused once:

| The refusal says | First login is out of rotation for, on `main` | This PR |
|---|---|---|
| `Please try again in 7m12s` (OpenAI) | 1 min | 7.2 min |
| `Please try again in 6m50.832s` (Groq) | 1 min | 6.8 min |
| `Please retry in 1h28m19s` (Gemini API key) | 1 min | 1 h 28 min |
| `resets in 9d 7h` (OpenCode Go) | 9 days | 9 days 7 h |
| `Resets in 2hr 15min` | 2 h 15 min | same |

Two minutes after the OpenAI, Groq or Gemini refusal, `main` gave the limited login to 4 of 6 new sessions. This PR gives it to none.

**With only one login,** such a wait now follows `retry.maxDelayMs` like any other. A wait under 5 minutes is slept out; a longer one stops the turn with the provider's message, or moves to a fallback model. `main` retried after about 0.5 s and 1 s, which a real limit refuses again.

## Why

The text matters when the error carries no `Retry-After` header (or Gemini's `retryDelay` field), such as behind a proxy that drops it or in an error inside a stream. Those were already honoured. OpenAI and Groq document this duration form for their reset headers ([`6m0s`](https://developers.openai.com/api/docs/guides/rate-limits), [`2m59.56s`](https://console.groq.com/docs/rate-limits)), and openai/codex#797 has the full message.

- **One pattern instead of a third.** The hours-and-minutes pattern extended in #21471 becomes one that adds up days, hours, minutes and seconds.
- **The longest wait counts** when a message states several of these. That is already the rule between the different hint forms, and `main` took the first one within this form.
- **Not covered:** a single spelled-out unit such as `20 seconds` (Related: #24147), and units joined with "and", which no known provider sends.

## Testing

- **Real login rotation** on `main` and on this branch: the auth storage with two keys and the messages above, then new sessions asking for a key two minutes later. The table is its output.
- **Real turns with one login** through the CLI, against a faked Groq endpoint that sends the message without the header. At `1m5s` the retry went out 65 s later. At `6m50.832s` the turn stopped after one request, as `main` already does for `410.832s`.
- **Regression test:** `bun test packages/utils/test/fetch-retry.test.ts`. The three rows for the new wordings fail with the source change reverted; a fourth pins that the longest wait counts.

Review first: `COMPOUND_WAIT_PATTERN`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
