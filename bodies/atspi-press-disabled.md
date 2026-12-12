## What

On Linux, `el.press()` on a greyed-out button came back as done while nothing ran, a press on a Qt button in a hidden part of its window ran it anyway, and `setValue` wrote straight into disabled fields and sliders, so I made them read the control's state first, the way the macOS press already does.

A generic press now reads the element's AT-SPI states right before the action, and `setValue` before its write. They throw `AxFailed` with nothing sent when:

| States the element reports | `press()` | `setValue` |
|---|---|---|
| neither `Enabled` nor `Sensitive` (what `ax()` already prints as `(disabled)`) | refused, macOS's wording: "the element reports itself disabled, so nothing was sent…" | refused, same wording |
| neither `Visible` nor `Showing` | refused: "the element is not shown, so a person could not click it…" | goes as on `main` |
| `Defunct`, or states unreadable | goes as on `main` | goes as on `main` |

Headless X11, 10 fresh launches per toolkit, the app's own handler counts:

| Control | `main` | this PR |
|---|---|---|
| Disabled button or check box, also one disabled after it was read: GTK 3, Chrome (incl. `aria-disabled` button and option) | `done`, handler ran 0/10 | refused, 0/10 |
| Same in GTK 4 | `AxFailed: AT-SPI action 'press' failed` | refused, 0/10 |
| Button whose parent was hidden after it was read: Qt 5, Qt 6 | `done`, handler ran 10/10 | refused, 0/10 |
| Disabled text field, `setValue("typed")`: GTK 3, Qt 5, Qt 6 | `done`, field reads "typed" | refused, unchanged |
| Disabled slider, `setValue("50")`: GTK 3, GTK 4, Qt 5, Qt 6 | `done`, slider at 50 | refused, unchanged |
| Enabled button, and one scrolled out of view: all five | `done`, ran 10/10 | `done`, ran 10/10 |

## Why

GTK 3 and Chromium answer a disabled control's action with success and run nothing, so the model is told the press worked; GTK and Qt take a text or value write on a disabled field; Qt runs the action of a button it hid. The macOS press has refused a disabled element since #18898, and Linux menu commands and the combo box's option choice already checked the same state.

- **Only the generic press is gated.** `perform("click")` still goes, as macOS refuses only `AXPress`; Qt 5, Qt 6 and GTK 4 list no press action on some disabled controls and keep `main`'s "unavailable" error.
- **Hidden is judged by `Visible` and `Showing` together.** A button scrolled out of view stays `Visible` in every toolkit measured, and a person can scroll to it. GTK 3 and GTK 4 hidden buttons still run (non-goal): GTK 3 keeps `Visible`, GTK 4 still reports a hidden button `Showing` and `Visible`.
- **`Defunct` passes:** Chrome reports only that state for a node that left the page, whose press keeps `main`'s error.

## Testing

- `cargo test -p omp-natives --lib desktop::linux::ax` on Linux: 49 pass. `a_press_reaches_only_an_enabled_button_a_person_could_see` fails with either press check removed, or with the `setValue` check removed.
- Live, Ubuntu 24.04, Xvfb with openbox and the AT-SPI bus, X11: GTK 3.24 and GTK 4.14 (PyGObject), Qt 5.15 (PyQt5), Qt 6.4 (PyQt6) and a Chrome 159 page, driven through the native session's `axPerform` and `axSetValue` (what `el.press()` and `el.setValue()` call); `main` (`6db4edd21a3`) and this PR at `b59d0b3225c` (only formatting and a test changed since), 10 launches each.
- Not run: Wayland (same AT-SPI code), Electron, Firefox, LibreOffice. `rust-check` on Linux.
