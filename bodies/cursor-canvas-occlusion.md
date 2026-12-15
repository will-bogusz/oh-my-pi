## What

I fixed a bug on X11 where moving the agent cursor over a window made its annotations disappear.

| With the cursor over the target | Main | This PR |
| --- | --- | --- |
| Move, then show a canvas | `WindowUnavailable` | Canvas opens |
| Show a canvas, then move | Canvas closes on its own | Canvas stays up |

## Why

The agent cursor is itself an X11 window. The presenter treated it like another app covering the target. With `canvasBasis()` that also invalidated the scene, so even waiting for the cursor to fade and retrying didn't help.

Review `Session::current` in `presenter/x11.rs` first. An overlapping window gets a pass only if it's registered as a live cursor and the X server identifies its owner as this process. Window IDs can repeat across servers, so a registered number alone isn't enough. A failed ownership check still blocks presentation.

## Testing

Ran the native `DesktopSession` on a private Xvfb display with picom. On `f67a1955fc40` and this branch I captured a focused window, added a red fill, and called `moveMouse` at its center immediately before or after `presentCanvas` (10 s duration). Checked the mapped windows and the rendered pixels. Both orders above reproduced with a window basis and with `captureScoped`.

With the cursor disabled, over a second window or on a display canvas, both orders worked on both builds. A separate covering window titled `Pi agent cursor` still prevented opening and closed an existing canvas on both builds.

On composited X11 with XRes: `cargo nextest run -p omp-natives --run-ignored all -E 'test(only_a_live_cursor_is_exempt) | test(isolated_client_never_reads_popup) | test(desktop::cursor::tests)'` (9 passed).

Skipped full `bun check` for this native-only change. The cursor and presenter are both unreleased, so there's no separate changelog entry.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
