## What

Rework of omp cursors and styling re-imagine. No shadow actually feels better. I think the pixels do enough of it on its own.

The Chrome relay's pink arrow and cyan ring become a pixel arrow with a cream tip, an orange-to-pink fill and a dotted click ring. The color rises on press and stays up until release.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/1c609fc3-b322-4048-8be4-abcd574c229f">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/22172cbf-6282-4b0b-8e35-46628d5e647a">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/ea06143c-bb94-4be7-aba6-33570bb1a1ba">
  <source width="440" srcset="https://github.com/user-attachments/assets/79b86e26-8f3b-49f6-b297-a7d4a9f8ffb2">
  <img width="780" alt="The relay drags between two controls and clicks, on main and with the new arrow." src="https://github.com/user-attachments/assets/ea06143c-bb94-4be7-aba6-33570bb1a1ba" />
</picture>

## Why

After the ring fades, the arrow on main looks the same whether the button is down or up. The drag label can outlast the drag. The fill puts the cue in the arrow itself.

This changes the default relay artwork, not how Chrome receives input. With normal motion in a visible tab, a quick tap gets a 70 ms downstroke without holding up the click. Between actions the parked arrow dims without shrinking, since shrinking dropped parts of the one-pixel outline at 1×.

Related: #22967.

## Testing

Loaded the actual overlay bundle in an isolated Chrome extension and drove it through extension messages. The test worker replaced the relay background worker. The tip stayed on the press and followed a held drag, including moves that recovered a missed press or release. Checked zoom from 50% to 200%, the parked outline at 1×, capture hiding, expiry, Stop and disabling the arrow. A double click still showed one ring, and under reduced motion the ring faded in place.

```sh
bun test packages/browser-relay/test/overlay-*.test.ts packages/coding-agent/test/tools/browser-relay-background-bootstrap.test.ts
bun --cwd=packages/browser-relay run check:types
```

33 tests passed and the relay type check passed. The full `bun check` wasn't run.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
