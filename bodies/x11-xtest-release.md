## What

If omp got killed on X11 while the computer tool was holding Shift or the mouse button, it stayed held for the whole X session and everything I typed next came out in capitals; now a small watcher process lets go for it, the same way the macOS release helper (#15192) does.

With omp SIGKILLed while holding a key, Shift or the left button, it was still down 10 of 10 times on `main` and 0 of 10 with this change, at no measurable cost per click or keystroke (measured before v19.4.0).

## Why

X11 takeover and `desktop` input press through `XTest`, and Xorg keeps those keys and buttons down after the pressing client dies (`Xext/xtest.c` has no cleanup on close). omp releases them on success, error and cancellation, but a mid-call OOM, `kill -9` or Bun crash leaves the user's input modified. Releasing at the next omp start was rejected, as in #15192: the stuck key breaks input now, and there may be no next run.

The first pressing `XTest` call `posix_spawn`s one watcher (`x11/release_watcher.rs`): `/bin/sh` with its own X connection and a memfd holding each input's release. `send_xtest`, the one path every `XTest` event takes, arms a slot before the press and disarms it after the confirmed release. The watcher waits on a socket only omp holds; when it closes (omp died or the session ended), `cat` copies the memfd to the server. It ignores SIGTERM, SIGINT, SIGHUP and SIGQUIT, so a Ctrl+C that reaches it too still gets the releases out. A session's end closes the socket, waits up to 500 ms, then kills the watcher's process group, checked through a pidfd.

**Limits:** it needs `/bin/sh`, `cat` at `/bin/cat` or `/usr/bin/cat` and memfd (Linux 3.17). If the watcher cannot start within one second, or a slot write fails, the session runs as on `main`. A SIGKILL of the watcher itself or of omp's whole cgroup defeats it; the next pressing call starts a new one. Kernels before 5.4 keep an unchecked group kill. Background input (XI2-MPX through uinput, which the kernel cleans up) and Wayland are unchanged.

## Testing

Xvfb on Ubuntu 24.04 (glibc 2.39), omp's own `X11Input` in a holder process, 10 tries per cell (measured before v19.4.0):

| Holder ended while holding | main | This PR |
|---|---|---|
| SIGKILL during `holdKeys(["a"])`, `holdKeys(["shift"])` or `holdMouse` | 10/10 still down, each | 0/10, each |
| SIGTERM to the holder, or to the holder and the watcher together | 10/10 | 0/10 |
| Xvfb stopped for 1 s across the SIGKILL | 10/10 | 0/10 |
| Watcher SIGKILLed between calls, then the holder SIGKILLed | 10/10 | 0/10 |

Every try sent exactly one release. A missing `cat`, a failed slot write or an omp ignoring SIGCHLD runs as on `main`; a stopped or silent watcher is given up within a second, leaving nothing behind.

A takeover `keyChord` costs 0.42-0.45 ms on `main` and 0.42-0.43 ms here at 143 MB to 1.5 GB resident (median of 150); the watcher adds 0.5-1 ms to the first pressing call and holds 1.9 MB.

- `cargo test -p omp-natives --lib -- --ignored killed_holder without_a_release_watcher looks_up_no_host_name` 10/10, and `release_watcher::tests` (v19.3.0).
- Linux desktop tests on Xvfb, ignored included: 171/175; the 4 failing XI2-MPX tests (uinput hot-plug) fail the same on `main`.
- Release builds `natives-linux-x64-baseline` (glibc 2.17 floor holds) and `natives-linux-musl-x64-baseline`; `rust-check` on Linux.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
