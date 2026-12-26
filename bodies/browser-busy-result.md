## What

I changed browser calls on Chromium to answer within a second of finishing, unless the page is on its way to another address, because a page that was busy at that moment could cost the agent the result and the tab.

`tab.goto` with `timeout: 8` to a page whose script then runs for 12 s: tab closed after 9.3 s → page returned in 0.9 s, tab kept.

| the page's script runs for | `main` | this PR |
|---|---|---|
| 3 s, `timeout: 8` | answers after 3.0 s | 0.9 s |
| 5 s, `timeout: 30` | answers after 5.0 s | 0.9 s |
| 12 s, `timeout: 8` | error after 9.3 s, tab closed | 0.9 s, tab kept |
| not at all, median of 20 `goto`s | 60 ms | 58 ms |

## Why

The `goto` had finished. omp then asked the page for its title and size, to keep its own record of the tab current, and waited for that without a limit before sending the result. A page whose script is running answers nothing. Once the call's budget ran out, omp took the call for a hung one, dropped the result and closed the tab, and the agent was told to open it again.

The wait now ends after half a second. With the 300 ms look for dialogs before it, that fits in the 1 s that calls already keep free before their timeout. While the page is on its way to another address, such as a sign-in redirect, the wait still lasts, up to that 1 s before the timeout, so the next call finds the new page as on `main`.

- **What it costs:** after such a call, the tab's recorded title is empty until the next call refreshes it, and `browser.open` answers without the title. If the page is busy for more than about 0.8 s and only then redirects, the next `tab.url()` is still the page being left, where `main` gives the new one.
- **What it leaves alone:** a call whose own code runs past its budget is still ended as before. On a page that stays busy, the next `text`, `observe` or `screenshot` times out with the tab kept, and `evaluate`, `title` or `click` can still close the tab, as on `main`.

It also shows on heavy pages. Chrome takes longer with each visit to a page of 1,500 SVG images, with or without omp, and at `timeout: 8` the second `goto` closed the tab on `main` in 2 of 2 tries. Here it ended with the timeout error and kept the tab, 2 of 2.

## Testing

- Live in headless Chromium, `main` against this branch, with the table above.
- The same table on Linux: the same outcomes, and times within 0.1 s.
- A redirect to a page that takes 1.5 s, asked for right after `load` or after 0.2 to 0.7 s of a busy script: the next call sees the new address, as on `main` (10 of 10).
- Two tests. One holds the page busy with a synchronous request until the call has answered, and fails with the source reverted. The other checks the address after a redirect.

Not run: a relay tab, which takes the same path.

Review first: `#currentReadyInfo` in `tab-worker.ts`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
