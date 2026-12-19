## What

Re-imagining and restyling of browser and computer use cursor behaviors and experience. No shadow actually feels better. I think the pixels do enough of it on its own.

I wanted the same arrow on the desktop and in the Chrome relay. Here's the same sequence on both versions of the relay.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/28b9115b-495e-488d-8c5e-6699d13b07e3">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/f0ae453c-1ea1-49f3-9951-9a9da9f571ea">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/04aba11d-5bbc-41a2-b055-e5a717f24fee">
  <source width="440" srcset="https://github.com/user-attachments/assets/98a605ca-8da6-4d8d-b528-f0219b85c18e">
  <img width="780" alt="Chrome before and after: Tab, scrolling, a drag, a pause and the return drag in a second agent’s colors." src="https://github.com/user-attachments/assets/04aba11d-5bbc-41a2-b055-e5a717f24fee" />
</picture>

| | Before | This PR |
|---|---|---|
| Press | Blue desktop arrow or pink arrow in Chrome | Color rises toward the tip. A dotted ring marks the click. |
| Drag | Chrome can still say “Dragging” after the drop | A short trail fades when the pointer stops. The rim stays lit until release. |
| Keyboard and scroll in Chrome | Pink labels, including “Typing” for Tab | Three keycaps or paired scroll arrows beside the pointer |
| Agent handoff | Same cursor | Main stays orange to pink. Six gradients follow the agents sending input. |
| Covered Mac window | A click behind another app looks like a click on that app | The arrow and trail stay with the target window. |

<details><summary>macOS · click a button behind another window</summary>

I wanted the cursor to stay with the window the agent is actually working in so it doesn't look like it's clicking on my stuff in front of it.

This recording isolates placement with the original blue arrow. Watch the counter on the left. Apply receives both clicks on each side, even when the button is covered.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/7710267d-9936-40ba-9e22-d1344209b312">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/3c882ce4-ae60-453a-bfe7-0d142385466e">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/6e5e3998-0334-4490-a0a6-db524597a01e">
  <source width="440" srcset="https://github.com/user-attachments/assets/b131f368-4169-4d40-9ae7-6b3ab10d5f9d">
  <img width="780" alt="Both Mac windows count the covered click. Before, the blue pointer appears on the cover. Here it passes behind." src="https://github.com/user-attachments/assets/6e5e3998-0334-4490-a0a6-db524597a01e" />
</picture>

The placement commits come first. They clip the cursor to the target window and keep it above a local annotation. If another process owns an annotation, the cursor can hide rather than dismiss it. Desktop and display actions still draw over the screen.

Window order isn't atomic. A window moving under a parked arrow can briefly show it until the next check.

</details>

<details><summary>Desktop · drag, pause, release and reduced motion</summary>

The same macOS view drawn offscreen. The top row shows the short trail (Comet). The bottom row keeps just the held rim (Grip).

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/d7822116-a3cf-4254-88e0-4bca511da398">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/449cc77f-cd89-42ee-8005-75ed711a828a">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/5c8a9f0b-dbf8-45ca-aa82-1ceaaab8e857">
  <source width="440" srcset="https://github.com/user-attachments/assets/7d4f519e-0c2a-4de5-bcac-77b2bf179424">
  <img width="780" alt="The same drag in the macOS renderer, with normal and reduced motion. A lit rim shows the button is held after the trail fades." src="https://github.com/user-attachments/assets/5c8a9f0b-dbf8-45ca-aa82-1ceaaab8e857" />
</picture>

</details>

<details><summary>Close up · press, keys and wheel in Raster and Umbra</summary>

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/7eb9f1bd-c59b-433b-9fa6-ba99df4a5c2d">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/bd103b47-4670-48d2-8ba8-06d82e8df7a5">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/e537cea5-3638-41d8-92a9-6c94016e480a">
  <source width="440" srcset="https://github.com/user-attachments/assets/9d896a7e-ee8c-405a-8af4-3965d625354e">
  <img width="780" alt="Slow motion: a rising fill, dotted click ring, keycaps and scroll arrows on the two faces." src="https://github.com/user-attachments/assets/e537cea5-3638-41d8-92a9-6c94016e480a" />
</picture>

</details>

<details><summary>All seven gradients · light and dark arrows</summary>

<picture>
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/4bb1c150-a45b-46b5-9aec-9573211756a0">
  <source width="440" srcset="https://github.com/user-attachments/assets/5040ac94-90c4-4b3e-b50c-e5088eae435a">
  <img width="780" alt="Main and six subagent gradients, from rest to full press on Raster and Umbra." src="https://github.com/user-attachments/assets/4bb1c150-a45b-46b5-9aec-9573211756a0" />
</picture>

Click rings on white, black, selection blue and a busy page. Raster comes first in each pair.

<img width="840" alt="The seven click rings on white, black, selected text blue and a busy background, with Raster first in each pair." src="https://github.com/user-attachments/assets/a7cbf121-df44-478c-9f08-5083436f5e5c" />

</details>

<details><summary>Full recordings · three scrubbable videos</summary>

Chrome · the same inputs before and after (11 s)

https://github.com/user-attachments/assets/20462b9f-2704-4989-84be-eeb0a286f41b

macOS · drag, hold, quick drop and reduced motion (10 s)

https://github.com/user-attachments/assets/6c57a478-3fe4-4b4a-9b33-e3a4de249e94

Raster and Umbra · Main hands the slider to a subagent (10 s)

https://github.com/user-attachments/assets/ad885834-9f17-4e16-b817-0195a7937e00

</details>

## Why

The arrow can show a press and a drag without putting a label over the work. A line all the way back to the start would do the same thing on a long drag, so the trail covers at most the last 128 points of travel and fades within 700 ms. Reduced motion keeps the rim without the trail on Mac, Windows and Chrome.

I'd make Raster the default. Choose Umbra under Agent Cursor Style in `/settings` for a darker center with the same bright tip. Neither choice turns a hidden cursor on. The keycaps show activity, never what was typed or which field has focus.

On Mac a background click shouldn't look like a click on the app in front. The placement check covers the whole trail, not just the tip.

Related: #22964, #22967, #23298.

## Testing

The Mac placement run covered a click through another window, a slider drag and a click with a highlight up. Neither app took focus. In a separate two-process check the highlight survived the click until dismissal.

Drove two agents through one tab in isolated Chrome, switched back to Main, restarted the worker and repeated with the old relay. Checked the settings switch, capture hiding and all five press poses in both styles. The part I'd look at first is a change of agent during a drag: the next agent shouldn't inherit the trail.

```sh
bun test packages/browser-relay/test/overlay-*.test.ts packages/coding-agent/test/tools/{browser-relay-background-bootstrap,browser-relay-bridge,computer,cursor-appearance}.test.ts
cargo nextest run --locked -p omp-natives --lib -E 'test(desktop::cursor::) | test(desktop::gesture::)'
```

The Chrome comparison replayed 71 overlay inputs per side. Both pages received the same 113 trusted events. The slider went from 20% to 80% and back to 35% in both.

On X11 the trail disappeared during a hold, the rim stayed, and capture hid the overlay without moving the system pointer. Windows was cross-compiled, not run on a display.

Ran focused checks instead of the full `bun check`. The coding-agent type check has the same two errors on main, in `session-move-notice.ts` and `ask-dialog-links.test.ts`.

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
