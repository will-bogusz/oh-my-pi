## What

I stopped Windows takeover clicks and shortcuts from being reported as failed when they had just opened a window, because an agent that believes the error does it again and opens a second one.

Ctrl+N in File Explorer went from reported as failed 6 of 6 times to 0 of 6, with one new window each time.

> **Takeover** brings the target window to the front, sends real input, then puts your window back in front. Default settings use it for shortcuts such as Ctrl+N, which Windows apps ignore in the background.

| Takeover input, no input from you meanwhile | reported as failed on `main` | this PR |
|---|---|---|
| Ctrl+N in File Explorer | 6 of 6 | 0 of 6 |
| Ctrl+N or a button that opens a form (WinForms) | 30 of 30 | 0 of 30 |
| A button that opens a dialog (WinForms) | 10 of 10 | 0 of 10 |
| Alt+F4 on the window you are in | 20 of 20 | 0 of 20 |

| Still refused, window left in front | `main` | this PR |
|---|---|---|
| You click another app, or another open window of the same app | 20 of 20 | 20 of 20 |
| You open a window of the same app yourself, while omp is holding a key | 10 of 10 | 10 of 10 |
| Another program pops up by itself | 10 of 10 | 10 of 10 |

Your window then comes back in front. If you were already in the target app, the new window stays in front.

## Why

Before handing the front back, takeover checks that you have not switched windows, so it does not pull you away from one you chose. That check took almost every other window for your switch.

It now also asks whether the window in front was on screen before the first key or click went out. You cannot switch to a window that did not exist, so a new one from the target's process, with no input from you seen in between, counts as opened by omp's.

- **Not "no input from you" alone.** Windows dates input in steps of about 16 ms, so a click of yours right next to one of omp's reads as omp's. A build that relied on it took the front back in 4 of 20 clicks on another open window of the app. This one did in none of 42; 23 of those got as far as the new check.
- **Known limit.** If you open a window in the target app within about 16 ms of omp's input, or one you asked for earlier appears during the takeover, omp takes it for its own and puts your previous window in front. The new one stays open behind it. `main` left it in front.
- **Still refused:** a window that was already open, and any window of another process. omp cannot tell your switch from the app's there, so it leaves that window in front. The error now starts with "the input was sent".
- **Closing the window you are in** (Alt+F4) also succeeds now.

## Testing

Windows 11 VM, WinForms fixture and File Explorer. A separate process stood in for the user; its 42 clicks landed 16 to 68 ms after the target came forward.

- Through the computer tool's own worker, `press("ctrl+n")` threw 3 of 3 on `main` after opening the window; here it printed `the input was delivered, and focus returned to …`.
- With Windows' default foreground lock: 10 of 10 failures on `main`, 0 of 10 here.
- A shortcut that opens nothing takes as long as before: 105 ms median of 30 on both.
- The live test `takeover_hands_the_foreground_back_only_from_a_window_its_input_opened` passed in 6 of 22 runs. In the other 16 Windows refused to bring the test's window forward before the new code runs; existing takeover typing tests failed the same way. With `input.rs` from `main` it fails on the reported error.
- `only_a_window_shown_since_counts_as_opened` covers the window check in the normal test run.

Review `moved_by_input` in `win32/input.rs` and `AppWindows` in `win32/window.rs` first.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
