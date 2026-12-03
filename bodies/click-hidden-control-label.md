## What

I kept seeing agents burn 8 s on a radio `observe()` had just handed them, then fall back to clicking its label through `evaluate`, so now a click on a checkbox or radio the page hides behind its label goes through that label, the way a person's click does.

| checkbox or radio whose real `<input>` is hidden from the pointer, wrapped by or `for=` its label (Chromium) | `main` | this PR |
|---|---|---|
| `pointer-events:none` input | waits 8 s, `never became clickable (last check: pointer-events:none)` | checked |
| input moved off-screen (`left:-999em`) | waits 8 s, `last check: off-viewport` | checked |
| zero-size input | waits 8 s, `last check: zero-size` | checked |
| input clipped to nothing, `for=` label | `could not confirm the click reached the element`, unchecked | checked |
| `<label for=x>` with its own transparent checkbox `#x` lying over it | `blocked: covered by <input#x>` | checked |
| input covered by another element, disabled, inert or `display:none`; a label whose centre is a link | refused | unchanged |

## Why

Design systems (the US government's, among others) move a checkbox's or radio's real `<input>` off-screen, clip it, shrink it to zero or make it `pointer-events:none`, and draw the `<label>` as the control. `observe()` still lists the input, so `tab.id(n).click()`, `tab.click(selector)` and `tab.check()` target it, and `isClickActionable` refuses it for its own style or box until the action times out. In a month of my own sessions this cost two 8 s timeouts on one form and ten hand-written label clicks on another. The reverse overlap failed too: a label that its own transparent checkbox lies over (a Material-style pattern) was refused as covered by that checkbox.

Change: `checkClickTarget`, a new page function around the hit test `checkClickActionable`, runs only before a click goes out. For an enabled, non-inert, labelled checkbox or radio refused for its own style, size or position, or clipped so its centre shows only an ancestor, it aims at the first point a label forwards to the control, scrolling that label into view if needed; the point must hold still across two checks. A cover on the label becomes the refusal, so `blocked:` and `waitUnobscured` still apply.

Decision: use the label only when the input itself is hidden, never ahead of it, so transparent GOV.UK radios (PR 14555) still take the click on the input. The cover checks before keys and drags (`refuseCoveredTarget`) are unchanged, and the reverse overlap is limited to a checkbox or radio over its own label.

Non-goals: `display:none` inputs (no box to aim from); WebKit and Tern, whose hit tests live in the engine and the page kit. On the same page omp's WebKit engine still times out on the off-screen and zero-size rows, so the CHANGELOG line says Chromium.

## Testing

- Fixture page with each shape, around and `for=` labels, driven through `tab.click(selector)`, an `observe()` id and `tab.check()` in managed headless Chromium, `checked` read back from the page: `main` 3 of 25 checked (18 timed out at 8 s, 3 unconfirmed, 1 refused); this branch 25 of 25 in 27-280 ms, one trusted `change` each. Same with the controls 3000 px below the fold.
- New cases in `browser-interactions.test.ts`: the eight hidden shapes by `observe()` id, the overlaid label, a label a page below its input; still refused with nothing sent: a label under an overlay, a label whose centre is a link, a textarea over its label, a disabled or inert input. Both cases fail with the fix reverted. The custom-checkbox, transparent-radio and slotted-button cases pass unchanged.

```sh
bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t 'hidden checkbox|through its label'
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
