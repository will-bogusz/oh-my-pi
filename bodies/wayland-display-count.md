## What

On Wayland, `computer.capabilities()` said `displayCount: 0` until the first screenshot, which reads as "there is no screen"; I made it leave the count out until a capture actually knows it.

On Omarchy 4.5 (Hyprland), the first `capabilities()` of a session reported `capture: true` next to `displayCount: 0`, and `displays()` returned `[]`. With this PR `displayCount` was absent there, and read `1` after the first screenshot, as before (measured before v19.4.0).

| Omarchy 4.5, fresh session | main (before v19.4.0) | this PR |
|---|---|---|
| `capabilities()` before any screenshot | `displayCount: 0` | no `displayCount` |
| after one screenshot | `displayCount: 1` | `displayCount: 1` |
| macOS, Windows, X11 | a number | the same number |

**Breaking for `@oh-my-pi/pi-natives` callers:** `DesktopCapabilities.displayCount` is now `displayCount?: number`. No production caller in this repo reads it; the native capability-shape test is updated. `computer.capabilities()` passes the object to scripts as it is.

## Why

The Wayland portal names the shared monitor only when a capture opens a ScreenCast stream, so before the first one the backend has no list of displays and cannot count them. A `u32` forced it to say `0`. The field is now `Option<u32>`: Wayland returns `None` while its display list is empty, and every other backend wraps the count it already computed.

- `desktop/types.rs`: `display_count: Option<u32>`; the "no backend" capabilities keep `Some(0)`.
- `linux/wayland/mod.rs`: `None` while `self.displays` is empty; capture or a successful geometry refresh can fill it.
- `linux/x11/mod.rs`, `macos/mod.rs`, `win32/mod.rs`: `Some(count)`, unchanged values.
- `packages/natives/native/index.d.ts` regenerated; `test/desktop.test.ts` now expects no `displayCount` on a fresh Wayland session and a number on every other backend; `docs/tools/computer.md` says the count is absent on Wayland until the first capture.

Rejected: reporting `1` before the first capture. The portal can share any monitor, or several, and the number would be a guess.

## Testing

- Live on a fresh Omarchy 4.5 VM (Hyprland 0.56.2, xdg-desktop-portal-hyprland 1.4.1, measured before v19.4.0) through the real path (`AgentSession` → eval → `computer` prelude → pi-natives built from `main` and this branch): `capabilities()` before and after the first screenshot gave the table.
- `display_count_is_unknown_until_the_first_capture` (`linux/wayland/mod.rs`): `None` with no displays, `Some(1)` once one is recorded. On `main` it doesn't compile, since the field is a plain `u32`.
- `cargo test -p omp-natives --lib -- wayland` on Linux; `scripts/rust-check` clippy and rustfmt on Linux, macOS and Windows (measured on v19.3.0, `828ffec8b12`). On ed5c9c16b8d the unit test passes, and with only the Wayland line put back to `Some(self.displays.len() as u32)` it fails (`Some(0)`, expected `None`).

Not run: `bun test packages/natives/test/desktop.test.ts` on a Wayland desktop. On headless Linux it covers only the "every other backend" side.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


