## What

When a click times out because the page is too busy to answer, the error used to read like my selector was wrong; now it says the page didn't answer and the selector may be fine.

| Page | `main` | This PR |
|---|---|---|
| Main thread busy (a long script, heavy canvas work), or held while leaving for a page that is slow to respond | `tab.click("#go") timed out after 8000ms; could not count matches: no answer within 1000ms` | `tab.click("#go") timed out after 8000ms; the page did not answer a match count within 1000ms, so the selector may be fine` |

Chromium only: WebKit already reports a page that stops answering as unresponsive, with its own recovery.

## Why

After a selector action times out, omp counts the selector's matches for up to 1 s so the error can say whether the element is missing or present but not actionable. When the page answers nothing in that second, `main` reported the probe's failure in the probe's terms, which reads as a selector problem even though the element is there. Across a month of our agent sessions this error came up 9 times; after it, three agents went on to click through `evaluate` or `clickAt` instead of `tab.click` for the rest of their sessions (64 cells).

Decisions:
- **Only what the probe saw.** The page did not answer; the text names no cause it cannot establish and gives no advice on whether to wait, retry or reload.
- **No "a navigation is pending" clause.** Chromium's loading events would supply it, but they arrive on a CDP session a prerender activation replaces under the same page, so the clause would go stale on exactly the pages that need it.
- Timing, and which elements match, are unchanged.

## Testing

- Reproduction through the browser tool's `run` entry on `origin/main` and on this branch, headless Chromium: a local page that loops forever after load, and a local page whose link target never answers, both give the left column on `main` and the right on the branch.
- In `packages/coding-agent`, `bun test test/tools/browser-queries.test.ts`: a new case clicks a button whose first pointer move starts an endless loop and asserts the message; with the `src` change reverted it gets `could not count matches: no answer within 1000ms`.
- A/B through headless `omp -p` on Chromium against a local dashboard whose first pointer move keeps its main thread busy for 20 s; every run met the timeout on both arms:

  | Model | paired runs | pass `main` / PR | next cell inspects the page, `main` / PR | next cell clicks via `evaluate`/`clickAt`, `main` / PR | cells, paired diff (95% CI) |
  |---|---|---|---|---|---|
  | Claude Haiku 5.5, thinking low | 9 | 9/9 / 9/9 | 7 / 7 | 0 / 0 | -0.11 [-0.33, 0.00] |
  | GPT-6.1 Sol, thinking low (3 runs per arm, unpaired: the service answered `at capacity` to 30 of 36) | – | 3/3 / 3/3 | 2 / 3 | 1 / 0 | – |

  No measurable change in what the model does next. The case for the change is that the error no longer points at the selector.
- `bun run check:types` in `packages/coding-agent` reports the same errors as `origin/main` on the same host.

---

- [ ] `bun check` passes
- [ ] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
