## What

One of my agents passed a JavaScript condition to `tab.waitFor` with `{ timeout: 90000 }` and sat there the full 90 s before hearing it wasn't a selector, while the same call without a timeout fails right away, so now a selector Chromium can't parse is refused at once whatever the timeout.

**10,003-10,196 ms → 1-59 ms** for an unparseable selector given `{ timeout: 10000 }`, 5 of 5 runs on each of six calls (Testing).

| Chromium call with a selector it cannot parse | `main` | This PR |
|---|---|---|
| `tab.waitFor` / `tab.waitForSelector` / frame `waitForSelector`, no `timeout` | fails at once | same |
| the same with a `timeout`, `hidden: true` or not | waits out the whole timeout, then "timed out … not a valid selector" | fails at once with the parse error |
| `waitForSelector(…, { state: "detached" })` | fails at once with Puppeteer's own error | same |
| the selector reads as JavaScript (`&&`, `===`, `=>`, `window.`… outside CSS brackets and quotes) | parse error only | parse error, plus "a selector was expected and this reads as JavaScript: wait on a page condition with page.waitForFunction(fn) inside tab.run" |

`#runOp`'s zero-match watchdog (`tools/browser/tab-worker.ts`) did two jobs: refuse a selector the page cannot parse, and fail one that matches nothing for 2 s. The waits drop the second job when given a timeout or `hidden` (the caller asked to wait), and dropped the first with it. They now pass an endless window (`Number.POSITIVE_INFINITY`): the watchdog makes one `querySelector` probe, refuses a parse error, and otherwise disarms, so a valid wait costs one extra single-match query. The parse error is now matched across lines, so a selector with a line break is caught too.

Non-goals: WebKit and Tern tabs already refuse at once ("invalid selector: …", checked on omp's WebKit host) and are unchanged. A JavaScript string that happens to be valid CSS (`a && b`, since `&` is the nesting selector) still waits; no parse error exists to report.

## Why

In a month of my sessions this was one 96 s cell: a page-state expression passed as the selector with a 90 s timeout. A selector typo (`div[`) given a timeout costs the same.

## Testing

Managed headless Chromium, a fixture page with an iframe, each call through the browser tool's `run` action, 5 runs per row:

| Call (`timeout: 10000`) | `main` | This PR |
|---|---|---|
| `tab.waitFor(js)` | 10,003-10,012 ms, timed out | 2-5 ms + hint |
| `tab.waitFor(js)`, `js` spanning two lines | 10,003-10,007 ms | 9-59 ms + hint |
| `tab.waitForSelector(js)` | 10,004-10,024 ms | 1-2 ms + hint |
| `tab.waitForSelector(js, { hidden: true })` | 10,003-10,159 ms | 1-2 ms + hint |
| frame `waitForSelector(js)` | 10,006-10,196 ms | 2-4 ms + hint |
| `tab.waitFor("div[")` | 10,003-10,025 ms | 2-3 ms, no hint |
| `tab.waitForSelector("div[", { state: "detached" })` | 3-16 ms, Puppeteer's error | 2-3 ms, same error |

Valid selectors with a timeout behave as on `main`: one appearing after 3 s resolves at ~3.0 s, one that never matches times out at 5,003-5,013 ms on both, and `hidden: true` resolves when the element goes.

Haiku given the tool doc and the failed cell wrote `page.waitForFunction` inside `tab.run` next in 10 of 10 samples with either message, so the hint is a backstop; the win is the time.

`browser-interactions.test.ts` gains three rows: a timed `tab.waitFor` on a two-line JavaScript expression fails at once naming a selector (with the fix reverted it times out); `a[href=="/help"]` is not called JavaScript; a `detached` wait keeps Puppeteer's error.

```sh
bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t "JavaScript|detachment"
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
