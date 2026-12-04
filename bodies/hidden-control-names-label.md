## What

In one of my sessions an agent's click on a radio `observe()` had just listed timed out after 8 s, and it then clicked labels through `evaluate` ten times; now that timeout names a selector for the exact label that takes the click.

| click on a checkbox or radio whose `<input>` the page hides behind its label (Chromium) | `main` | this PR |
|---|---|---|
| `pointer-events:none`, moved off-screen or zero-size, label wrapping it or `for=` | `timed out after 8000ms; the element never became clickable (last check: pointer-events:none)` | same wait, then `(last check: pointer-events:none; click its label instead: label[for="x"])` |
| every label holds a link or other control, or no CSS selector matches the label alone | as above | unchanged |
| the input shows up before the deadline | clicked | clicked |

## Why

Design systems (the US government's among them) hide a checkbox's or radio's `<input>` from the pointer and draw the `<label>` as the control. `observe()` lists the input, so clicks target it and time out, with no word about the label. In a month of my sessions this hit four forms.

Change: in `actionableClickPoint` (`interactions.ts`), while a left click is refused for the target's own `pointer-events:none`, `zero-size` or `off-viewport`, a new page function `labelToClick` runs in the same page call as the hit test, its errors leaving only the hint out. For an enabled, non-inert checkbox or radio in the document it takes the first visible label holding no other interactive content or custom element, and returns the first of `#labelId`, `label[for="id"]`, `label:has(#id)`, `label:has(input[name][value])` that matches that label and nothing else. The deadline refusal carries it.

Decision: keep the wait. Refusing at 0.5 s instead cut the fixture to 0.55 s and Haiku's form time from 42 to 15 s, but it failed clicks `main` completes: an input a script reveals after 1.4 s, through `tab.check()`, which has no `waitUnobscured`. Related: #21654 clicked through the label instead, and its review rounds kept finding clicks confirmed on the wrong element.

Non-goals: `display:none`, clipped, shadow-root and in-frame inputs (a bare selector would resolve in the top document), and inert labels; WebKit and Tern, whose hit tests are their own, so the CHANGELOG says Chromium.

## Testing

- Fixture page, the three shapes x wrapping and `for=` label x `tab.click(selector)`, `observe()` id and `tab.check()`, managed headless Chromium: `main` 18 of 18 time out at 8.0-8.2 s naming no label; this branch the same 18 time out naming one, and clicking each named selector checks its control (`checked` read back, 18 of 18). An input animating into place clicks at 1.46-1.51 s on both.
- Agents filling a local form with three such controls, 8 paired `main`/branch runs per model: Haiku 7.9 -> 6.0 cells (95% interval of the difference -3.1 to -0.4), `evaluate` label clicks 0.50 -> 0.13, passes 7/8 -> 8/8, wall time 41.0 -> 32.8 s (-24 to +10 s, not resolved). GPT-6.1 Sol neutral: 5.1 cells and 8/8 passes on both, 33.1 -> 32.5 s.
- New test: four hidden shapes time out naming their label, a same-text decoy is left alone, a label that is a link is passed over for the control's other label, each named selector clicks its own control through `tab.click`, and an input revealed before the deadline still takes the plain click. It fails on `main` and without the link check.

```sh
bun test packages/coding-agent/test/tools/browser-interactions.test.ts -t 'names the exact label|transparent|custom-styled'
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
