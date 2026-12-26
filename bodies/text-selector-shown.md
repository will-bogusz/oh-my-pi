## What

I made `text/` on Chromium find a button by the label omp just gave for it, because my agents clicked `text/NOT NOW` straight from omp's own list of a dialog's buttons and were told nothing matched.

When a dialog blocks a click, omp lists its buttons and the browser prompt says to click one with `text/…`. That list, `tab.text()` and `tab.pageDialogs()` give labels as the page shows them. Chromium's `text/` compares the HTML source text instead, so it misses a label that CSS uppercases or that has no-break spaces.

| Dialog button on the page | omp lists it as | `click("text/<that label>")` on `main` | this PR | WebKit tab, `main` |
|---|---|---|---|---|
| `Not now`, `text-transform: uppercase` | `"NOT NOW"` | no match | clicks | clicks |
| `Save&nbsp;and&nbsp;Continue` | `"Save and Continue"` | no match | clicks | clicks |

`main` also resolves `waitForSelector("text/NOT NOW", { state: "hidden" })` at once on Chromium while that button is on screen. Now it waits until the button goes.

**The one wait to judge:** when a button whose HTML says `SAVE` goes away and another still shows SAVE through CSS, `main` ends a `hidden` or `detached` wait on `text/SAVE`. This PR keeps waiting while one is on screen.

A query that matches on `main` returns the same elements in the same order: the shown text is read only when Puppeteer's own engine finds nothing. This is not case-insensitive matching: `text/not now` still finds nothing here.

## Why

In four recorded sessions, nine clicks by eight agents failed this way on Chromium, each on a label omp had printed from the page. Three of those labels came from the button list in omp's own dialog note (`buttons: CANCEL, DOWNLOAD`).

Review first: `queryByShownText` in `query-handlers.ts`. It takes the deepest elements whose `innerText` contains the query, open shadow roots included, and leaves out hidden text.

- Line breaks still separate words, so `text/Keep Discard` cannot pick a container around two stacked buttons. Side-by-side buttons can match their row, as on `main` when one space separates them. A label split by `<br>` is missed, as on `main`.
- Cost: a miss on a 6,000-element page takes about 2 ms more. On 60,000 elements a miss takes about 10 to 25 ms more (77 to 107 ms on `main`), and a match found only by its shown text takes about 130 to 170 ms.

The prompt, WebKit, Tern and cmux are unchanged.

Supersedes #21675, which ignored case in general and also changed Tern.

## Testing

- The table above through the browser tool on a local page: headless Chromium on `main` and on this branch, headless WebKit on `main`.
- 45 more checks on Chromium, `main` against this branch: whitespace at either end of the query, nested shadow roots, slotted text, `display: contents`, SVG, form controls, hidden elements, closed `<details>`, a query scoped to an element, and `visible`, `hidden` and `detached` waits.
- 4,080 queries on 240 generated pages: the 2,846 that match on `main` return the same elements in the same order here.
- One test clicks each button by the name the refusal gives it, then checks the `hidden` wait and that an exact match still wins. It fails with the source change reverted:

```sh
cd packages/coding-agent && bun test test/tools/browser-interactions.test.ts -t 'cover refusal names'
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
