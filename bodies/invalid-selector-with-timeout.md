## What

One of my agents passed a JavaScript condition to `tab.waitFor` with `{ timeout: 90000 }` and sat there the full 90 s before hearing it wasn't a selector, while the same call without a timeout fails right away, so now a selector Chromium can't parse is refused at once whatever the timeout.

**10,003-10,196 ms → 1-4 ms** for an unparseable selector given `{ timeout: 10000 }`, 5 of 5 runs on each of six calls (Testing).

| Chromium call with plain CSS it cannot parse | `main` | This PR |
|---|---|---|
| `tab.waitFor` / `tab.waitForSelector` / frame `waitForSelector`, no `timeout` | fails at once | same |
| the same with a `timeout`, `hidden: true` or not | waits out the whole timeout, then "timed out … not a valid selector" | fails at once with the parse error |
| an empty selector (`""`), with a timeout or without | waits out the timeout or the run budget | fails at once: "The provided selector is empty" |
| `waitForSelector(…, { state: "detached" })` | fails at once with Puppeteer's own error | same |

`#runOp`'s zero-match watchdog (`tools/browser/tab-worker.ts`) both refused unparseable selectors and failed ones matching nothing for 2 s. A timeout or `hidden` drops the second job (the caller asked to wait) and dropped the first with it. Those waits now pass an endless window (`Number.POSITIVE_INFINITY`), in which the watchdog only parses plain CSS: Puppeteer's own dispatch (`getQueryHandlerAndSelector`) picks it out, and Chromium parses it against an empty `DocumentFragment` in the isolated realm, searching nothing. Handler selectors (`role/`, `text=`, `>>>`, `::-p-*`, `pierce/`) are left to the wait, as on `main`. The parse error is now matched across lines, including Chromium's empty-selector error; that check is shared with actions, so `tab.click("")` or a multi-line invalid `tab.fill` selector also fails at once instead of at its deadline.

Non-goals: broken CSS inside a handler selector (`pierce/div[`) still waits, as on `main`; so does JavaScript that is valid CSS (`a && b`, `&` being the nesting selector). WebKit and Tern tabs already refuse at once (checked on omp's WebKit host) and are unchanged.

## Why

In a month of my sessions this was one 96 s cell: a page-state expression passed as the selector with a 90 s timeout. A selector typo (`div[`) given a timeout costs the same.

## Testing

Managed headless Chromium, a fixture page with an iframe, each call through the browser tool's `run` action, 5 runs per row:

| Call (`timeout: 10000`) | `main` | This PR |
|---|---|---|
| `tab.waitFor(js)` | 10,003-10,012 ms, timed out | 1-4 ms, parse error |
| `tab.waitFor(js)`, `js` spanning two lines | 10,003-10,007 ms | 1-2 ms |
| `tab.waitForSelector(js)` | 10,004-10,024 ms | 1-2 ms |
| `tab.waitForSelector(js, { hidden: true })` | 10,003-10,159 ms | 1-2 ms |
| frame `waitForSelector(js)` | 10,006-10,196 ms | 2-3 ms |
| `tab.waitFor("div[")` | 10,003-10,025 ms | 1-3 ms |
| `tab.waitForSelector("div[", { state: "detached" })` | 3-16 ms, Puppeteer's error | 1-5 ms, same error |

Valid selectors with a timeout behave as on `main`: one appearing after 3 s resolves at ~3.0 s, one that never matches times out at 5,003-5,013 ms on both, and `hidden: true` resolves when the element goes.

An empty selector fails in 11-20 ms with or without a timeout (on `main` it waited 4,004 ms with `timeout: 4000` and 39,004 ms without, the run budget). Timed handler waits (`role=button[name="Go"]` and `text=Hey` in a frame, `i::-p-text(Zed)`) resolve when the element appears (~2.0 s).

`browser-interactions.test.ts` gains six rows, each failing with the fix reverted (the wait times out) and passing on the branch: a timed `tab.waitFor` on a two-line JavaScript expression, a timed `tab.waitFor("")`, a timed `tab.waitFor("foo/bar")` (a prefix no handler owns, which Puppeteer reads as CSS), a timed `tab.waitForSelector("div[")`, `waitForSelector("div[", { hidden: true })`, and a timed frame `waitForSelector("div[")`.

```sh
bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t "parse|empty selector|slash prefix"
```

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
