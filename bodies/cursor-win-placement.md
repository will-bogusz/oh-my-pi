## What

I fixed the agent cursor showing up over other apps on Windows when the agent was working in the window behind them.

<img width="800" alt="Windows 11: the agent cursor aimed at the white window appears over the gray cover before the fix and stays behind it after." src="https://github.com/user-attachments/assets/cce7a412-8b68-4ad6-a888-cdc8a67b7d31" />

The arrow follows the target window and clips at its edges. A popup covers the arrow too, even in the same app, unless the popup itself is the target. If the window disappears or its owner can't be verified, the cursor hides without interrupting the action.

## Why

The cursor always asked Windows to stay on top. Moving it just below the window covering the target isn't enough: [placing it after an always-on-top window can make it always-on-top too](https://devblogs.microsoft.com/oldnewthing/20200101-00/?p=103285).

Review `place` in `win32/overlay.rs` first. It reorders only the overlay, while hidden, and checks its position and topmost status before showing it. A change between checks can take a refresh to show up.

**Window annotations** now follow the same rule. They stay above the target and below the arrow without inheriting always-on-top from a neighbor. Related: #23063.

## Testing

Ran the native cursor driver, renderer and presenter on Windows 11. With a gray window over a white target I sent the same window cue on the base and this branch. The guest display showed the arrow over gray before and only gray after. A display cue showed the arrow again. Foreground and hit testing stayed with the app, including when the target was in a separate process.

Switched between ordinary and always-on-top targets, including an ordinary target directly below an always-on-top window. Checked annotation order, a same-title cover, an owned popup, movement, clipping, minimize/restore, missing and wrong owner, and target destruction. A Windows screen copy with `CAPTUREBLT` left out both overlays.

Two cursors from the same process originally kept fighting for the slot nearest the target. I counted 43 show/hide events in 320 ms with the first implementation, zero with the fix. Only adjacent registered cursor windows count as a group.

14 tests passed in a small Rust binary built from the cursor and presenter sources on the Windows desktop. With the old `show` restored, the display-to-window test found the cursor still always-on-top. Reverting only the grouping change failed the two-cursor test. Not run: full `bun check` or the JS addon.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
