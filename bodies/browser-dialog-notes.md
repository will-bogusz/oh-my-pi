## What

I wanted a page's "Wrong password" alert to reach the model instead of omp clicking OK on it without a word.

When the browser tool answers a JavaScript dialog itself (an alert, a beforeunload, or any dialog under `tab.setDialogs("accept" | "dismiss")`), the run now prints one line saying so, with the page's message quoted and cut at 80 characters, the same treatment the pending-dialog error already gives it:

```js
await tab.click("#login");
```

| | cell output |
|---|---|
| `main` | `(no output)` |
| this PR | `omp auto-accepted the page's alert("Wrong password")` |

- At most five lines per run, then `omp auto-answered more dialogs; only five are listed per run`, so a page alerting in a loop cannot flood the output.
- A dialog answered while no run is in flight prints with the next run, once, and counts toward that run's five.
- It goes out as a notice ahead of the result of a `tab.run` or `tab.call`, on both engines, so it survives a run that then fails. WebKit tabs read the host's queued events once more when a run or call settles, within its remaining budget; a failed read changes nothing. A dialog that read misses prints with the next call that reads events.
- A dialog the model answers (`tab.handleDialog`, a run's `page.on("dialog")` listener, `tab.setDialogs` while one is pending) prints nothing. The line reports omp's answer, not that the action worked.

Non-goals: return values, the dialog policy and which dialogs are answered are unchanged; cmux answers no dialogs. `tab.act()` and `expect` drop this line, and lines held from between runs, with every notice their internal calls raise, as on `main`.

## Why

A page answering a failed login with an alert left the model looking at an unchanged page; omp had shown and dismissed the reason. Only a confirm or prompt still waiting was mentioned.

Related: #19633.

## Testing

Headless, on this Mac, with a one-page fixture, one run per case, on `main` and this branch, for Chromium (Chrome for Testing) and WebKit (omp's ABKit host). Both engines gave the same output in every row:

| case | `main` | this PR |
|---|---|---|
| alert on click | nothing | `omp auto-accepted the page's alert("Wrong password")` |
| confirm under `setDialogs("accept")` / `("dismiss")` | nothing | `…auto-accepted…` / `…auto-dismissed…` |
| 50 alerts in one click; 7 inside one `evaluate` | nothing | 5 lines, then the "more dialogs" line |
| 500-character alert | nothing | message cut at 80 characters |
| alert from a timer between runs | nothing | printed in the next run |
| alert, then the run throws | the error | the line, then the error |
| page-armed `beforeunload`, link click (default / `dismiss`) | nothing | `omp auto-accepted the page's beforeunload("")` / `…auto-dismissed…` |
| confirm answered with `tab.handleDialog` | nothing | nothing |

Not run: relay and connected browsers (they share the Chromium code), and no model was run on it.

```sh
bun test packages/coding-agent/test/tools/browser-nav-frames-dialogs.test.ts packages/coding-agent/test/tools/browser-tern-tab.test.ts packages/coding-agent/test/tools/browser-in-process-run.test.ts
```

The Chromium test extends the auto-accept test (alert, auto-dismissed confirm, seven-alert loop). The WebKit test feeds three answered alerts between runs and four during the next one: five lines and the overflow line in that run, then a fresh alert in the next run prints once. In-process tests cover the final read after a return and a throw, a failing read, and a detached rejection during it; a WebKit case overlaps it with an older pull in both answer orders (each dialog once) and answers a pull after its run ended (held for the next run). Each fails with its production lines reverted. The Chromium tab resetting its count when a run ends has no CI test (it needs a dialog between runs, which only a timer raises).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
