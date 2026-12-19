## What

Re-imagining and restyling of computer/browser use cursor. I kept the extra cues for the two things you can't see from the arrow alone: keyboard input and scrolling. This change is just for the Chrome relay.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/48a4f19f-eb4e-496d-b431-ff5668358e0e">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/3607df9b-e8be-44b4-9fe8-162cfe2458a0">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/28ca73e1-5c59-4f06-9e30-41c4de2a0e78">
  <source width="440" srcset="https://github.com/user-attachments/assets/8003fc4a-1228-4431-b0b5-f3dc233f44e6">
  <img width="780" alt="In Chrome, keycaps stay by the arrow as Tab moves focus. Chevrons show scrolling and the Dragging label no longer lingers after release." src="https://github.com/user-attachments/assets/28ca73e1-5c59-4f06-9e30-41c4de2a0e78" />
</picture>

## Why

The pink label says “Typing” even for Tab, and “Dragging” can stay on screen after the drop. The arrow already shows when the button is down and the trail shows where it moved.

The keycaps stay beside the arrow even when focus moves elsewhere. They show keyboard activity, never the actual keys or where text went. The chevrons point both ways because the overlay doesn't get a scroll direction.

I'd replace the labels whenever the arrow is on and keep the same switch for both. Start with `Pointer.input` in `extension/overlay/pointer.ts` for how one cue gives way to the next.

Related: #22967.

## Testing

Loaded the bundled overlay with a test worker in isolated Chrome. Tab moved focus to the next field and the keycaps stayed beside the arrow. Checked a drag, a scroll into a corner, reduced motion and the switch in the settings sheet. Hiding the overlay for a screenshot matched the page with it removed.

```sh
bun test packages/browser-relay/test/overlay-*.test.ts packages/coding-agent/test/tools/browser-relay-background-bootstrap.test.ts
bun --cwd=packages/browser-relay run check:types
```

All 25 tests and the relay type check passed. Ran focused checks instead of the full `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
