## What

I wanted a cancelled or timed-out `press()`, `perform()` or `raise()` on macOS to stop sending, as the rest of the computer tool does.

Stopping a macOS computer call while its app was slow to answer could still raise the window, or pick a popup option, after you had stopped it. Each call reads the element before acting, and one read can wait up to 2 s for a busy app. A cancel that arrived during the last of those reads was never looked at again before the action went out.

These calls now check for a cancel right before they act. An app that takes 1 s to list a control's actions, with the run stopped 0.3 s into that read:

| Call | `main` | this PR |
|---|---|---|
| `raise()` | raises 0.7 s after the cancel, 5/5 | sends nothing, 5/5 |
| `setValue` on a popup | picks the option and returns success, 5/5 | sends nothing, 5/5 |

The same check now also comes before a press, a focus change (also the one before typed keys), a date write and inserted text. A request already handed to the app can still land, as before.

**Kept:** a popup whose app hangs past the 2 s limit may still open its menu after the cancel, so the call goes on to find that menu and close it. If the app stays hung through both 2 s tries, the menu can still open later and stay open, as on `main`. When takeover puts back the window it covered, that raise still goes out after a cancel, because it runs inside `control::cleanup`, where the check passes.

## Why

The user stops the call, and then a window comes up over their work or a setting changes anyway. For the popup, the script was also told the choice succeeded.

Neighbouring writes already check for a cancel beside the check that the user hasn't used the app (`check_press`); these eight sends had one of the two or neither. I kept the two checks separate rather than moving the cancel check into `check_press`, because mouse and key presses share `check_press` and already check for a cancel themselves.

Review first: `choose_action` in `crates/natives/src/desktop/macos/ax.rs`, which covers the raise, then `press_into_view` and `ax/popup.rs`.

## Testing

A small AppKit window that stays in the background and reports what it was asked to do, driven through each build's native addon on macOS 26.1. The table above is that window with a slow action list. More runs, counting what still landed after the stop:

| Run | `main` | this PR |
|---|---|---|
| Popup choice, slow action list, 0.6 s run timeout instead of a cancel | 3/3 | 0/3 |
| `raise()`, same timeout | 0/3 | 0/3 |
| Popup choice, app hung 3 s on opening it, cancelled at 1 s | 3/3 | 0/3, menu closed 3/3 |
| Focus, app frozen 1.5 s, cancelled at 0.3 s | 5/5 | 0/5 |
| Typing into a field, 0.25 s per request, cancelled at 12 points: field focused 1 s or more later | 5/12 | 0/12 |
| Press, 0.25 s per request, stopped at 24 points near its end: pressed later than the one request in flight | 4/24 | 0/24 |

With no cancel, press, raise, focus, date, popup, `setValue` text and `type` all still work.

`a_run_cancelled_before_the_send_sends_no_action` fails when either the press check or the raise check is removed, and also covers takeover's restoring raise. The macOS accessibility and control tests pass (`cargo nextest run -p omp-natives --lib -E 'test(desktop::macos) | test(desktop::ax) | test(desktop::control)'`, 618 tests), as do clippy and rustfmt on this branch's lines on macOS and Linux. Windows was not run; no Windows code changed.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
