## What

I changed `tab.screenshot` on Chromium to capture a page whose stylesheet never arrives, because the call failed and left every later screenshot in that tab failing too.

| | `main` | this PR |
|---|---|---|
| page whose head stylesheet hangs (3 of 3) | error after 6.5 s: "the page's renderer stopped drawing" | image after 5.9 to 6.0 s |
| then a page that loads normally, same tab (2 of 2) | error after 7 s | image in under 0.1 s |

If the page has still painted nothing 5.5 s into the call and is still loading, the call stops the load, captures the page without the missing style, and says so:

```
The page had drawn nothing because it was still loading, so its load was stopped to take the screenshot.
```

## Why

Chromium draws nothing until the stylesheets in the page's head arrive, so one blocked font or CSS host leaves nothing to capture. The text is already there: `text`, `observe` and `click` all work. An agent reaches such a page with `waitUntil: "domcontentloaded"`, which omp's own timeout message suggests.

The error's advice, reopening the tab with `kill: true`, led back to the same page and the same error.

- **Why stop the load:** while the stylesheet hangs, nothing else makes Chromium paint, and a load that timed out is already stopped the same way. The capture that was waiting then finishes, so it no longer blocks the next one.
- **Why so late:** a stylesheet that is only slow still gets its styled image, as on `main`: one that took 5 s did, after 5.4 s.
- **What it costs:** `main` waited until 6.5 s, so a stylesheet that arrives in that last second is now lost, along with any script or image still loading. The line tells the agent, and a reload brings them back.
- **What it doesn't reach:** a call with a `timeout` under about 6 s ends before the stop, and fails as on `main`.
- **What it leaves alone:** a page that has painted once or finished loading is never stopped, so a renderer that really died still gets the existing error.

`diffScreenshot` takes the same path. A relay tab does too, so there the load stops in your own Chrome, under the same condition.

## Testing

- Live in headless Chromium, `main` against this branch, with the table above.
- Stylesheets that took 2 s and 5 s: styled image, no line, and the page's later script still ran, on both.
- Unchanged on both, each in a fresh tab, 3 of 3: a stylesheet hung in the body, a hung image, a hung font, a page whose script stays busy for 3 s, and a loaded page. All took about 0.1 s or less, and none had its load stopped.
- One test: the hung page, then a normal one in the same tab. The hung-page part fails with the source reverted.

Not run: a relay tab.

Review first: `captureAfterFrame` in `screenshot.ts`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
