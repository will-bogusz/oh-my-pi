## What

After an X11 fallback takeover the takeover line ended with "focus was not confirmed afterwards", even when my window was already active again, so I made the takeover read the window manager's active window after it hands back and report it the way macOS and Windows do.

A fallback takeover's line on X11 now says where focus went (headless X11, xfwm4, 3 runs each through the real `computer` worker):

| | `main` | this PR |
|---|---|---|
| End of the fallback line | `…; the input was delivered, and focus was not confirmed afterwards` | `…; the input was delivered, and focus returned to <app>` |

X11 takeover input calls now resolve to a `DesktopFocusReturn` instead of `null`: `previousPid` and `frontPid` are the processes of the window active before the takeover and of `_NET_ACTIVE_WINDOW` once the hand-back finished, and `handedBack` is true when the window active before the takeover was not the target and is active again. A window manager that keeps no active window still gives `null`, as does Wayland.

## Why

The X11 takeover already asks the window manager to reactivate the user's window and waits up to 400 ms for it; nothing read the outcome, so the worker could only say focus was not confirmed, including when a window manager kept the target. The read comes after that existing wait, which ends once the active window is no longer the target, so it adds no wait of its own.

- **`handedBack` is the property, not the request.** Windows reports a hand-back when its restore call succeeds; X11 has no such answer, since the window manager acts on a client message whenever it chooses, so the active window afterwards is the result.
- **Non-goals:** Wayland (its takeover has no active-window read), and the background route.

Related: #19531 (same file, other hunks; the two merge cleanly and the merged tree builds and passes `desktop::linux::x11`).

## Testing

- `cargo test -p omp-natives --lib desktop::linux::x11::input` on Linux. `the_active_window_is_handed_back_only_to_the_window_active_before` fails with the helper changed to Windows' rule (handed back whenever the target differed from the window before).
- Live, Ubuntu 24.04 Docker container, Xvfb, two GTK 3 windows (the user's, clicked first, and the target), `click(…, { takeover: true })` through the native session, a 5 ms poller on `_NET_ACTIVE_WINDOW` and the core focus. 10 takeovers per cell, `main` (`6db4edd21a3`) and this PR at `eeff8143341` (docs-only since):

| Window manager | `main` result | this PR result | Active window after the hand-back (poller) |
|---|---|---|---|
| xfwm4 4.18, focus-stealing prevention off | `null` 10/10 | handed back 10/10 | user's, 10/10 |
| xfwm4, prevention on, focus hint off, activate action none | `null` 10/10 | handed back 10/10 | user's, 10/10 |
| mutter 46.2, `focus-new-windows` smart | `null` 10/10 | handed back 10/10 | user's, 10/10 |
| mutter, `focus-new-windows` strict | `null` 10/10 | handed back 10/10 | user's, 10/10 |
| openbox 3.6 | `null` 10/10 | handed back 10/10 | user's, 10/10 |

  In every run at `eeff8143341` the poller saw the user's window active again between 19 ms before and 7 ms after the call returned (the poller lags by up to about 7 ms).
- The fallback line above: the real `ComputerWorkerCore` over the real native session, `win.click` on a GTK window that refuses background clicks (no XI2-MPX under Xvfb), `computer.takeover` `fallback`, 3 runs on `main` and 3 on this PR.
- Not run: a window manager that refuses the hand-back (none of the five configurations did, so `handedBack: false` is covered by the unit test only); a window manager that lists windows but names no active window (left at `null`); KWin, a real Xorg session, Wayland. `rust-check` on Linux, Windows and macOS.
