## What


I want browser tasks to take fewer calls, so I made `tab.snapshot()` work: GPT-6.3 Astra reaches for it the first time it looks at a page, and it always failed.

`tab.snapshot()` now returns the page's accessibility snapshot in Eval. GPT-6.3 Astra called it on its first look at the page in all 27 of my test runs on `main`, which answers `TypeError: tab.snapshot is not a function`: failed calls per browser task 1.2 → 0.2, calls per task 5.5 → 3.7.

The same nine short browser tasks on a local site, three runs each, Astra at low effort:

| per task | `main` | this PR | paired difference (95% interval) |
|---|---|---|---|
| Eval calls | 5.5 | 3.7 | −1.8 [−2.4, −1.3] |
| failed calls | 1.2 | 0.2 | −1.0 [−1.2, −0.8] |
| tokens, cached input included | | | −20.7k [−27.3k, −14.1k] |
| tasks solved | 26/27 | 27/27 | |

## Why

A session's prompt shows how to open a tab. The guide that names the ways to look at it comes with the first browser call's result, so the first look is a guess, and Astra's guess is `snapshot`. The page is open by then, but the cell failed, and looking again takes another turn.

In real sessions over three weeks, 9 of the 16 first browser calls that failed did so this way, all on Astra (6.2 and 6.3).

Decisions:
- The name works, rather than failing with a hint as `tab.navigate` and `tab.waitForLoadState` do in JavaScript: `ariaSnapshot()` is exactly what the call asks for, and a hint still costs the turn.
- The prompt doesn't change. I tried naming `tab.observe()` in the browser's one-line summary instead: it saved Astra 1.2 calls per task but cost Opus 5.6 0.4 more [0.1, 0.8].

Limits: wall time isn't a claim. 20 of 27 pairs were faster, but two runs with this change spent 30 s and 60 s in a wait the agent wrote for something that never came, which leaves the mean undecided. Code passed to `tab.run`, frames and element handles don't get the name.

## Testing

- `browser-prelude-facade.test.ts`: a real Python kernel sends `tab.snapshot()` as `ariaSnapshot`, and a real Chromium page answers it in JavaScript. Both cases fail with the source change reverted.
- The table is a blind comparison (arms named `p` and `s`, alternating order) of headless `omp -p` runs on omp's WebKit browser, on `main` and on `main` with this change.
- `bun check` passes on Bun 1.5.0.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
