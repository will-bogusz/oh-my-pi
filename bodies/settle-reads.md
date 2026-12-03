## What

I made the reads after an action wait the same way the look does, so `click()` then `text()` reads the result instead of "Loading".

A click whose fetch answers after 300, 800 or 2000 ms, read at once with `tab.text()`: stale 20 of 20 times on main, 0 of 20 here, at the fetch's own latency plus about 180 ms (measured on v19.3.0, `828ffec8b12`).

| read right after the click (20 reps each, median) | main (`828ffec8b12`) | this PR on that base |
|---|---|---|
| fetch answers after 300 ms | 20/20 stale, 1 ms | 0/20 stale, 467 ms |
| 800 ms | 20/20 stale, 1 ms | 0/20 stale, 986 ms |
| 2000 ms | 20/20 stale, 1 ms | 0/20 stale, 2178 ms |
| request never answers | 20/20 "Loading", 1 ms | 20/20 "Loading" at the bound, 3007 ms |
| read with no action before it | no wait | no wait |

The first page read after an action waits, rather than reading speculatively. Tab content/capture/query reads, frame reads and element reads share that boundary, as do v19.4.2's `tab.form()` and `tab.pageDialogs()` (form controls and dialogs an action can change; `tab.fetchFile()` does not wait); concurrent reads share one wait. Internal action reads do not consume it. `cookies()`, `storage()` and `waitFor*` keep main's behavior; Chromium `tab.url()` becomes asynchronous inside `tab.run` (below).

## Why

In model runs before v19.4.0, 15 of 27 action-then-read cells on Opus 5.5 used `text()`, `html()` or `evaluate()`, not `observe()`, so settling only at `observe()` and `tab.ariaSnapshot()` left them reading "Loading" and re-checking. Quiet DOM's 150 ms window cannot cover a slower fetch: the page is silent while it is outstanding. With the request wait disabled in an earlier probe, every read was stale.

## Breaking change

Inside `tab.run`, Chromium `tab.url()` now returns a promise: `tab.url().includes(…)` needs `await`. cmux and Tern keep a string; direct calls were already awaited. The CHANGELOG files it under Breaking Changes.

## Open questions

- **The 3 s bound** is now also what a read pays for a request the action started that never answers (the request-never-answers row). It drops to half the call's own budget when that is shorter, so a short cell still gets its read.
- **Whether to skip long-lived requests.** Browser Use counts a request in flight over 1.5 s as background and caps its wait at 0.8 s; under that rule the 2000 ms row above reads "Loading". This PR waits for every request the action started and skips only requests open before it.

## Testing

`bun test packages/coding-agent/test/tools/browser-observe.test.ts`, `browser reads after an action`: fetches Chromium delays by 300, 800 and 2000 ms (`page.emulateNetworkConditions`), a never-answering request, a read with no action while a request is in flight, a request opened before the action, two reads issued together, and an element id reused across calls after an action. On v19.3.0 (`828ffec8b12`), the delayed fetches, the never-answering request and the reads issued together failed on main; the other three pin what must not change. The table is that zero-model probe through the browser prelude against headless Chrome for Testing, 20 reps per row. A handle `click({ waitUnobscured })` row fails if the read wrapping drops main's `waitUnobscured` argument. On v19.4.2 (`52b733a8e78`) observe and nav-frames pass (32/0), and `check:ts` passes in the combined tree. The checked `bun check` below records the v19.3.0 result.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


