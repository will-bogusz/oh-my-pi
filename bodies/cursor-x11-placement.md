## What

I fixed the agent cursor drawing over whatever app you had in front when the agent was working in another window on X11.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/dda32635-eb3d-4628-8a8c-5a5ae77d0636">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/ec52b492-efee-4a5d-b98c-5fc1365f139a">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/faf18b7a-bdcd-47aa-8743-46936add842e">
  <source width="440" srcset="https://github.com/user-attachments/assets/530158bf-a0fa-45e7-b2f3-4da11a5edb47">
  <img width="610" alt="The agent cursor points into Build log. Before the fix it draws on the reminder in front. With the fix it stays behind the reminder." src="https://github.com/user-attachments/assets/faf18b7a-bdcd-47aa-8743-46936add842e" />
</picture>

Window actions put the cursor just above the target and its own canvas. Desktop and display actions still draw over the screen. A separate popup can cover its parent window's cursor, even in the same app.

## Why

Raising the cursor on every frame made a background click look like it landed in the foreground app. Putting it directly above the target alone also hid it behind its own canvas. The cursor now checks the window manager's frame and only steps over an adjacent canvas registered for that client on that X server.

The cursor thread rechecks placement even during a hold. A restack can still show a stale frame until the next check and compositor repaint. If the window moves away from the input point, or its reported PID is missing or differs from the X server's (e.g. in a sandbox), the cursor hides without interrupting input.

Related: #22964, #22965.

## Testing

On Xvfb + Picom, with and without Openbox, the foreground window showed the blue cursor before the fix and its own pixels afterwards. Uncovering the target revealed the cursor. I also checked moving, lowering, unmapping and remapping the target, two cursors sharing a window, XTest click-through and capture.

With the Linux addon, xterm showed the cursor and xmessage (no PID) received the move without one.

The live stacking test passed with `OMP_TEST_X11_DISPLAYS` set to two fresh Xvfb + Picom displays separated by a comma. Its stacking assertion failed in a probe that placed the cursor directly above the client instead of its canvas.

`cargo nextest run -p omp-natives --lib --run-ignored only only_a_live_cursor_is_exempt_from_canvas_occlusion`

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
