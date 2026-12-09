## What

My #21941 left omp with two virtual pointers of the same name on a new master pair, so when udev re-registered them omp could attach the idle one and click at the user's own cursor; this gives the second pointer its own name.

This fixes a regression from #21941 (v19.4.8 to v19.4.10), flagged in roboomp's [blocking thread](https://github.com/can1357/oh-my-pi/pull/21941#discussion_r4815154098).

- The pointer plugged after the probe is now `<session> uinput routed`; discovery, the route check and teardown match the full name, so a probe under the routed pointer's id reads as gone and the call is refused with nothing sent, as v19.4.7 does when its one pointer is replaced.
- A reused pair plugs and names its one pointer as v19.4.7 did. The pair pool never reads slave names, so older omp processes sharing it are unaffected.
- If the routed pointer gets the probe's freed id, setup refuses with `InputBusy`, which is not cached: the next call reuses the released pair with one pointer.

## Why

A udev `change` uevent removes and re-adds both pointers, and Xorg gives each the lowest free id, so their ids can trade places. With equal names the route check attached the probe to the pair, and the press went out through the routed pointer, now on the core pointer, at the user's cursor.

The id check covers what names cannot: the routed pointer on the probe's freed id carries the probe's pending enable event onto the pair, the Cinnamon crash #21941 fixed.

## Limits

- The swap needs the routed pointer re-added first, which a global `udevadm trigger` does not do. After a mid-session swap the session refuses until it ends, as v19.4.7 does when its pointer disappears.
- A swap between lookup and attach leaves the probe on the pair, unused, until the session ends.
- The routed pointer re-added between the route check and the write, or taking another device's freed id while Cinnamon lags, is as on v19.4.7.

## Testing

Mint 22.2 (Cinnamon 6.4.14, Xorg 21.1.12) under KVM; the real cursor rests on a focused window counting presses, the target behind it. Throwaway pointers free ids, env-gated stalls (not committed) hold each window open, and re-adds are `change` uevents (routed pointer first when both). Rows ran on `f0b0776` (the head differs only in refusal text and CHANGELOG placement), 5 tries each:

| re-added | v19.4.9 | this branch |
|---|---|---|
| probe, onto a freed lower id; routed pointer binds on its old id | probe on the pair, press at the user's cursor 5/5 | refused, next call clicks the target 5/5 |
| probe, before the routed pointer is plugged | probe on the pair, no press 5/5 | refused, next call clicks the target 5/5 |
| both, between lookup and attach | probe on the pair, press at the user's cursor 5/5 | refused, nothing sent 5/5 |
| both, after a first click | second press at the user's cursor 5/5 | second call refused, nothing sent 5/5 |

One global `udevadm trigger --subsystem-match=input --action=change` between two natural clicks recovered 5/5 on v19.4.7, v19.4.9 and this head: the routed pointer came back on its own id and was re-attached.

Row one with Cinnamon paused across setup: it crashed 5/5 without the id check, 0/5 with it.

Natural timing: 10 click-first and 10 key-first Cinnamon sessions, no crash, all through omp's pair (median 369 and 551 ms); pair reuse by a later process 10/10; Openbox clicks 10/10.

The ignored live tests pass (Xvfb for the third); with the names made equal the first two fail, as does the new row in `desktop::` (389 passed).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution
