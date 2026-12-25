## What

I made `setValue` on a macOS secure text field accept the field's own mask as confirmation, because on macOS 26 those fields read back as a private-use character the check didn't know, so a password that went in was reported as failed.

macOS password fields never show their text to accessibility: on macOS 26.1 they read back one `U+F79A` per UTF-16 unit. `setValue` only counted `● • ✱ ✺ *` as masks, so a password that landed still threw `AxFailed: wrote 8 characters, but the secure text field's value is not shown`, and the obvious next step for a model is to enter it again.

| `setValue("fakepw12")` on a password field that | field then holds | `main` | this PR |
|---|---|---|---|
| is empty | `fakepw12` | `AxFailed` 3/3 | succeeds 3/3 |
| holds a shorter password | `fakepw12` | `AxFailed` 3/3 | succeeds 3/3 |
| holds another 8-character password | `fakepw12` | `AxFailed` 3/3 | same |
| holds another 8-character password and ignores the write | the old password | `AxFailed` 3/3 | same |

The last two rows read back identically, so neither can be confirmed. Clearing the field first, as the Linux backend does, would tell them apart; I left that out to keep this to the read-back.

**Unchanged:** Linux, Windows, the shared check (`text_readback`), fields whose subrole is missing or unreadable, and `type` into an AppKit password field, which already succeeded.

## Why

A secure field's read-back can only confirm the length. In a month of my own sessions this failed in Screen Sharing's sign-in dialog 3 times in 2 sessions, each time with the password in the field.

I didn't add `U+F79A` to the shared mask list: it's an Apple private-use code point that can change between releases, and the list also decides for Linux and for fields with no secure subrole.

Review first: `shows_secure_mask` in `crates/natives/src/desktop/macos/ax.rs`. It needs the subrole actually read as `AXSecureTextField`, one character repeated to the written length, and a different read-back before the write. That last condition costs one more read of the field per write through `AXValue`.

## Testing

- **The table:** a small AppKit window left in the background, driven through each build's native addon on macOS 26.1. The app itself printed what its field held. `pässwörd-🔑`, 10 characters read back as 11 mask characters, also goes from `AxFailed` 3/3 to 3/3 successes.
- **Real dialogs, on an earlier revision without the read before the write:** Screen Sharing's sign-in and `osascript`'s hidden-answer dialog went from `AxFailed` 3/3 to 3/3 successes. Pressing OK in the `osascript` dialog returned the exact password.
- `a_secure_text_field_s_own_mask_confirms_the_write` fails when the check never accepts, and when the read before the write is ignored. The 233 accessibility tests pass: `cargo nextest run -p omp-natives --lib -E 'test(desktop::macos::ax) | test(desktop::ax)'`.
- clippy and rustfmt pass on this branch's lines on macOS, Linux and Windows.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
