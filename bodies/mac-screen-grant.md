## What

I stopped `computer` on a Mac from asking macOS over and over whether screen recording is allowed, because each answer takes longer than listing every window.

A window screenshot drops from 229 to 164 ms and a window list from 15 to 1 ms, with the same pixels, coordinates and windows.

| Median on one Mac, macOS 26.1 | main | this PR | Saved per pair of runs: median (range) |
|---|---|---|---|
| Window list, or finding one window | 15 ms | 1 ms | 14 ms (13 to 18) |
| Screenshot, 1760×896 window | 229 ms | 164 ms | 64 ms (48 to 90) |
| Zoom, same window | 244 ms | 164 ms | 86 ms (66 to 156) |
| Screenshot, 3392×2166 window | 263 ms | 196 ms | 73 ms (−32 to 189) |
| Zoom, same window | 259 ms | 191 ms | 76 ms (47 to 123) |

The check slows down on a busy Mac: a run that started at a load average of 45 saved 188 ms per screenshot (51 to 612 by pair).

Checks in omp's process fall from 7 to 2 per screenshot, 9 to 3 per zoom, and 1 to 0 per window lookup, which `ax()` and window input also make. No answer is stored, so permission withdrawn before the image is taken is noticed as on main:

- **Window lists** ask only when macOS reports a window as unshared, the only case the answer affects. With the permission granted there are normally none.
- **After a capture,** rereading the display layout no longer asks. It needs no permission.
- **Before a capture,** the capture helper makes its own check, so omp drops the one just before it. macOS 12 and 13 have no helper and keep it.

## Why

`CGPreflightScreenCaptureAccess` looks like a cheap flag read. With the grant held by the app that launched omp, it is a blocking request to macOS's permission service: about 14 ms here, against 0.5 ms to read the window list.

**Rejected:** remembering a "yes" for a second. It saved slightly more, but permission withdrawn in that second made windows vanish from the list and a screenshot report the window as closed.

**Left alone:** `listDisplays`, `capabilities`, the layout check before input, and `captureScoped`'s checks before and after its capture.

**One message changes:** if the helper is refused, the error now names the app to enable, as omp's other permission errors do.

## Testing

- **Timing:** release addons of `main` 197d70f47b6 and this change. Six pairs of fresh processes per window in alternating order, four samples each, load average 6 to 25.
- **Through the tool:** `win.screenshot()` in an eval cell, three sessions per build, 18 samples each: median 279 ms on main, 191 ms here.
- **Same output:** the static window's screenshot and zoom PNGs, sizes and display metadata are identical across all processes of both builds. The larger window is a live page; its zoom and geometry match.
- **Permission withdrawn:** in a process macOS denies, with only the first check faked as granted, both builds give the same answers for window lists, window and desktop captures and `capabilities`, including a withdrawal mid-capture.
- **Unit tests:** `desktop::macos::capture`, 11 passed on this Mac. The new one fails if an ordinary window triggers the check.
- **Lint:** clippy passes for the macOS target (type-check on Linux), with no warnings in the changed files.

Not run: macOS 12 to 15, a real withdrawal in System Settings, and a second Mac. Where the check is cheap, this saves little.

Review first: `shared` and `layout` in `macos/capture.rs`, then `capture_mode` in `screen_capture_kit.rs`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
