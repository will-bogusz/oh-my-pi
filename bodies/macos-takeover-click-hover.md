## What

I made macOS takeover clicks and mouse holds move the pointer to the target before pressing, so Blender and apps like it act on the click instead of ignoring it.

In Blender 5.3.1, a takeover click on a button ran it 0 of 10 times before and 10 of 10 after.

## Why

omp clicks in Blender, Unity, Godot and Unreal only by takeover, because they drop background input. A takeover click jumped the cursor to the target and pressed. The jump sends the app no mouse move, and Blender presses wherever it last saw the pointer move, so the button did nothing while omp reported a normal click.

Clicks with modifiers, drags and scrolls already sent a move first. Plain clicks and holds now do too, through the same step, so there is no special case left for modifiers. Clicks and holds aimed at the whole desktop or a display share this code and get the move as well.

The cost is one extra mouse move and a 12 ms wait per click or hold. Hover effects that need a mouse move now show just before the press. Background clicks are unchanged.

Review first: `global_click` and `post_arrival` in `macos/input.rs`. The check that a table row is still under the pointer runs after the move, right before each press.

## Testing

Published 19.8.14, whose macOS desktop code matches `main`, was compared with a build of this change on GitHub's macOS machines, 10 tries per case. That build also held a separate change to background clicks, which takeover does not use. The test app's button acts, like Blender's, only if the last mouse move was on it.

| Takeover input that worked | before | after |
|---|---|---|
| Click, Blender 5.3.1, macOS 27.0.1 | 0 of 10 | 10 of 10 |
| Click, test app, macOS 27.0.1 | 0 of 10 | 10 of 10 |
| Click, test app, macOS 26.7.3 | 0 of 10 | 10 of 10 |
| Hold, test app, macOS 26.7.3 | 0 of 10 | 10 of 10 |

- Each click still delivered exactly one press.
- All 147 `desktop::macos::input` unit tests passed in that same build, one of them from the other change. The takeover test now also covers the move coming before the first press. Its last case, that a table row is checked after the move, was added after that run and is only type-checked.

Not run: Unity, Godot and Unreal.

---

- [x] `bun check` passes
- [ ] Tested locally (run on GitHub's macOS machines instead, see Testing)
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
