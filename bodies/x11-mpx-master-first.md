## What

On Linux Mint's Cinnamon desktop, the first background click or key of an omp session crashed Cinnamon or the GTK 3 `csd-background` in 10 of 40 fresh sessions (Cinnamon itself in 7); I changed the order so the virtual pointer joins a new master pair only after that pair exists.

For a pair not listed before the hotplug probe was plugged (added by this session, or by another meanwhile), the session plugs a second uinput pointer and attaches that; the probe stays unattached on the core pointer until the session ends. An older pair takes the probe as before.

## Why

muffin and GDK look up a slave's master when they process its enable event, with no NULL check. On `main` the probe is enabled before the new master exists, then attached to it, so a lagging client finds the slave on a master it has not heard of and crashes (`_clutter_input_device_add_slave`, `_gdk_device_add_slave`).

Unplugging the probe instead fails: Xorg gives the next device the lowest free id (`dix/devices.c`), so the fresh pointer inherits the probe's id and its pending enable event.

Related: trycua/cua#8197 reports the same crash in another project.

## Limits

- A session that replugged shows one more idle `OMP MPX … uinput pointer` in `xinput list` until it ends; a reused pair plugs nothing extra.
- That costs a hotplug: median first call 315 → 365 ms (click), 495 → 548 ms (key).
- If Cinnamon stays frozen through a short session, the next session's device can inherit a freed id's stale event and crash it, as on `main`; not reproduced.
- A pair another session adds and releases while our probe is plugged is handled by the pre-probe snapshot but untested: no hook forces that interleaving.
- Not run: desktops besides Cinnamon and Openbox, Mint 22.3 / muffin 6.8, multi-monitor. KDE Plasma on X11 stays refused.

## Testing

Mint 22.2 under KVM: Cinnamon 6.4.14+xia, muffin 6.4.1+xia, Xorg 21.1.12, GTK 3.24.41. Each try restarts lightdm, sends one background input to a GTK window behind a focused one and checks crashes, landing and focus. "Forced" pauses Cinnamon 2 s across the input. v19.4.5 vs branch, alternating, 2026-12-06:

| first input | v19.4.5: sessions with a crash | branch | unplug variant |
|---|---|---|---|
| click, forced, 10 (`1642e93`) | 10 | 0 | 10 |
| key, forced, 10 (`1642e93`) | 10 | 0 | 10 |
| click, 20 (`8bf76cb`) | 5 (Cinnamon 4) | 0 | |
| key, 20 (`8bf76cb`) | 5 (Cinnamon 3) | 0 | |

`8bf76cb` replugged only for a pair the session added, as every run here did. All inputs landed, focus kept; a second input and a later process reusing the pair landed 10/10; Openbox 20/20, no crash.

CI runs no X11 test. At `1642e93` on the guest (Xvfb for the third), these pass and each fails with its decision reverted:
- `a_client_catching_up_late_finds_no_slave_on_an_unannounced_master` (new) replays hierarchy events as a lagging client sees them; fails on `main`'s order and the unplug variant.
- `a_session_hands_its_pair_to_the_next_without_removing_it` now checks a reused pair plugs only the probe; fails when every session replugs.
- `a_server_that_never_binds_the_slave_gets_no_pair` (unchanged) fails when the pair is claimed before the probe.

`cargo test -p omp-natives --lib desktop::`: 389 passed; clippy and rustfmt clean on Linux.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution
