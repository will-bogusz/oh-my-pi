## What

When my uplink stalled mid-upload, Codex and xAI just said ECONNRESET with no hint the request never finished uploading, so now a dropped connection says how long the request ran, how large its body was, and that no response arrived.

| Provider path (32 MB body, connection dropped before a response) | main | This PR |
|---|---|---|
| OpenAI Responses and Completions, Codex (HTTP and its websocket's SSE fallback), xAI, Gemini | ``ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()`` | `connection lost after 1.2s, 32.0MB request body, no response received (ECONNRESET)` |
| Anthropic-compatible endpoints (Z.ai, gateways), and Anthropic through a proxy or an `http://` base URL | `Connection error.` | `Connection error: connection lost after 1.2s, 32.0MB request body, no response received (ECONNRESET).` |

Requests are sent exactly as on `main`, and retries are unchanged: same attempts and error classification.

Non-goals: whether the body had finished uploading (Bun's `fetch` does not report it), timeouts and aborts, and websocket errors. Anthropic's own transport keeps its current message.

## Why

A long wait with a large body usually points at the uplink, and the bare `ECONNRESET` showed neither.

How: `transportFetch` passes the request to the default `fetch` untouched and rewords only its socket-close rejection, keeping Bun's error as `cause`. The size is read from the string or byte array already in hand, after the failure.

Decisions:
- **Drops after the headers keep Bun's error.** `fetch` has resolved by then, so the new wording never covers a response that had started.
- **Retry code reads error text**, so `isUnexpectedSocketCloseMessage` recognizes the new wording wherever it recognized Bun's.
- **No three-digit figures.** The classifiers take "401.0KB" for an auth failure and "503ms" for an overloaded server, so these read "0.4MB" and "0.5s".

Limits: a body that is a stream gets no size. If the drop follows a redirect, "no response received" refers to the redirected request.

## Testing

- `stream()` against a local server that drops the connection, on `main` (`d8edcc4c428`) and this PR, retries included, for each path in the table except a proxy: after 256 KB of the body, after all of it, and after sending response headers. The first two give the messages above; the third gives Bun's error on both. Attempts and `errorId` matched `main` in all 24 runs (before headers: OpenAI Responses 6, Completions 12, Codex 6, Codex websocket then SSE 7, xAI 6, Gemini 2, Anthropic-compatible 11, Anthropic over `http://` 11).
- 6,310 combinations of size and elapsed time classify the same as Bun's error, bare and inside the Anthropic client's error.
- `packages/ai/test/transport-fetch-upload-error.test.ts` and `packages/utils/test/fetch-retry.test.ts`: the message, its classification and its recognition as a socket close fail with the change reverted; the drop-after-headers case guards behaviour `main` already has.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
