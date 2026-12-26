## What

I changed how omp presses keyboard shortcuts on X11 so the active keyboard layout can't turn one shortcut into another, like select-all quitting the app.

With US and French configured and French active, `press("ctrl+a")` reached GTK, Qt and Chrome as **Ctrl+Q**, reported as success. It now arrives as Ctrl+A.

| Configured layouts (active) | `press` | main | this PR |
|---|---|---|---|
| `us,fr` (French) | `ctrl+a` | Ctrl+Q | Ctrl+A |
| `us,ru` (Russian) | `ctrl+/` | Ctrl+. in GTK and Qt | Ctrl+/ |
| `ru,us`, `il,us`, `gr,us` | `ctrl+c` | refused | Ctrl+C |
| `us`, `fr`, `de`, Dvorak | 8 shortcuts | | same keys |

> **X11 context.** The keyboard has up to four layouts loaded and one active. An app gets a key position and reads it through the active layout, so a position planned on one layout and read through another is a different shortcut.

Review first: `Keymap::chord_group`, which picks the layout, then `X11Input::neutral_keyboard`, which locks it.

## Why

`type` already goes out through `NeutralKeyboard`, which switches to the first layout for the run and back. Chords skipped it, so they were planned on the first layout and read through the active one.

- **A chord with a character** is now planned on the first of the two leading layouts that has Latin letters and types the character, else on the first as before. It goes through `NeutralKeyboard` locked to that layout, and the user's layout is back afterwards.
- **Beyond layouts:** `NeutralKeyboard` also clears Caps Lock and sticky modifiers. With Caps Lock on, `press("a")` typed `A` and now types `a`.
- **Background keys** leave your layout alone. omp's own virtual keyboard is locked to the planned layout, and an app that takes sent events gets the layout named in the event.
- **Chords without a character**, such as Caps Lock or a layout switch, still skip it.

Still refused, as on `main`: letters when no Latin layout is configured (GTK and Qt ignore them from a physical keyboard too), or when the only one is third or fourth. Wayland is not touched.

## Testing

`main`'s released addon against this branch, on Xvfb. Each app logs the shortcut it received.

- **Takeover:** GTK 3, GTK 4, Qt 6 and Chrome, 13 layout setups, 8 shortcuts. 266 of 416 arrived as named, now 380, and none that was right changed. The other 36 behave as on `main`: 28 are refused, all with a single layout configured, and 8 reach only Chrome differently, such as `ctrl+/` on German as Ctrl+Shift+7.
- **Desktop target and `holdKeys`:** GTK 3 with four setups. `ctrl+a`, `ctrl+/` and `a` arrive in all of them.
- **Background, sent events:** xev gets `ctrl+a` with `ru,us` and `il,us`.
- **`press("ф")` with `ru,us`** works in all four toolkits, as on `main`.
- **The user's layout** was back after every run.
- **Background, virtual keyboard:** GTK 3 on an isolated Xorg with `ru,us`, one session: `ctrl+c`, `type("привет")`, `ctrl+a`, `press("ф")`, `ctrl+/`, `type("Мир")`, `ctrl+c`. All arrive as named; `main` refuses the Latin letters.
- `a_chord_uses_the_layout_with_latin_letters` covers the choice. `xtest_text_types_through_a_neutral_keyboard_state` (`--ignored`, starts Xvfb) now also presses `ctrl+/` with `us,ru` and `ctrl+c` with `ru,us` while Russian is active. Clippy, rustfmt and 165 Linux desktop tests pass.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution
