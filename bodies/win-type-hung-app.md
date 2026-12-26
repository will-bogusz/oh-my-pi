## What

I made background typing on Windows say when the app has stopped responding, so the agent looks before it types the same text again.

`win.type()` and `el.type()` post characters to the app's message queue. An app that hangs takes them when it wakes up, but on `main` the call reports plain success and the field still looks empty, so a retry types the text twice.

| `type("zz")` into a window that stopped responding | `main` | this PR |
|---|---|---|
| Script output | nothing | `type sent the text but could not confirm it arrived: window … is not responding; …` |
| Output warned, 6 s into a hang | 0 of 10 | 13 of 13 |
| Output warned, 0.3 s into a 9 s hang | 0 of 10 | 13 of 13 |
| Healthy app, 11 characters, median of 30 | 163 ms, no warnings | 163 ms, no warnings |
| Healthy app, 1 character, median of 30 | 5.0 ms | 5.1 ms |

A second `type("zz")` during the hang left `zzzz` in the field in all 10 runs on `main`. The call still succeeds. This is the outcome takeover typing already reports when it cannot see its text read; background typing now uses it too.

## Why

After the last character, the call sends the control's thread an empty message (`WM_NULL`). A thread that is reading messages answers at once. One that does not answer gets up to 3 s, the wait the Windows value writes already use, or no wait when Windows already counts the window as hung.

- **Not a refusal.** An app can hang between two characters, when part of the text is already queued, so "nothing was sent" would be wrong.
- **Not `IsHungAppWindow` alone.** Windows sets it only after about 5 s, and an agent usually types right after the click that started the slow work.
- **Cost.** Typing into an app that is busy but not hung now returns when the app reads again: 0.9 s instead of 14 ms for an app busy for 1 s, with no warning. An app stuck for longer costs 3 s.
- **What an answer means.** Only that the thread handles sent messages. A .NET app blocked in `Thread.Join` still does, so it gets no warning and its text lands later, as on `main` (0 of 10 warned on both). Nothing reads the field back.

Clicks, scrolls, drags and shortcuts posted to a hung app still report plain success; those calls have no unconfirmed outcome to use.

## Testing

Windows 11 VM, WinForms text field whose thread sleeps, `main` against this branch, plus the same scripts through the computer tool's own worker (`type` twice into a hung window: no output on `main`, the warning both times here).

`cargo test -p omp-natives --lib background_typing_reports -- --ignored` from a focused Windows terminal types into a healthy window, then into one that stops reading for 8 s. It passes here and fails with `input.rs` from `main`.

Review `unanswered` in `win32/input.rs` first.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
