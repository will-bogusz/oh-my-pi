## What

I changed how omp presses keyboard shortcuts on Windows so `press("ctrl+c")` works whatever keyboard layout the app is using, instead of failing on a Russian or Hebrew one.

Across 13 layouts and 13 shortcuts, a test window now receives 168 of 169 as named, up from 90.

| Layout in the target window | `press` | main | this PR |
|---|---|---|---|
| Russian, Ukrainian, Greek, Hebrew, Arabic, Thai | `ctrl+c`, `ctrl+s`, `ctrl+z`, `alt+f` | throws `'c' is absent from the receiving keyboard layout` | arrives as named |
| Hebrew | `ctrl+/` | reports success, app gets **Ctrl+Q** | arrives as named |
| French AZERTY | `ctrl+1` | reports success, app gets Ctrl+Shift+1 | arrives as named |
| French AZERTY | `ctrl+-` | reports success, app gets Ctrl+6 | arrives as named |
| German, Swiss | `ctrl+=` | reports success, Edge does not zoom | Edge zooms in |
| Slovak QWERTY | `ctrl+=` | reports success, Edge zooms **out** | Edge zooms in |
| US, UK, Dvorak | all 13 | arrives as named | same key |

> **Windows context.** An app receives a shortcut as a virtual key (`VK_C`, `VK_OEM_2`) plus the modifiers held, not as a character. Windows gives letters, digits, `=`, `-`, `,` and `.` one virtual key for every country. Other punctuation moves between layouts.

Review first: `shortcut_key` in `win32/keyboard.rs`, the whole decision. `foreground::with_keys` calls it for chords holding Ctrl, Alt or the Windows key.

## Why

`main` asks the layout which key *types* the character. That is right for text and wrong for shortcuts: a Russian layout types no `c`, and Hebrew types `/` with the Q key.

- **Letters, digits, `=`, `-`, `,` and `.`** press that fixed virtual key.
- **Other punctuation keeps the layout's own key**, as on `main`, unless the layout has no Latin letters or needs AltGr, an extra Shift or an unshifted digit key for it. Then the US key is pressed.
- **What that leaves as on `main`:** 55 of Windows' 111 Latin layouts still have a punctuation key that apps can know by another US name. Swedish `ctrl+'` is the US `/` key, French `ctrl+;` the US `.` key. A person there presses the same key.
- **The cost** is in web pages that match `event.key`. German `ctrl+/` gave them `/` with Shift and now gives `#`. French `ctrl+-` and Swiss `ctrl+=` now give `Unidentified`, because those layouts have no such key. All three carry the right `keyCode`, which Edge's own zoom uses.
- **Default background calls** looked the key up before refusing the modifier, so a missing letter threw instead of falling back to takeover. The checks are swapped.

Not changed: `type`, and `press` of a single character with no Ctrl, Alt or Windows key.

## Testing

- Windows 11, a WinForms window that loads each layout and logs the keys it gets, `main`'s released addon against this branch: 90 of 169 as named, then 168, and none that was right changed. The other one is French `ctrl+;`, which presses the same key as on `main`.
- Edge, `ctrl+=` and `ctrl+-` three times each on US, German, French, Swiss and Slovak QWERTY: the zoom moved the right way in 15 of 30 presses, then 30 of 30.
- A background `ctrl+c` into the Russian and Hebrew windows threw `InputFailed` on `main`. It now gives the `BackgroundUnavailable` that starts the takeover fallback.
- After `alt+]` on German, whose key there is a dead accent, the next `press("e")` types `é`, as it does for a person. `type` is not affected. On `main` the shortcut typed `]` into the field.
- `a_shortcut_presses_the_named_key_on_every_layout` holds the lookups Windows 11 returned. Clippy and rustfmt pass for Linux and Windows.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution
