## What

I changed omp's Wayland shortcuts so `press("ctrl+c")` works while a Russian, Greek or Hebrew layout is active instead of being refused.

On GNOME 50, across seven layout setups and ten shortcuts in GTK 4 and Qt 6, 119 of 140 now arrive as named, up from 101. None that was right changed.

| Active layout, with US also configured | `press` | main | this PR |
|---|---|---|---|
| Russian, Greek, Hebrew | `ctrl+c`, `ctrl+a` | refused | arrives as named |
| Russian | `ctrl+q`, `ctrl+[` | refused | arrives as named |
| Greek, Hebrew | `ctrl+q` | refused | refused |
| US, French | any | | same keys |

> **Wayland context.** An app gets a key position and reads it through the active layout, and omp cannot switch layouts. When that layout has no key for a shortcut's character, GTK, Qt and browsers look the position up in the other configured layouts.

## Why

`plan_keys` still asks `char_stroke` first, so whatever `main` can press is pressed the same way. Only when that fails, for a chord holding Ctrl, Alt or Super, does `KeyboardLayout::latin_shortcut_key` take over: it presses the first Latin layout's key for the character.

It refuses, as `main` does, when any configured layout types different ASCII with that key, because apps can take that shortcut instead:

- Greek has `;` on the Q key and Hebrew has `/`, so `ctrl+q` could arrive as Ctrl+; or Ctrl+/.
- Arabic types `}` with Shift+C, so `ctrl+shift+c` would fire an app's Ctrl+}.
- With US and French both configured beside Russian, `ctrl+a` is Ctrl+Q in one of them. GNOME adds the system locale's layout, so Russian and French on a US-English system counts. KDE may not report the active layout; this covers it.

Left as on `main`:

- `type`, and `press` of a single character with no Ctrl, Alt or Super.
- Hebrew `ctrl+/` presses the key Hebrew types `/` with. GTK and Qt take it; Chrome reads it by position as Ctrl+Q. omp cannot tell which app has the focus on Wayland.
- French `ctrl+/` and `ctrl+.` press the keypad's keys, which GTK 4 does not match. `ctrl+*` does the same on Russian, Greek and Hebrew.
- French `ctrl+[` holds AltGr, and Qt 6 takes it as Ctrl+(.

## Testing

`main`'s released addon against this branch on a GNOME 50 Wayland desktop. Each app logs what it received.

- **GTK 4 and Qt 6:** 101 of 140 arrived as named, now 119. These include `ctrl+*`, `ctrl+<`, `ctrl+(` and `ctrl+)` on plain US, and Russian beside French and US.
- **The other 21 are as on `main`:** 14 refused (`ctrl+q` on Greek and Hebrew, `ctrl+<` on Russian, and `ctrl+a`, `ctrl+q`, `ctrl+[` and `ctrl+<` with the three layouts). 7 are the keypad and AltGr cases above.
- **Arabic beside US, GTK 4:** `ctrl+c` arrives, refused on `main`. `ctrl+shift+c` is refused; without the check on Shift it fired Ctrl+}.
- **Russian `ctrl+shift+c`** presses the right key; GTK 4 ignores it, as from a real keyboard.
- **Firefox:** an earlier build of this branch delivered `ctrl+c` and `ctrl+a` on Russian and Hebrew. Those keys are the same now.
- **Not run:** KDE, other compositors, Chrome on Wayland (its note is from X11).
- `a_shortcut_takes_the_latin_layouts_key_only_when_every_layout_agrees` covers the choice, and `us_shortcuts_hold_shift_for_shifted_characters` holds US to `main`'s keys. Clippy, rustfmt and 70 Wayland tests pass.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution
