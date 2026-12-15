## What

One thing I noticed is that it's not a great experience when the cursor lags heavily behind the action that's being taken, like a highlight showing up that isn't reflected very closely to real time by the cursor's motion itself, or a drag.

In a Chrome tab omp drives through the relay, a press ring used to appear 171–328 ms after the page already had the press, and the arrow trailed a drag by about 150 px; now both are on the press within 12 ms and the arrow stays within 9 px of the drag.

While a button is down, and on its release, the arrow is placed on the point Chrome acknowledged instead of gliding there: a glide in flight is cut short and the ring draws at once. Moves with no button down (hover, the rest pose) still glide. The arrow's look, labels and trip planner are unchanged, as is the input omp sends.

## Why

> **Relay overlay context.** The relay extension draws an arrow at each pointer input Chrome has acknowledged, glides it there over 140–380 ms, and rings the point on a press.

omp's browser tool sends a click's move and press back to back (`clickPoint` does not await the move), so unless the arrow is already there, the page has the press while the arrow is still gliding, and `main` holds the ring until the glide lands. A drag's held moves each restart the glide from wherever the arrow is drawn, so it barely moves during the drag and reaches the drop after the page has it.

Decisions:
- Rejected: delaying the press until the glide lands (the desktop agent cursor's 200 ms lead). The overlay never delays input, and a lead would slow every relay click.
- Rejected: ringing at once and letting the glide finish, which rings a point the arrow hasn't reached.
- A move counts as held by the pressed-buttons mask it was sent with, which the relay bridge now forwards: the overlay never sees the release of a press omp cancels off-page, so the gesture alone would pin later moves. Without a mask it falls back to the gesture.
- Cost: a click right after a long move jumps the arrow the rest of the way.

Read `Pointer.input`, `#place`, then `overlayInputOf` in the bridge.

## Testing

The relay extension and server built from `main` and from this branch, headless Chrome for Testing 153 on Linux, trusted input through the relay's CDP endpoint: click a toggle, drag a native range from 20% to 80%, click a text field, type, scroll. The arrow tip and rings were read from the overlay every frame; 5 paired runs, each input within 4 ms of its schedule.

| | `main` | this PR |
|---|---|---|
| Press ring drawn (toggle, slider, text field) | 171–328 ms after the page's press | 4–12 ms |
| Arrow at the press point | 171–294 ms after; on the slider, not before the drag moves it | 4–12 ms |
| Drag: arrow behind the held pointer, median / worst frame | 148 / 335 px | 4 / 9 px |
| Drop: arrow at the drop point | 158–160 ms after | 7–10 ms |

The 4–9 px left is one held step: each move is drawn once Chrome acknowledges it.

`bun test packages/browser-relay/test/overlay-pointer.test.ts` drives `Pointer.input` through a press mid-glide, held moves, a release elsewhere, and an unheld move after a press whose release never arrived; it fails with the `pointer.ts` change reverted, and at that last move with only the mask check reverted. The relay bridge tests and every package's type check pass; `check:rs` was not run (no Rust change).

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
