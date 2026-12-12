## What

I made `setValue` refuse a WinForms or Win32 text field or combo box whose window is disabled, like a form behind its own modal dialog, since it was writing the value there and the app's handler ran.

| `setValue` in a WinForms form with its modal dialog open, 5 tries each | `main` | this branch |
|---|---|---|
| TextBox in the form | returns success, `TextChanged` runs 5 of 5 | `InputFailed`: window N is disabled (behind a dialog, for instance); nothing was written. Ran 0 of 5 |
| ComboBox in the form | returns success, `SelectedIndexChanged` runs 5 of 5 | `InputFailed`, same message. Ran 0 of 5 |
| TextBox inside the modal dialog | writes 5 of 5 | writes 5 of 5 |
| TextBox in another form of the same app, on its own UI thread | writes 5 of 5 | writes 5 of 5 |

## Why

A modal dialog disables its owner window, not the controls in it, so UI Automation and `IsWindowEnabled` both still report the field enabled. The native write routes (`set_edit` sends `WM_SETTEXT`, `set_combo` sends `CB_SETCURSEL` and its notifications) checked only the control, so the write landed behind the dialog.

Both routes now call `ensure_window_enabled` after their reads, which run app code, and before their first write. It checks the control's top-level window and reuses the `InputFailed` kind and wording of the other disabled-window refusals.

In the same runs nothing else acted behind the dialog: the WinForms button and check box (the native-button route checks its window), the WinForms list item and RichTextBox (UI Automation itself failed), the WPF button and check box (the default-action press checks its window), and the WPF list item and text box (refused because the window was not in front).

## Testing

- On the fork's `windows-latest` runner (interactive desktop), a throwaway probe not in this PR opened a WinForms form and a WPF window, each with its own modal dialog, and printed `IsWindowEnabled(owner) = false` before each try. Every cell got 5 tries through `Worker::execute`. At `main` ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48945735455)), the TextBox write ran 5 of 5 and the other first-run cells 0 of 5. The ComboBox, RichTextBox and positive-control rows came later, and their `main` column comes from a run with both new calls removed ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48947217969)). That run reproduced the TextBox's 5 of 5. The branch column is from this branch's production code ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48949511362)).
- Unit rows on windows the test creates, in `edit_values_are_written_without_focus_and_refused_when_read_only` and `editing_an_unlisted_value_clears_the_previous_selection`. With the owner disabled, the write throws `InputFailed` and the text or selection stays unchanged. An EDIT in a popup the owner owns is still written. At this head ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48950724181)), removing `set_edit`'s call failed the first row and removing `set_combo`'s call failed the second, and all `desktop` unit tests passed. Its one failure, `touch_session_reports_tracked_changes_until_close` in the merged-tree step, also fails on `main` ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/48950394114)).
- Not run: upstream CI runs no Windows Rust tests, so these rows run only on Windows (`cargo test -p omp-natives --lib desktop::win32::value_write`). Linux and Windows clippy and rustfmt passed.

Review first: `ensure_window_enabled` in `win32/value_write.rs` and its two calls.

## Checklist

- [ ] `bun check` passes
- [ ] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
