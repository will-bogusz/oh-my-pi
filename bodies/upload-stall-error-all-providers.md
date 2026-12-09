## What

When my uplink stalled mid-upload, Codex and xAI just said ECONNRESET with no hint the request never finished uploading, so now every provider says whether its request body was still uploading or already written when the connection drops, the way Anthropic does.

When a Bun `fetch` connection drops before a response, its error now names the elapsed time, upload state and body size:

| Provider path (measured before v19.4.0) | main | This PR (32 MB body, local server) |
|---|---|---|
| OpenAI Responses and Completions, Codex (HTTP and its websocket's SSE fallback), xAI, Gemini, Factory Droid | ``ECONNRESET: The socket connection was closed unexpectedly. For more information, pass `verbose: true` in the second argument to fetch()`` | `Connection error: connection lost after 2ms while uploading the 32.0MB request body; no response received (ECONNRESET).` |
| Anthropic-compatible endpoints (Z.ai, gateways), and Anthropic through a proxy or an `http://` base URL | `Connection error.` | same as above |
| Any of these, server reads the whole body first | as above | `Connection error: connection lost after 21ms, after the 32.0MB request body was written to the socket, before any response (ECONNRESET).` |

Retries are unchanged: same attempts and classification as `main`.

Non-goals: bodies under 1 MB, timeouts and aborts, and websocket errors.

## Why

Only Anthropic's own transport named the upload state; the rest go through Bun's `fetch`, which has no event for the body finishing.

How: `transportFetch` and cowork's `fetch` fallback stream bodies of 1 MB or more with explicit `Content-Length`. Bun pulls only as the socket drains, so bytes pulled distinguish uploading from written. A socket closed before the response becomes `ConnectionLostBeforeResponseError`.

Decisions:
- **1 MB threshold:** a smaller body fits in the socket buffers and would always read "written".
- **Only socket-close errors are wrapped:** connect failures, aborts and timeouts keep their errors. The text remains retriable, including by remote compaction.
- **Redirects:** Bun cannot replay a streamed body, so 301/302/303/307/308 are followed here with fetch's method rules (307/308 resend the body, 303 and a POST's 301/302 become a GET, credentials dropped across origins); other 3xx are returned unfollowed.
- Proxies (forward, CONNECT) checked before v19.4.0; `Request` inputs and a caller's own `fetch` untouched; size is post-compression.
- **Websockets:** a failed Codex websocket send falls back to SSE, whose error surfaces.

Maintenance: if Bun buffers the stream eagerly, the mid-upload test fails.

Limits: streamed-body redirects stop at 20; a 303's GET leg uses Bun's own redirect budget.

## Testing

- `packages/ai/test/transport-fetch-upload-error.test.ts`: a server drops after 256 KiB or all of a 32 MB body; both upload states stay retriable via `transportFetch` and `AnthropicMessagesClient`. A 64 KB body keeps Bun's error; 307 reuploads, marked redirected; cross-origin 303 drops credentials and becomes GET; 300 is returned. On v19.3.0 (`828ffec8b12`), each failed with its change reverted. On ed5c9c16b8d, combined-tree upload-error tests: 9 passing.
- `packages/agent/test/remote-compaction.test.ts`: the new error is retried; failed without that change on v19.3.0 (`828ffec8b12`). On ed5c9c16b8d, combined-tree remote-compaction tests: 108→109 passing.
- `stream()` per provider in the table against a local TLS server, retries included (measured before v19.4.0): the messages above, with `main`'s `errorId` and attempt counts (OpenAI Responses 6, Completions 12, Codex 6, Codex websocket then SSE 7, xAI 6, Gemini 1 (2 since v19.4.9), Factory Droid 6, Anthropic-compatible 11, Anthropic over `http://` 11). The checked `bun check` below records the v19.3.0 (`828ffec8b12`) result.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)







