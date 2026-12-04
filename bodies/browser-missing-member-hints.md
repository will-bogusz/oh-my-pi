## What

My agents kept calling Playwright and Puppeteer methods that omp's browser objects don't have, like `page.$eval` on WebKit or `tab.waitForLoad`, and got a bare "is not a function", so now each of those calls says what to use instead.

| Where the call lands | Members that now throw a hint | The hint points at |
|---|---|---|
| `tab` handle in an Eval cell | `waitForLoad`, `waitForNavigation`, `snapshot`, `content` | `tab.waitFor` / `waitForUrl` / `waitForText`, `tab.observe` / `ariaSnapshot`, `tab.html` / `text` |
| `browser` in an Eval cell | `discover`, `claim`, `pages` | `browser.targets()` and `browser.open({ name, target })` for the user's pages, `browser.tabs()` for omp's |
| `tab.run` page on Tern and WebKit | `$eval`, `$$eval`, `frames`, `pdf`, `select`, `createCDPSession`, `target`, `deleteCookie` | `page.evaluate`, `tab.frame`, `tab.pdf` on Tern or a Chromium tab on WebKit, `tab.select`, `tab.waitForDownload` and the cookie helpers, `tab.clearCookies({ names })` |
| `tab.run` page on Chromium, Tern and WebKit | Playwright's `waitForLoadState`, `fill`, `getByText`, `getByRole`, `emulateMedia`, `keyboard.insertText` | Puppeteer's waits, `page.locator(sel).fill`, `text/` and `role/` selectors, `tab.emulate`, `keyboard.sendCharacter` (Chromium) or `keyboard.type` |

The errors stay `TypeError`s. Inside `tab.run` they also name the backend, for example `page.$eval() is not supported on the WebKit browser backend: run the read in the page with page.evaluate(...)`.

This extends what `main` already does: the prelude's `missingTabMembers` map, now also applied to `browser`, and the Tern page facade's `setExtraHTTPHeaders` and `page.on` refusals. On Chromium the run page's Proxy answers a Playwright name only where Puppeteer's page has no such member. No helper or alias is added.

As with `main`'s `tab.wait`, these members now exist, so probing code like `tab.snapshot?.() ?? tab.text()` gets the hint instead of its fallback. That probing showed up in 2 of 5,025 browser cells last month.

Non-goals: `waitForFunction` (Related: #19542 adds it) and cmux's page facade.

## Why

In a month of my own sessions, 15 cells across 8 sessions and 6 models died on one of these members. The model then had to find the replacement itself: one listed the page's prototype to find a cookie method, one fell back to clicking pixel coordinates after `page.getByText`.

## Testing

Live on macOS, one Eval cell per backend through the real browser prelude, omp's own headless Chromium and WebKit, against a locally served page, calling the 21 members above:

| 3 runs per side, 42 calls each | `main` | This PR |
|---|---|---|
| bare `is not a function` | 34 | 0 |
| hint naming the member and replacement | 0 | 34 |
| Puppeteer members Chromium has (`$eval`, `frames`, `pdf`, ...) | 8 succeed | 8 succeed |

A second cell ran the replacements on both backends: the waits, selectors, `locator().fill`, `page.evaluate` reads, `tab.frame`, `tab.select`, `setCookie` then `clearCookies({ names })`, `keyboard.type`, `observe`, `html` and `text`. All worked. Two were cut because WebKit refuses them: `tab.emulate({ media })` and `keyboard.sendCharacter`, now offered for Chromium only. Not run: `tab.pdf` on Tern, `tab.waitForDownload`, `browser.targets()` with a relay.

Model replay: Haiku 5.5 and GPT-6.1 Sol got a failed cell with `main`'s or this PR's error and wrote the next cell, which ran live. The next cell worked 39 of 40 times on `main` and 40 of 40 here; both sit at the ceiling, so this is inconclusive.

Regression tests, each failing with the source change reverted: a `browser-prelude-facade` row for `browser.discover`, a `TernTab` test for the Tern-only, Playwright, `keyboard.insertText` and Tern vs WebKit `pdf` hints, and a `browser-tab-worker-startup` case on real Chromium for `page.fill` and `keyboard.insertText` that also types into a focused input through the keyboard Proxy. On Linux the 11 affected browser test files pass and `check:types` reports the same errors as `main`.

Not run: Tern live. It shares `TernPageFacade` with WebKit.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
