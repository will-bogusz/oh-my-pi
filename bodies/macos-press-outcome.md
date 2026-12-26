## What

I changed what `el.press()` reports on macOS when the app answers with an error, because omp was telling the agent a press had failed after the app had carried it out.

`press()`, `perform()` and `raise()` now throw `AxUnconfirmed`, which already tells the agent to look before it retries. `AxFailed` is left for the replies that normally mean the request reached no handler.

Pressing Company on a new Contacts card, macOS 26.7.3:

| | `main` | this PR |
|---|---|---|
| The box afterwards | checked, 3/3 | checked, 3/3 |
| `press()` throws | `AxFailed: AX action 'AXPress' failed (AXError(-25200))` | `AxUnconfirmed: AX action 'AXPress' was requested, but its outcome could not be confirmed: the app answered with an error, which it can do even after carrying the action out (AXError(-25200)). It may already have taken effect: observe the window before retrying (e23's window could not be identified)` |

**Still throws:** the rest of the script's cell is lost, as before. Contacts replaces the box it just checked, so there is no control left to read the result from. That is also why that run could not name a window. When an unconfirmed action's element is gone, on macOS or Windows, the message now names the window its ref was read from.

## Why

> **macOS accessibility context.** A press is a request to the app, which sends back an error code. AppKit fills that code with the last accessibility error or exception raised while it handled the request, before or after the action ran.

So the same code comes back for a press that worked and one that did not, as the two test boxes below show.

`main` already treats two codes as unconfirmed (no reply, and `-25205`, which Finder sends after opening a file). Of 245 benchmark calls recorded with `-25200`, the reads that followed showed the press had landed in 236 (Contacts' Company box, Remove Phone and Edit, and Reminders' Edit Details) and settled nothing in 9.

- **Why list the failures instead of the unconfirmed codes?** Any code can be left over from a handler that ran. A missing element, disabled accessibility and an app without a handler normally mean none did, so those three stay failures. `-25206` (action unsupported) moves to unconfirmed; an action the element does not list is still refused before anything is sent.
- **Not changed:** `setValue()`. Its text-write error already says delivery may be partial, and in the 19 recorded writes with `-25200` whose field was read next, the text was not there. An option it picks in a popup still reports `AxFailed` on an error reply, before the popup is read back.

## Testing

Contacts and a window with two test check boxes, driven through the computer worker as a script does, with `main`'s addon and then this branch's:

| Press | State afterwards | `main` | this PR |
|---|---|---|---|
| Contacts, Company | checked, 3/3 | `AxFailed` | `AxUnconfirmed` |
| Toggles, then raises | checked | `AxFailed` | `AxUnconfirmed` |
| Raises first | unchecked | `AxFailed` | `AxUnconfirmed` |

`cargo test -p omp-natives --lib desktop::macos::` passes (505). `an_error_that_can_follow_a_performed_action_is_unconfirmed` fails when `Failure` and `ActionUnsupported` go back to being failures.

**Not run on macOS:** the new message ending. The macOS runs above came before it, and the error classification has not changed since. `cargo test -p omp-natives --lib desktop::capture_tests` covers it and passes on Linux (93).

`-25206` was only produced by a check box written to answer it after toggling; no app in the recordings showed it landing.

Review first: `element_action_result` in `crates/natives/src/desktop/macos/ax.rs`, then `name_unconfirmed_target` in `crates/natives/src/desktop/mod.rs`.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
