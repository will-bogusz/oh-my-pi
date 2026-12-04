## What

My agents kept missing buttons by the label on screen when the page wrote it with no-break spaces or styled it uppercase, so on Chromium `text/` now falls back to a match that ignores case and whitespace kind when the exact text finds nothing.

On Chromium tabs, `tab.click("text/Save and Continue")` found nothing on a button whose page text is `Save&nbsp;and&nbsp;Continue`, and `text/VERIFY NOW` found nothing on a button that `text-transform: uppercase` shows as VERIFY NOW over "Verify Now", while `tab.waitForText("VERIFY NOW")` passed. When an exact match exists, the same elements match as on `main`.

| `text/` query | Page text | Chromium `main` | Chromium this PR | WebKit (unchanged) |
|---|---|---|---|---|
| `Save and Continue` | `Save&nbsp;and&nbsp;Continue` | no match | clicks | no match |
| `VERIFY NOW` | `Verify Now`, uppercase CSS | no match | clicks | clicks |
| `Review order` | `Review` and `order` on two source lines | no match | clicks | clicks |
| `Next step` (control) | span `Next step` before a button `next step` | span | span | span |

Reading order: `queryByLooseText` (`tools/browser/query-handlers.ts`) is the Chromium fallback, walking the page as Puppeteer's text engine does (deepest match, light children then the open shadow root, form controls by value). `registerSemanticQueryHandlers` registers a custom `text` handler, so `text/` and `text=` run Puppeteer's engine first and the fallback only when it yields nothing; `::-p-text(…)` keeps the built-in. The Tern kit's `resolveAll` reruns its own walk with the loose comparison. Spaces at the query's ends stay: `text/ Sign` does not find "Resign".

## Why

Mining a month of my sessions found this zero-match error 12 times in 7 sessions; one agent spent about 2.5 minutes on it, then built its own `evaluate` click helper for about 60 more cells.

Case-blind rather than applying CSS: omp's WebKit engine already matches `text/` ignoring case, as `label/`, `alt/` and `title/` do, while applying `text-transform` would need every element's computed style. Normalising every query in place was rejected because it can change which element an exact query picks.

Risk: when X has no exact match, a `hidden` or `detached` wait on `text/X` now waits for its variants to go too, as on WebKit, so it agrees with what a click on `text/X` hits; the test pins it. A query with no exact match reads the page's text once more: about 1 ms on 6,000 elements, 89 to 118 ms p50 on 60,000, with no `<select>` on the page; one with a `<select>` also walks every element.

Not in this PR: WebKit still misses the no-break-space label (ABKit matches its `text/`), and cmux's `text/` takes the outermost element containing the text.

## Testing

- Live on omp's headless Chromium and WebKit against a local page holding the table's rows, 5 runs each: every Chromium row was "no match" 5/5 on `main` and "clicks" 5/5 here, the control unchanged; WebKit matched the table on both.
- `bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t 'matches text/'` clicks and counts each query through `tab` and through the Tern kit, with the case variant before the exact match, checks `text/ Sign` finds nothing, and waits for `hidden` while only a case variant remains. It fails with the fix reverted, and on the kit with only its change reverted.
- `frame.click` and `frame.waitFor` take the fallback in an iframe.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
