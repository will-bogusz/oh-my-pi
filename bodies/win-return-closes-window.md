## What

I stopped Windows background typing from failing when its Return had just submitted and closed a dialog, because the error reads as if nothing had been submitted.

On `main`, `win.type("name\n")` into a dialog whose OK button takes Return submits the text, closes the dialog and then throws `PostMessageW failed with Win32 error 1400`. `win.press("enter")` does the same.

| Text field in a dialog that Return closes | `main` | this PR |
|---|---|---|
| `type("zz\n")` throws after the dialog took `zz` | 19 of 20 | 0 of 10 |
| `press("enter")` throws after the dialog closed | 10 of 10 | 0 of 10 |

## Why

Background keys are posted as a key-down and a key-up. The key-down closes the dialog, so the key-up has no window to go to and Windows answers with error 1400, "invalid window handle". No window is left holding the key, so there is nothing to release and the call now succeeds.

- **Only a key-up is forgiven.** A key-down or character for a window that is gone still throws, so text after a Return that closed the window is not reported as typed.
- **Only when the key-up follows within milliseconds**, as in `type` and `press`. If a window closes during `holdKeys` or a gesture, the call still throws, since that error is the only sign the hold was cut short (10 of 10 on both).

## Testing

Windows 11 VM, WinForms dialog with a text field and an OK button that Return presses. `type("zz\nmore")`, where the dialog closes before `more`, still throws in 3 of 3 runs. Typing one character into a healthy app takes 4.8 ms, against 4.9 ms on `main` (median of 20).

`cargo test -p omp-natives --lib only_a_tapped_key_may_lose_its_window_before_the_release` on Windows passes, and fails with the fix off.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
