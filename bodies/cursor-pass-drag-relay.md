## What

Re-imagining and restyling of browser and computer use cursor behaviors and experience. What I like about Wake is that it sort of dissipates as it travels but it's very clear that a drag is in motion.

The wake is a short trail in the agent's colors. In the Chrome relay it breaks into loose pixels behind the arrow. If the agent pauses mid-drag, the trail fades and the rim stays lit. Reduced motion shows just the rim.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/c9d0d923-6dba-4c3b-9c36-7f8537c1e67e">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/b7ab2c76-e10c-4b84-8ea7-8c2425478b29">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/d2590a1e-758f-4b1b-8b13-6692cb616bb1">
  <source width="440" srcset="https://github.com/user-attachments/assets/7618a8bc-265f-408f-bd20-c0f68f3f3cf9">
  <img width="780" alt="In Chrome the loose pixels trace the drag and fade during a pause. The rim stays lit until release." src="https://github.com/user-attachments/assets/d2590a1e-758f-4b1b-8b13-6692cb616bb1" />
</picture>

## Why

The “Dragging” label tells you what happened, but not which way the agent moved. On a quick drop the pointer can be at the destination before you see it move. The last stretch stays visible briefly without drawing a line across the whole page.

This changes the default look of the visible relay cursor, not the input sent to Chrome or the label. The trail follows up to 128 CSS pixels of the path Chrome acknowledged. Each mark fades within 700 ms, even if the button is still down.

Related: #22967.

## Testing

Loaded the bundled overlay in an isolated Chrome extension with a test worker. Replayed turns, a pause, an immediate drop and a switch between agents. The trail followed the bend, faded while stationary and didn't carry over to the next agent. Hiding the overlay for capture matched the page without it. With reduced motion the rim was visible and no trail was drawn.

```sh
bun test packages/browser-relay/test/overlay-*.test.ts packages/coding-agent/test/tools/browser-relay-background-bootstrap.test.ts
bun --cwd=packages/browser-relay run check:types
```

All 35 tests and the relay type check passed. Didn't run the full `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
