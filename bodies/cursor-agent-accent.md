## What

I like that each agent gets its own colour in the agent hub and task cards, but the computer cursor was the one thing breaking from my theme, so now it uses those same colours.

The computer agent cursor's heel and click ripples now take the acting agent's colour under the current theme instead of a fixed cyan. The arrow body and outline are unchanged.

| Who moves the cursor | Heel and ripples before | Now |
|---|---|---|
| Main agent | cyan | theme accent (dark `#febc38`) |
| A subagent | cyan | its agent hub and task card colour (dark: `#4697f4`, `#0dbc79`, `#e5e510`, …) |
| Any agent after a theme switch | cyan | the new theme's colour from its next computer call |
| `computer.agentCursor: false` (applies from the next desktop session) | no cursor | no cursor |
| A natives caller that sets no colour | cyan | cyan |

<!-- MEDIA: mac-accents.gif -->

## Why

With several agents on the desktop every cursor was the same cyan, while their names elsewhere in omp already carry per-agent theme colours (#18987). Reusing that palette tells the cursors apart without a setting or a second palette.

**Decisions.**
- The colour is set on every computer call that can move the cursor, not at desktop session creation: a session outlives theme switches (including the automatic dark/light one). Each agent's worker owns its own session and overlay, so colours never cross agents. Read-only calls and capability queries resolve no colour, so they hand out no agent hub slot.
- `DesktopSession.setAgentCursorColor(color?)` takes `#rgb` or `#rrggbb`; `null` returns to cyan; anything else throws `InvalidArg` and keeps the current colour. omp normalises the resolved colour with `Bun.color` and sends nothing it cannot parse, leaving the cursor's colour as it is instead of failing a computer call.

**Non-goals.** No setting, palette or theme change; the cursor's shape, motion and capture exclusion are as before.

**Maintenance.** The macOS helper's private stdin protocol gains one colour record (`op 3`); Windows and X11 redraw their cached bitmap when the colour changes.

## Testing

- Real omp computer calls (prelude to native session; no model) on a private composited X11 display on Linux: Main and three subagents each clicked once, and the heel pixel in an outside screenshot equals each agent's hub colour exactly. With the setting off nothing is drawn. After `setTheme("light")` the same Main worker's next call drew `#436868`. A natives session that sets nothing drew `#66ddd9`; `"teal"` threw `InvalidArg` and the cursor stayed cyan; `"#c678dd"`, then `null`, drew that colour, then cyan.
- macOS: `helper.m`'s `CursorView`, recoloured through its `op 3` handler and rendered offscreen, paints each heel in the exact hex (figure above).
- `cargo nextest run -p omp-natives --lib -E 'test(desktop::cursor::)'`: all pass, including the per-frame colour, malformed colours and the bitmap heel and ripple.
- `bun test packages/coding-agent/test/tools/computer.test.ts`: the new case drives the computer tool for Main and a subagent, then a read-only run, a capabilities query and a run with the setting off on the same worker, which leave the colour alone; it fails with the plumbing reverted.
- `bun check --no-script` in natives and coding-agent: clean apart from the `session-move-notice.ts` error `origin/main` also has.
- Not run: Windows, which shares the X11 bitmap renderer.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
