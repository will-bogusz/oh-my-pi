## What

I could watch the slider move across the page and the agent cursor would still be back where it started. In five paired Chrome runs the arrow trailed the drag by 148 px at the median on main, 4 px here.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/e69ac883-5fc9-426f-ad05-cf6dc5c2718b">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/fc447ef6-7f38-4462-aace-470880fe9ff3">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/bd8b8abc-8f90-4679-9b33-90c1cc2562c1">
  <source width="440" srcset="https://github.com/user-attachments/assets/24fbf1ff-eaec-45bf-bffa-c7626aee50e9">
  <img width="780" alt="Same trusted input in Chrome: on main the toggle flips while the arrow is gliding, and the slider moves ahead of the arrow. The patched arrow follows the press and the slider." src="https://github.com/user-attachments/assets/bd8b8abc-8f90-4679-9b33-90c1cc2562c1" />
</picture>

## Why

The relay draws a pointer for input Chrome has acknowledged. A click sends the move and press back to back. The page gets the press while the arrow is still gliding, and the overlay holds the ring until it lands. Every move during a drag starts another glide.

A press now interrupts the glide and draws the ring at the point Chrome acknowledged. The arrow follows held moves and the release directly. After a long move that can mean a jump to the press, but it keeps the animation out of the input path and the ring under the tip. Ordinary movement still glides. No change to the input sent to Chrome, the arrow or its labels.

`Pointer.input` uses the buttons mask forwarded by `overlayInputOf` when present. The overlay doesn't see a cancelled press's off-page release, so relying on its gesture state alone would pin later hover moves too.

## Testing

Real relay server and extension, headless Chrome for Testing 153 on Linux. Click a toggle, drag a range, click a field, type and scroll. Read the tip and rings each frame against trusted page events. Each input was within 4 ms of schedule.

| | main | this PR |
|---|---:|---:|
| Press to ring, all three presses | 171–328 ms | 4–12 ms |
| Worst drag frame | 335 px behind | 9 px behind |
| Release to arrow at drop | 158–160 ms | 7–10 ms |

`bun test packages/browser-relay/test/overlay-pointer.test.ts` fails on main at the press mid-glide, and on the first unheld move if only the mask check is reverted. Relay and bridge tests passed. On Linux the combined browser test run passed 533 with one skip. `bun run check:ts` and `check:types` fail on unmodified main too (formatting and Tern UI errors at `16061606794`).

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
