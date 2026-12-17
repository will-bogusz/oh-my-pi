## What

I wanted the cursor to stay with the window the agent is actually working in so it doesn't look like it's clicking on my stuff in front of it.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/7710267d-9936-40ba-9e22-d1344209b312">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/3c882ce4-ae60-453a-bfe7-0d142385466e">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/6e5e3998-0334-4490-a0a6-db524597a01e">
  <source width="440" srcset="https://github.com/user-attachments/assets/b131f368-4169-4d40-9ae7-6b3ab10d5f9d">
  <img width="780" alt="Both Mac windows count the covered click. Before, the blue pointer appears on the cover. Here it passes behind." src="https://github.com/user-attachments/assets/6e5e3998-0334-4490-a0a6-db524597a01e" />
</picture>

Watch the counter on the left. Apply gets both clicks in each recording, even when you can't see the button.

## Why

On macOS even a click aimed at a specific window draws above every app. The cursor now gets the window and owner already resolved for input. It draws over that window and its annotation, clips at the edges and starts fresh when the target changes. Desktop and display actions still draw across the screen.

Window order isn't atomic. If another window slips directly under a parked cursor, the arrow can show briefly before the next check. In ten trials on this build it was visible for up to 25 ms. The helper rechecks every 16 ms while visible and hides the arrow if it can't confirm placement, without stopping input.

Related: #22964 (drag feedback), #22965 (X11 annotations).

## Testing

On a Mac, clicked through a cover, dragged a slider in both directions and clicked again with an annotation up. Both clicks reached the intended app, neither app activated and the annotation stayed open. Moving the window during a drag didn't move the release point twice. Two independent cursors on the same target stayed visible at separate positions and disappeared when the target closed.

The recordings allow the camera to see the cursor on both builds. I checked the tip at all four edges. With normal capture settings the target screenshots matched byte for byte.

I measured the helper with one parked arrow, alternating four half-second samples each with and without refreshes. It used 1.0–1.3% of one core with refreshes, under 0.1% without. That excludes WindowServer.

163 focused native tests passed on macOS. To run the cursor cases: `cargo nextest run -p omp-natives --lib -E 'test(desktop::cursor::)'`. I didn't run the full `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
