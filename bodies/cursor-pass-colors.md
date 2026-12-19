## What

Rework of omp cursors and styling re-imagine. For the agent colors, I like the idea of always having a warm pass.

The desktop and Chrome relay arrows now show who's acting. Main keeps the warm gradient. Each of the first six subagents gets a different gradient for the arrow and click ring. In `/settings`, Agent Cursor Style switches both tools from Raster, the light arrow, to Umbra, the dark one.

<img width="914" alt="Desktop and Chrome cursors at rest, held and clicking in both styles." src="https://github.com/user-attachments/assets/c65814b7-6ec1-4713-a113-da3cacd0a2a0" />

## Why

A tab can change hands. If one agent opens it and a second agent clicks in it, the second agent's colors should mark the click. Each tab worker sends its caller's colors before input. The relay remembers them on that connection and takes a copy for each input before Chrome answers. An older relay can ignore the colors without losing the click.

Two task cards can have almost the same color. Rather than copy them, omp matches six gradients to the theme's six card colors as a group, with no repeats. The seventh subagent reuses the first slot, like the cards. The face doesn't change with the terminal theme or the page.

## Testing

```sh
bun test packages/browser-relay/test/overlay-*.test.ts
bun test packages/coding-agent/test/tools/{cursor-appearance,computer,browser-relay-bridge}.test.ts
cargo nextest run --locked -p omp-natives --lib -E 'test(desktop::cursor::)'
```

In isolated Chrome, two agents and Main took turns on the same page. The arrow followed each sender and the fading rings kept the colors of the agent that pressed. The test setup registered its own extension in a disposable install registry. The Mac helper and Windows/X11 bitmap were exercised offscreen, not by sending desktop input. The click rings round differently at fractional scales.

The full `bun check` wasn't run. The coding-agent type check reports the same `SessionMoveDetails` error in `session-move-notice.ts` on main.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
