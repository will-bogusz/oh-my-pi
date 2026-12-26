## What

I moved the two off-window presses that omp sends around a macOS background click away from the window's edge, so a left click on macOS 27 no longer resizes the window it lands in.

On macOS 27.0.1, every background left click in a resizable window stretched that window up and left to the corner of the screen: 10 of 10 clicks before, 0 of 10 after.

| Background input, macOS 27.0.1 | before | after |
|---|---|---|
| Left click in a resizable AppKit window: window resized | 10 of 10 | 0 of 10 |
| Drag on a slider: a second press reached the slider | 10 of 10 | 0 of 10 |
| Click in a Chrome page: window moved and grew | on the first click, then stayed there | never |

The clicks themselves arrived once each, before and after.

## Why

omp sends two presses meant to hit nothing: one makes the window key in its own app, and one satisfies Chrome's check for a real user before the click. Both told the app they were one point past the window's top-left corner. macOS 27 treats that point as the window's resize edge, so the first press grabs the corner and the second one, sent at the screen's corner, drags it there. A drag sends only the first press, and AppKit hands that one to the slider about half a second later.

Both presses now carry the window position (-10000, -10000), which no resize edge reaches. Their screen positions are unchanged. I applied it on every macOS version rather than adding a version check, because the runs below show macOS 26 behaves the same with it.

Review first: `activating_press` in `macos/input.rs`. Typing and menu actions also use it to make a window key.

Not fixed here: accessibility reads that fail on macOS 27.2 (#19438) are a separate problem.

## Testing

A small AppKit app logged its presses, keys and window frame while another app was in front. Published 19.8.14, whose macOS desktop code matches `main`, was compared with a build of this change, 10 tries per case, on GitHub's macOS 27.0.1 and 26.7.3 machines. That build also held a separate change to takeover clicks, which these cases do not use.

- macOS 27.0.1: the table above.
- macOS 26.7.3: no resize and no second press, before or after.
- A fixed-size window on 27.0.1 kept its size in 10 of 10 clicks before the change. That case was not run after it.
- With a second window of the same app key, 10 of 10 key presses and 10 of 10 clicks still reached the target window, on both versions, before and after.
- Chrome registered one click per try in 10 of 10, on both versions, before and after.
- The test slider's value did not change in any run, on either version, before or after, so those runs show only the extra press.
- All 147 `desktop::macos::input` unit tests passed in that same build, including a new one for where the first press is stamped. Its check of the key-making press was added after that run, so that line is only type-checked.

Not run: macOS 15 or older, macOS 27.2, and Electron apps.

---

- [x] `bun check` passes
- [ ] Tested locally (run on GitHub's macOS machines instead, see Testing)
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
