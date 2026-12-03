## What

I stopped the Screen Sharing refusal from listing which characters of the typed text need Shift or Option, since that text can be a password and the list ended up in the tool output and the transcript.

`win.type(text)` into a macOS Screen Sharing window can't hold Shift or Option in the background, so it refuses with `BackgroundUnavailable`. By default the `computer` tool then reruns it in takeover and repeats the refusal in its note; with takeover refused, the refusal is the error. On `main` the refusal quotes each distinct character that needs a modifier; now it counts them:

| | Refusal text after `… cannot hold them to` |
|---|---|
| `main` | `type # ~ €; nothing was sent` |
| this PR | `type the 4 characters of this text that need Shift or Option; nothing was sent` |

What gets typed, when it refuses, and the takeover rerun are unchanged; only this message is. The change is `require_unmodified` in `crates/natives/src/desktop/macos/input.rs`.

## Why

The tool can't know whether the text is a secret, and on a remote screen it is often the sign-in to the other machine. Over a month of my own sessions, typing an admin password into Screen Sharing put part of it into the transcript 4 times, through the takeover note (`type ran in takeover because … cannot hold them to type <characters of the password>`). The text can also reach `type` without the model ever seeing it, such as a value a script reads from the clipboard. The count still says why the call needed takeover.

Not changed: `InvalidKey` for a character no key on the layout types still names that character, since the caller needs it to change the text.

## Testing

- Live, through the native addon with no takeover rerun: background `typeText` of `q#~€q#` into a Screen Sharing window, 3 runs each. The 19.4.2 release addon (`input.rs` is identical on `main`) quoted `# ~ €` 3 of 3 times; this branch quoted none 3 of 3 and read as in the table. `qå` gives the singular, and `qq` returns without a refusal.
- `cargo test -p omp-natives --lib remote_takeover_presses_modifier_keys_and_background_counts_what_needs_them` passes; with the characters quoted again in `require_unmodified` it fails.
- `rust-check` on macOS and Linux.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
