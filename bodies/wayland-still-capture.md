## What

On Hyprland a screenshot of a screen where nothing moved failed about half the time after a 5 s wait, so I made omp keep the screen share open between screenshots and close it 120 s after the last one.

On Omarchy 4.5 (Hyprland), 20 still-screen screenshots failed 9/20 on `main`, each after 5.1 s with `PipeWire frame timed out`; this PR succeeded 20/20 in 119–159 ms. On sway 1.11 the same run went from 0/20 to 20/20 (measured before v19.4.0, details below).

**Where:** only Hyprland, sway, river, labwc and wayfire, whose portals (xdg-desktop-portal-hyprland, -wlr) send frames only on screen changes. omp identifies the Wayland socket's owner. Other or unknown compositors keep `main`'s per-screenshot share lifecycle.

**GNOME and KDE:** the change does not keep the sharing indicator on between requests.

| | main (before v19.4.0) | this PR |
|---|---|---|
| Omarchy 4.5: 20 still-screen screenshots | 11/20; each failure after 5.1 s | 20/20 in 119–159 ms |
| Omarchy 4.5: screenshot → `zoom` (checks the layout) → screenshot, 10 tries | `zoom` 1/10, failing after 5.1–5.2 s | `zoom` 10/10; next screenshot 10/10 in 120–126 ms |
| sway 1.11, xdg-desktop-portal-wlr 0.8.4: one change on screen, then 20 still-screen screenshots | 0/20; each failure after 5.1 s | 20/20 in 114–135 ms |
| GNOME 50: 20 still-screen screenshots | 20/20 in 80–173 ms | 20/20 in 73–197 ms |
| GNOME 50: sharing indicator 3 s / 60 s after a screenshot | off / off | off / off |
| GNOME 50: gnome-shell CPU, full-screen `glxgears`, 60 s after a screenshot (3 runs; no omp: 73–84%) | 72–74% of a core | 75–86% |

## Why

A new ScreenCast stream from xdph or xdpw often gets no frame within 5 s on a still screen; a kept stream already holds the last one. On GNOME a new share got its first frame 10/10 times in 117–152 ms, while a kept one left the indicator on for 120 s and raised gnome-shell from 72% to 103% of a core under `glxgears` (measured before v19.4.0), so GNOME keeps `main`'s behaviour.

- `capture/share.rs`: `Shares::for_compositor` picks the path (including Nix's `.<name>-wrapped` and the `hyprland` link). `KeptShare` holds a stream and reader thread, returning a newer frame or, after 100 ms, the newest one. It closes after 120 s without a frame or layout request, on share end or stream/frame failure; the next capture asks the portal. Layout checks keep it unless the layout moved.

<details><summary>Other files</summary>

- `capture.rs`: the per-screenshot path is `main`'s code; both paths open PipeWire through `Connection::open`, with `main`'s flags and callbacks on that path.
- `mod.rs`: the name is `/proc/<pid>/comm` of the Wayland socket's peer. `pipewire.rs`: `state_changed`, `remove_buffer`, `DONT_RECONNECT`.

</details>

120 s: of 450 gaps between screenshots in local agent sessions before v19.4.0, two thirds were 120 s or less.

**Limits:** compositors are named, so dwl, cage or a renamed Hyprland keep `main`'s failures. A screen that never changes after the share opens still times out: on sway with nothing changing, 20/20 failed on both builds (measured before v19.4.0).

## Testing

- Real `computer` path on fresh Omarchy 4.5 (Hyprland 0.56.2, xdph 1.4.1), Fedora 44 sway 1.11 and GNOME 50.6 VMs (measured before v19.4.0): the table; Omarchy and GNOME rows on an earlier head, which differs only in name matching and setup sharing. Later head: sway 20/20 in 115–136 ms, `zoom` 10/10; GNOME 20/20, indicator off at 3 s and 60 s. The stream closed 121 s after a screenshot.
- On v19.3.0 (`828ffec8b12`), through its readable-mapping-or-fd read (PipeWire 1.6.11, xdpw 0.8.4, producer offers MemFd only): `main` 0/20, each timing out after 5.1 s; PR head 20/20 in 118–140 ms, `zoom` 10/10. Omarchy and GNOME rows are earlier measurements.
- `share.rs` tests (scripted stream, injected clock): the compositor table, held frame on a still screen, idle close, lost frame, ended share, failed capture, layout check keeps or replaces.
- `cargo test -p omp-natives --lib -- wayland` and `rust-check` on Linux (measured on v19.3.0, `828ffec8b12`).

Not run: KDE, river, labwc, wayfire.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


