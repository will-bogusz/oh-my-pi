## What

If a file's already dropped, I don't want to watch the cursor finish the drag half a second later. On an X11 slider, the arrow was still 324 px from the handle a quarter second after release on main, 0 px here.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/b99e5c0a-7e9e-4d90-9a42-50193e6f3baf">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/10bd5aa7-5760-4d1e-a8c8-c8e60825b94d">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/d566600e-6834-42d6-95d5-f0b1067ad923">
  <source width="440" srcset="https://github.com/user-attachments/assets/bb7821d1-13a3-4034-bd87-22094763dc89">
  <img width="780" alt="The slider has stopped. On main the blue pointer keeps travelling after release; on this branch it stops on the handle." src="https://github.com/user-attachments/assets/d566600e-6834-42d6-95d5-f0b1067ad923" />
</picture>

## Why

`drag()` gave the cursor a copy of the whole path before the backend even checked whether it could press. Each segment got a glide of its own, independent of when the OS got the move or whether it got one at all.

Keep the glide to the start. From there, the macOS, Windows and X11 input loops tell the existing overlay where they sent the press and each move. There's no second path to play out after a refusal or cancellation. A drag performed as an accessibility text selection shows its endpoint on success without simulating mouse input.

The arrow follows the points sent, not confirmation from the app. If they're far apart it jumps between them rather than holding up input to animate. Clicks, holds and the separate step-by-step gesture API are unchanged.

## Testing

- Xvfb + picom, recorded at the compositor. Both sliders received 13 moves and released at x=616. In the last frame at or before 250 ms after button-up, the leftmost blue pixel of the arrow was at x=292 on main and x=616 here. Playback at 1/6 speed.
- On macOS a background slider drag and a reversal reached the same values on both builds. On a refused drag neither sent a mouse-down. Main still showed the arrow at the far end; here it stayed at the start. The test app never activated.
- On an isolated 1024×600 X11 display, take a full screenshot, then `await desktop.drag([[132,184],[742,184],[742,481]])`. The arrow was still short of the endpoint 65 ms after the call on main. Here it was at the endpoint on all three runs, including a reverse drag. With the cursor off, both builds moved to the same endpoints without an overlay.
- `cargo nextest run -p omp-natives --lib -E 'test(desktop::cursor::) | test(desktop::gesture::) | (test(desktop::) & test(drag)) | test(ax_click_glides)'`: 35 passed on Linux. Windows cross-compiled; no live Windows run.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG (the cursor was added after v19.6.1 and hasn't shipped yet)
