## What

One of my agents passed a JavaScript condition to `tab.waitFor` with `{ timeout: 90000 }` and sat there the full 90 s before hearing it wasn't a selector, while the same call without a timeout fails right away, so now a selector Chromium can't parse is refused at once whatever the timeout.

**10,003-10,196 ms → 1-4 ms** for an unparseable selector given `{ timeout: 10000 }`, 5 of 5 runs on each of six calls (Testing).

| Chromium call with a selector it cannot parse | `main` | This PR |
|---|---|---|
| `tab.waitFor` / `tab.waitForSelector` / frame `waitForSelector`, no `timeout` | fails at once | same |
| the same with a `timeout`, `hidden: true` or not | waits out the whole timeout, then "timed out … not a valid selector" | fails at once with the parse error |
| an empty selector (`""`), with a timeout or without | waits out the timeout or the run budget | fails at once: "The provided selector is empty" |
| `waitForSelector(…, { state: "detached" })` | fails at once with Puppeteer's own error | same |

`#runOp`'s zero-match watchdog (`tools/browser/tab-worker.ts`) did two jobs: refuse a selector the page cannot parse, and fail one that matches nothing for 2 s. The waits drop the second job when given a timeout or `hidden` (the caller asked to wait), and dropped the first with it. They now pass an endless window (`Number.POSITIVE_INFINITY`): the watchdog makes one `querySelector` probe, refuses a parse error, and otherwise disarms, so a valid CSS wait costs one extra single-match query. Selectors a query handler owns (Puppeteer's `aria/`, `text/`, `xpath/`, `pierce/`, and the `role/`, `label/`… prefixes registered here) skip that probe: their handler parses them, and a query in the top document would repeat a frame wait's work there. The parse error is now matched across lines, so a selector with a line break is caught too, and Chromium's separate empty-selector error counts as one.

Non-goals: WebKit and Tern tabs already refuse at once ("invalid selector: …", checked on omp's WebKit host) and are unchanged. A JavaScript string that happens to be valid CSS (`a && b`, since `&` is the nesting selector) still waits; no parse error exists to report.

## Why

In a month of my sessions this was one 96 s cell: a page-state expression passed as the selector with a 90 s timeout. A selector typo (`div[`) given a timeout costs the same.

## Testing

Managed headless Chromium, a fixture page with an iframe, each call through the browser tool's `run` action, 5 runs per row:

| Call (`timeout: 10000`) | `main` | This PR |
|---|---|---|
| `tab.waitFor(js)` | 10,003-10,012 ms, timed out | 2-4 ms, parse error |
| `tab.waitFor(js)`, `js` spanning two lines | 10,003-10,007 ms | 1-3 ms |
| `tab.waitForSelector(js)` | 10,004-10,024 ms | 1-2 ms |
| `tab.waitForSelector(js, { hidden: true })` | 10,003-10,159 ms | 1-2 ms |
| frame `waitForSelector(js)` | 10,006-10,196 ms | 2-4 ms |
| `tab.waitFor("div[")` | 10,003-10,025 ms | 1-4 ms |
| `tab.waitForSelector("div[", { state: "detached" })` | 3-16 ms, Puppeteer's error | 1-4 ms, same error |

Valid selectors with a timeout behave as on `main`: one appearing after 3 s resolves at ~3.0 s, one that never matches times out at 5,003-5,013 ms on both, and `hidden: true` resolves when the element goes.

An empty selector fails in 11-20 ms with or without a timeout (on `main` it waited 4,004 ms with `timeout: 4000` and 39,004 ms without, the run budget). `role/` and `text/` waits with a timeout still resolve when their element appears (2.0 s) and time out at their timeout when it never does.

`browser-interactions.test.ts` gains six rows, each failing with the fix reverted (the wait times out) and passing on the branch: a timed `tab.waitFor` on a two-line JavaScript expression, a timed `tab.waitFor("")`, a timed `tab.waitFor("foo/bar")` (a prefix no handler owns, which Puppeteer reads as CSS), a timed `tab.waitForSelector("div[")`, `waitForSelector("div[", { hidden: true })`, and a timed frame `waitForSelector("div[")`.

```sh
bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t "parse|empty selector|slash prefix"
```

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
