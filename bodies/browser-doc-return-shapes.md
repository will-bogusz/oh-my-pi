## What

We mined a month of my agents' browser sessions and kept finding cells that probed what `tab.screenshot()` returns or guessed at `tab.request(id)`'s fields, so this writes both into the browser guide.

The core browser guide (sent after the first browser call) now names `screenshot({..., path?})` and says it returns the saved file's path, and gains one Network line: `requests()` lists the tab's requests and `request(id)` returns one of them plus its response `body` when one was captured. The full reference and `docs/tools/browser.md` say the same. Two existing statements were wrong and are corrected: the reference said `request(id)` adds request bodies (it adds only the response body), and the docs said screenshot options take no output path (`ScreenshotOptions.path` exists on Chromium, Tern/WebKit and cmux).

| Paired runs against `main`, local fixture, managed Chromium | `main` | this PR |
|---|---|---|
| Haiku 5.5, read a JSON field from the network log: tool calls per run (17 pairs) | 4.8 | 3.4 |
| Haiku 5.5, same task: output tokens per run | 1045 | 712 |
| GPT-6.1 Sol, same task: tool calls per run (5 pairs) | 5.4 | 3.0 |
| GPT-6.1 Sol, save a screenshot to a named file: raw `page.screenshot` in `tab.run` per run (8 pairs) | 0.75 | 0 |
| Haiku 5.5, same task: tool calls per run (17 pairs) | 2.0 | 2.2 |

## Why

`tab.screenshot()` has taken `path` since `adbb616f49`, but neither prompt listed it, so agents saved to the default directory and copied the file, or rebuilt saving with raw Puppeteer in `tab.run`. Its return value was unstated: one mined cell called `Bun.file(shot.path)` on the returned string and crashed; others printed `Object.keys(r)` or wrote `r.path ?? r.file`. `request(id)` was described only as adding "request and response bodies", next to a `sizes.responseBody` byte count, and agents read `d.responseBody` and got `undefined`.

Left out after measuring: the `observe()` result shape, `null` from `text(selector)` when nothing matches, and `scroll(dx, dy, {selector})` for inner panes. Neither model hedged on `observe()` or hit a `null` read, and the scroll line cost Sol 1.5 more cells a run for the same passes.

## Testing

Headless `omp -p` per run from a worktree of `origin/main` and of this branch, a stock agent dir (no rules or skills), Will's browser, Tern and cmux off, `PI_BROWSER_WEBKIT=0`, `--thinking low`, arms in alternating order, scored from the event stream; every valid run of both arms passed both tasks. 95% paired bootstrap intervals per run:

- Network task, Haiku (17 pairs): tool calls -1.5 [-3.0, -0.1], output tokens -333 [-575, -148], `Object.keys`/`typeof` probe cells -0.8 [-1.5, -0.1]. Sol (5 pairs): tool calls -2.4 [-2.8, -2.0], since on `main` it reads the full reference to find `request`; output tokens -52 [-65, -39].
- Screenshot task, Sol (8 pairs): raw `page.screenshot` -0.75 [-1.00, -0.38]; every branch run used `tab.screenshot({path})`. Haiku (17 pairs): `cp` of the temp file -0.29 [-0.59, 0.00], but eval cells +0.47 [0.18, 0.76] and tool calls +0.24 [0.00, 0.47]: Haiku takes its first screenshot before the guide arrives, then retakes it with `path` rather than copying with `bash`. That is its cost for Haiku.
- The final prompts ran 8 Haiku pairs per task and 2 Sol screenshot pairs; Codex's turn-rate limit refused the rest of the Sol runs. The other Sol pairs and 9 of the Haiku pairs ran with the dropped lines above still in the branch, which do not touch these two tasks.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
