## What

I made `setValue` on a macOS secure text field accept the field's own mask as confirmation, because on macOS 26 those fields read back as a private-use character the check didn't know and the password writes I tested were all reported as failed.

On macOS 26.1, the password fields of Screen Sharing's sign-in and of `osascript`'s hidden-answer dialog read back one `U+F79A` per character. `setValue` only counted `● • ✱ ✺ *` as masks, so a password that landed still threw `AxFailed: wrote 8 characters, but the secure text field's value is not shown`, and the obvious next step for a model is to enter the password again. A field that reports the `AXSecureTextField` subrole and reads back one character repeated to the written length now counts as written:

| `setValue("fakepw12")` read back as | field's subrole | `main` | this PR |
|---|---|---|---|
| 8 × `U+F79A` | `AXSecureTextField` | `AxFailed: … value is not shown` | succeeds |
| 7 × `U+F79A` | `AXSecureTextField` | `AxFailed: … value is not shown` | same |
| 8 × `U+F79A` | unreadable or malformed | `AxFailed` | same |

The shared read-back check (`text_readback`) and every other platform are unchanged: the new check runs first in macOS's `verify_text_value` and needs the subrole actually read as secure, since an unreadable one only means "don't quote it". Read in `shows_secure_mask` (`crates/natives/src/desktop/macos/ax.rs`); `repeated` and `covers` are split out of the shared `masked`/`masks` so both use them.

## Why

A field that reports the secure subrole never shows its value through accessibility, so its read-back can only confirm the length, whatever character it repeats. In a month of my own sessions this failed in Screen Sharing's sign-in dialog 3 times in 2 sessions, each time with the password in the field and Sign In enabled.

I didn't add `U+F79A` to the shared mask list: it's an Apple private-use code point that can change between releases, and the list also decides for Linux and for fields with no secure subrole.

## Testing

Live on macOS 26.1, through the native addon, a fake 8-character password, 3 runs each. The 19.4.2 release addon stands in for `main` (`ax.rs` and `macos/ax.rs` are identical):

| Secure field | `main` | this PR |
|---|---|---|
| Screen Sharing's Password field, connected to a local server that only asks for a password | `AxFailed` 3/3 | succeeds 3/3 |
| `osascript` hidden-answer dialog | `AxFailed` 3/3 | succeeds 3/3 |

Every run read back 8 × `U+F79A`, and pressing OK on the `osascript` dialog after a branch write returned the exact password, so the write landed.

- `cargo test -p omp-natives --lib -- a_secure_text_field_s_own_mask an_unreadable_or_malformed_subrole mask readback` passes. `a_secure_text_field_s_own_mask_confirms_the_write` fails when the check never accepts, and when an unreadable subrole is allowed to confirm.
- `rust-check` on macOS, Linux and Windows.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
