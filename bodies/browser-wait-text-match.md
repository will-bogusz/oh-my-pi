## What

I made `tab.waitForText` accept a `RegExp` the way `tab.waitForUrl` already does, because agents pass one and got a JavaScript `TypeError` instead of a wait. On Chromium and cmux it now also finds a string in any case, as the browser prompt already says it does.

`main` promises both: the prompt calls it a "case-insensitive rendered-text substring", and the 19.4.10 changelog says it "accepts regular expressions against rendered page or selector text". That release reached only Tern.

| On Chromium, relay and cmux tabs | `main` | this PR |
|---|---|---|
| `waitForText(/total: \$\d+/i)`, text on the page | throws `TypeError` | resolves |
| `waitForText("shown text")`, page says "Shown Text" | times out | resolves |
| the same with `exact: true` | times out | times out |

The wait reads the same text as before, so one that resolved on `main` still does. That includes a `selector` naming a hidden element, which still resolves on its hidden text. Tern and WebKit tabs, the browser prompt and `tab.text()` are unchanged.

## Why

A case difference waits out the whole timeout: in one recorded session a page saying "On the Go" took 6 of a cell's 9.6 seconds.

Review first: `textMatches` in `queries.ts`, one page-side test that Chromium calls and cmux embeds. The pattern runs in the page, so one that backtracks for long ties up that tab, not omp. On cmux a `RegExp` wait still ends at its timeout then; a string wait is bounded as on `main`.

Supersedes #24392, which also changed Tern, hidden text and the prompt.

## Testing

- 38 waits through the browser tool on a local page, on `main` and on this branch: headless Chromium, my own Chrome through the relay, and the cmux tab code with a WebKit page standing in for its surface. On each, all 16 that resolve on `main` still resolve and 14 more now do. They cover `RegExp`, case, `exact`, shadow DOM, and scopes such as `title`, `script`, hidden elements and a hidden `<body>`.
- 50 more on Chromium and cmux for neighbouring cases (duplicate matches, form controls, closed `<details>`, SVG, `xpath` text nodes, a bad selector, `timeout: 0`): nothing that resolved on `main` stopped.
- A cmux surface that never answers: a 500 ms `RegExp` wait ends at 503 ms.
- Two tests, one per backend. Both fail with the source reverted:

```sh
cd packages/coding-agent && bun test test/tools/browser-queries.test.ts test/tools/puppeteer-main-wait-navigation.test.ts
```

Not run: the cmux app itself.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
