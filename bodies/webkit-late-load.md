## What

I changed `tab.goto` on omp's WebKit browser to wait for the page it was sent to, because it could report success while the tab still showed the page before.

`goto` from a page with an unfinished frame, then `text()`: the previous page's text in 24 of 24 tries → the new page's in 24 of 24.

| the next page answers after | `main`: `goto` returns, `text()` reads | this PR |
|---|---|---|
| at once | 1 to 2 ms, the old page (8 of 8) | 2 to 9 ms, the new page (8 of 8) |
| 300 ms | 1 ms, the old page (8 of 8) | 304 to 306 ms, the new page (8 of 8) |
| 1.5 s | 1 ms, the old page (8 of 8) | 1.5 s, the new page (8 of 8) |

The same happened when a page with an unfinished frame redirected itself, as sign-in pages do: `goto` returned the page being left in 6 of 6 tries on `main`, and the page it led to in 900 of 900 here.

Reopening a tab on another address (`browser.open` with a name in use) goes through the same wait. Tern tabs share the code.

## Why

No error is raised, so the agent reads, clicks and answers on the wrong page. It takes an ad or widget frame that is still loading, and a tab that was not made to wait for it: opened with `waitUntil: "domcontentloaded"`, or left on a page whose load timed out. omp's own timeout message suggests that option for exactly these pages.

Leaving the page cuts off its frame, and that ends the old page's load. WebKit reports it as `loaded` under the new address, before the new page has arrived. The wait took any `loaded` for the new page's. It now takes only one that follows the latest page's `committed` event, with no request for another page in flight. A cut-off load can also show a moment before the redirect's request does, so an end that could be one is taken only if it still stands 50 ms later. That is a load in which a request failed, or one that WebKit's `state` reports finished without a `loaded` event.

- **What it costs:** on a page where a request failed, `goto` returned after about 105 ms instead of 2 to 8 ms. Pages without a failed request, up to 3,000 images, took as long as on `main`.
- **What it leaves:** a page with nothing unfinished that redirects while it is still being parsed can still be returned, as on `main`.

Navigations with no `committed` event, such as a `#section`, still end when the page stops loading, as on `main`.

Related: #24449

## Testing

- Live in omp's headless WebKit, `main` against this branch, with the table above. Leaving an unfinished image was right on both (24 of 24 each).
- Unchanged on both: `back` and `forward` (1 to 5 ms), `goto` to a `#section` of a loaded page (97 and 98 ms), `goto` to the address already shown (2 and 3 ms), and `waitForNavigation` after a script leaves such a page (8 of 8 right).
- The 900 redirects were `location` changes and form submits, to the same and another origin, through a 302, and past hung frames, images and fetches, with the default wait and with `waitUntil: "load"`.
- Three test cases with the event orders WebKit sent, which fail with the source reverted. A fourth reloads a page with more requests than the tab's event log holds.

Not run: a real Tern window. Tern does not report requests, so there the self-redirect case is unchanged.

Review first: the `loaded` check in `#awaitNavigation`, `tern/tern-tab.ts`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
