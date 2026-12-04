## What

I want a browser action that can't find its element to say which page the tab is actually on, so an agent that got bounced to a bot check or a sign-in page sees that in the error instead of second-guessing its selector.

| Call on a tab redirected to an interstitial | `main` | This PR |
|---|---|---|
| Chromium `tab.click("#q")` | `failed fast after 2000ms; selector currently matches no elements — run tab.observe() …` | `… matches no elements; the tab is at http://127.0.0.1:PORT/check ("Just a moment...") — run tab.observe() …` |
| WebKit `tab.click("#q")` | `timed out after 2161ms: no element matches (wrong page or selector?) (0 match(es))` | same, then `; the tab is at http://127.0.0.1:PORT/check ("Just a moment...")` |
| WebKit `tab.waitForSelector("#q")`, no timeout | `WebKit browser dom timed out after 8998ms` | `tab.waitForSelector("#q") timed out after 8999ms: the tab is at http://127.0.0.1:PORT/check ("Just a moment...")` |

Chromium: the 2 s zero-match fail-fast and a selector timeout with no matches. WebKit: an action whose target matches nothing and a wait for an element to appear. A present-but-unactionable element, and a wait for one to go away, keep `main`'s errors.

## Why

Across a month of our agent sessions, 103 errors in 30 sessions said a selector matched nothing; in the ones we read, the tab usually wasn't where the agent thought (a redirect to a bot check or a sign-in page, a form already submitted). None named the page. On WebKit, a `waitForSelector` with no timeout didn't name the selector either: its reply deadline is clamped to the wait's own bound, so the wire's `dom timed out` error fired before the engine's "not matched" answer.

Decisions:
- **URL and title.** A challenge often keeps the requested URL; the title tells it apart. The URL drops credentials, query and fragment (`redactUrlForLog(…, "omit")`), so redirect tokens stay out of the transcript.
- **Read after the verdict, bounded.** Chromium tears the action down first, then asks the page for its title within the 1 s the match-count probe already has; WebKit asks Tern for `state` within 1 s or half what is left of the cell, else says `(as last reported)`. Either way the error adds at most that one read.
- **WebKit's clamped wait is reported as the wait timing out** only when the reply deadline was cut by the cell's bound; any other wire timeout keeps its error.

## Testing

- Reproduction through the browser tool's `run` entry, headless Chromium and omp's WebKit, on a local redirect to an interstitial: the table above.
- In `packages/coding-agent`, `bun test test/tools/browser-queries.test.ts test/tools/browser-tern-dom.test.ts`: a Chromium fail-fast click names the URL without its query, and a Chromium wait that times out names the page; on the Tern fake, a missing target names the page from `state` or falls back to `(as last reported)`, and a wait whose reply deadline fires names the page. All five fail with the `src` change reverted; a wait for an element to go away keeps `main`'s message.
- A/B through headless `omp -p` against a local fixture (a redirect to a "Just a moment..." page, a script redirect to a sign-in gate after load, a login that lands on a "Confirm it's you" step), stock settings, WebKit:

  | Model | runs per arm | pass `main` / PR | cells, paired diff (95% CI) | wall s, paired diff (95% CI) |
  |---|---|---|---|---|
  | Claude Haiku 5.5, thinking low | 27 | 27/27 / 26/27 | -0.48 [-1.04, 0.07] | +0.9 [-16.0, 17.4] |
  | GPT-6.1 Sol, thinking low (on a first draft that said `on <url>`) | 9 | 9/9 / 9/9 | 0.00 [-0.33, 0.33] | -1.6 [-6.0, 2.2] |

  No measurable change. Sol inspects the page before acting and met the error once in 18 runs. After a miss, Haiku's next cell inspected the page on both arms; the one failure on the PR arm stopped at the "Just a moment..." page as a challenge it should not get past. The case for the change is the error itself, not a measured gain.

- `bun run check:types` in `packages/coding-agent` reports the same errors as `origin/main` on the same host.

---

- [ ] `bun check` passes
- [ ] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
