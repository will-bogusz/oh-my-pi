## What

I made the first look after a browser action stop waiting the full 3 seconds for a reply that has already arrived but the page never reads, so clicking Save and then calling `observe()` takes about 1.2 seconds on a page that only checks whether the save succeeded.

First look after a click, 20 runs each, median (headless Chrome, macOS):

| the click sends | main | this PR | stale looks, main / this PR |
|---|---:|---:|---:|
| a save with a `no-store` reply; the page checks `r.ok` | 3,011 ms | 1,179 ms | 0/20, 0/20 |
| the same save, answered after 800 ms | 3,011 ms | 1,995 ms | 0/20, 0/20 |
| an analytics `fetch` with a `no-store` pixel reply | 3,012 ms | 1,236 ms | 0/20, 0/20 |
| `no-store` JSON behind a 500 ms minimum spinner | 689 ms | 692 ms | 0/20, 0/20 |
| `no-store` JSON the page reads 1,000 ms after it arrives | 1,203 ms | 1,197 ms | 0/20, 0/20 |
| `no-store` JSON the page reads 1,200 ms after it arrives | 1,382 ms | 1,180 ms | 0/20, **20/20** |

## Why

After an action, `observe()` and `ariaSnapshot()` wait for the requests it started, up to 3 s (#19045). They took a request as done when Chromium reported it finished. For a `cache-control: no-store` reply, Chromium reports that only once the page reads the body, and a page that checks just the status never does.

The wait now also lets a request go 1 s after as many body bytes as its `content-length` names have arrived.

**Decision: the 1 s hold.** Chromium does not say whether a page has yet to read a reply or never will. Without the hold the save takes 0.2 s, but a page with a 500 ms minimum spinner was read before its result appeared. With it, only a page that starts reading more than 1 s after the reply arrives is read too early (last row). `UNREAD_REPLY_HOLD_MS` is the one number to change.

**What still waits as before:**
- Compressed replies, replies without a `content-length`, and unread replies of about 2 MB or more, whose arrival Chromium does not report.
- Open streams. Letting a `text/event-stream` reply go after its first event missed an answer sent 800 ms after a ping in 20 of 20 looks.

Only Chromium tabs have this wait; Tern, WebKit and cmux are unchanged. The rule sits in `hasPendingRequests`, so anything that later shares the wait gets it too.

Related: #19633

## Testing

- New test in `browser-observe.test.ts` (real Chromium, mocked clock): an unread `no-store` reply is pending after its first part and for a while after its last, then done; a gzip reply whose first part decodes to more bytes than its `content-length` stays pending. It fails on main, without the compressed-reply check, and without the hold.
- `bun test test/tools/browser-{observe,network,local-html-charset,url-patterns,webkit-observation}.test.ts` from `packages/coding-agent`: 39 pass, 0 fail. `bun run check:ts` passes.
- JSON and HTML sent in halves 800 ms apart, plain and gzipped: 975-977 ms on both, 0 of 20 stale.
- Six public pages where main hit the limit every time: two improve, four do not (below).

<details>
<summary>Public pages: first look after a load and a click, five runs each</summary>

| page | main, median (range) | this PR, median (range) | what still holds it |
|---|---:|---:|---|
| bbc.com | 3,040 (3,000-3,043) ms | 282 (216-359) ms | |
| target.com | 3,008 (3,000-3,050) ms | 841 (566-3,000) ms | an unanswered request, in one run |
| theverge.com | 3,040 (3,035-3,046) ms | 3,107 (3,048-3,115) ms | page keeps changing |
| weather.com | 3,020 (3,018-3,105) ms | 3,026 (3,003-3,037) ms | ad requests |
| espn.com | 3,102 (3,041-3,103) ms | 3,103 (3,101-3,103) ms | page keeps changing |
| figma.com | 3,042 (3,039-3,046) ms | 3,046 (3,041-3,048) ms | an unread compressed reply |

A page that sent the reply more than 1 s before the look pays none of the hold. A look taken straight after load, without the pause before the click, showed no gain on target.com.

</details>

Review first: `bodyArrived` and `hasPendingRequests` in `network.ts`, which decide when a reply no longer holds the look.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
