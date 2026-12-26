## What

I changed `browser.open` and `tab.goto` to hand back a page that is readable but never finishes loading, because one hung ad, image or script made them wait out the whole timeout and then fail.

Opening theverge.com, which sometimes never fires `load`: 3 of 6 opens failed after about 30 s → 0 of 6, all read within about 6 s.

| | `main` | this PR |
|---|---|---|
| `browser.open` with `timeout: 8`, image never loads, Chromium | error after 7.5 s | page after 2.3 s |
| the same, omp's WebKit | error after 8 s, tab closed | page after 2.2 s |
| page that never parses (a script in its head hangs) | times out | the same |
| `waitUntil: "load"` (`wait_until` on open) | waits for `load` until the timeout | the same |
| page that loads normally, median of 20 `goto`s (Chromium, WebKit) | 58 ms, 2 ms | 58 ms, 2 ms |

With no `waitUntil`, a navigation still waits for `load`, but for at most 2 s once the page is parsed. While the page has asked for another one, such as a sign-in redirect, the 2 s don't run. When they run out, the call says so:

```
Tab "a" is readable but still loading: something on the page has not finished, so parts may be missing. Wait for what you need, or navigate with waitUntil: "load" (wait_until on open) to wait for all of it.
```

`tab.back`, `tab.forward` and `tab.reload` use the same default. A `back` or `forward` served from Chromium's own cache returns at once without the line, as on `main`. Tern and cmux tabs and raw `page.goto` are unchanged.

## Why

`load` waits for every image, script and frame, so one that hangs holds back a page whose text arrived in the first second. On two such local pages, agent runs on WebKit took 45 s less on average (8 of 8 pairs faster, 95% interval 26 to 69 s), with every answer right on both.

**The decision to make:** the default wait now ends 2 s after parsing instead of at `load`. The cost is content a page builds only in its `load` handler: behind an image that takes 4 s, `main` returned it, and this branch returns without it, plus the line above.

- **2 s, not 0.** Over 78 loads of 40 public sites, 23 had under 90% of their final text when parsed. Two seconds later, none did.
- **Only the default is capped.** A caller who asks for `load` needs all of it.
- **A line, not an error.** The page is usable, and an error cost the agent a second call.

The page goes on loading, which exposed three bugs `main` already has, so this builds on their fixes: #24493, #24492 and #24516. Related: #14420, #14421 and #24449.

**Very heavy pages on Chromium:** Chrome itself takes longer with each visit to a page of 1,500 SVG images. With one more hanging and `timeout: 8`, the first `goto` returns after about 3 s and the second after 5 to 8 s; `main` times out on both. Reads after that can still time out, and an `evaluate` can close the tab, as on `main`.

## Testing

- Live, `main` against this branch in headless Chromium and WebKit: the table, redirects (slow ones, and to a 204, a download or a `mailto:`), hung frames, dialogs during load, back, forward and reload.
- The agent runs used Opus 5.6. They ran before the last redirect fixes, and the 6 theverge.com opens on a build with only the cap.
- Three test cases across Chromium and the WebKit driver. All fail with the source reverted.

Not run: a real Tern window or cmux.

Review first: `navigateMainFrame` in `navigation.ts`, then `#awaitNavigation` in `tern/tern-tab.ts`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
