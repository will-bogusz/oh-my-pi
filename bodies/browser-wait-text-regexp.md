## What

I made `tab.waitForText` accept a `RegExp` the way `tab.waitForUrl` already does, because agents pass one and got a JavaScript `TypeError` instead of a wait. I made a scoped `waitForText` ignore an element the page does not render, because it resolved on a still-hidden success message.

No documented contract changes here. The browser prompt on `main` already calls `waitForText` a "case-insensitive rendered-text substring", and the 19.4.10 changelog says it "accepts regular expressions against rendered page or selector text". Each backend kept a different part of that:

| `tab.waitForText(…)` | Chromium, relay and cmux on `main` | WebKit on `main` | this PR, everywhere |
|---|---|---|---|
| `(/total: \$\d+/i)`, text on the page | throws `TypeError` | resolves | resolves |
| `("shown text")`, page says "Shown Text" | times out | resolves | resolves |
| `("Order placed", { selector })`, element is `display: none` | resolves at once | times out | times out |
| `("Shown Text", { selector })`, that element's own visible text | resolves | **times out** | resolves |
| `(/\$42/, { selector: "text/Total" })` | throws `TypeError` | throws `SyntaxError` | resolves |

Not in this PR: text inside open shadow roots on Chromium and cmux (WebKit already finds a string there), WebKit's looser `exact`, and `tab.text()` output.

## Why

A case difference costs more than the error, because it waits out the whole timeout: in one recorded session a page saying "On the Go" took 6 of a cell's 9.6 seconds. Of 2,203 recorded browser cells, 372 call `waitForText`; 97 pass a `RegExp`, nearly all in one long session.

One page-side test, `rendersText` in `queries.ts`, now answers for Chromium, cmux and Tern's page kit. Two choices to check:

- The pattern runs in the page rather than in omp, as the WebKit path already did. One that backtracks for long can cost that tab, not the session. Each poll builds it anew, so a reused `/g` pattern starts over.
- WebKit's engine tests the elements inside the selected one and skips that element itself, so a scoped wait missed its own text. The page test covers that; the engine's query stays beside it because it reaches closed shadow roots and frames.

A hidden first match (say, a mobile menu) does not block the wait while a later match shows the text; closed shadow roots and frames on WebKit are searched in the first match only. Following "rendered text", a wait scoped to something that never shows (`title`, `script`, a child its shadow host does not slot), or run while `<body>` is `display: none`, now times out on Chromium as it already did on WebKit.

## Testing

- Ran 28 waits through the browser tool on a local page, on `main` and on this branch: headless Chromium, my own Chrome through the relay, the cmux tab code with a WebKit page standing in for its surface, omp's WebKit, and WebKit with native DOM reads turned off. `main` got 18, 18, 18, 8 and 12 wrong; this branch got none wrong.
- On WebKit, scoped waits for text in open and closed shadow roots and in an iframe resolve as on `main`. Clicking a link, then waiting for a heading's text on the next page, takes 0.6 s; `main` timed out after 5 s.
- Three tests, one per path (Chromium, cmux, native reads). All three fail with the source reverted:

```sh
cd packages/coding-agent && bun test test/tools/browser-queries.test.ts test/tools/browser-tern-dom.test.ts test/tools/puppeteer-main-wait-navigation.test.ts
```

Not run: the cmux app and a Tern pane. Tern runs the same `TernTab.waitForText` as the WebKit host.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
