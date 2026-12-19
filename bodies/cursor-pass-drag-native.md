## What

Re-imagining and restyling of browser and computer use cursor behaviors and experience. What I like about Wake is that it sort of dissipates as it travels but it's very clear that a drag is in motion.

The wake is a short trail in the agent's colors. On macOS, Windows and X11 it breaks into loose pixels behind the arrow. Stop without letting go and the trail fades, but the rim stays lit.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/151acd31-3fcf-4aa6-a247-6f856deaf34c">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/43f38366-227b-47b9-b8a2-25494dc9151a">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/b1d81c87-e4e9-4531-8ff3-6a0fcaa873c7">
  <source width="440" srcset="https://github.com/user-attachments/assets/75e3c340-9a0c-4a9e-8e04-0fab076085ae">
  <img width="780" alt="The Mac cursor traces the last stretch of the drag. When it stops, only the held rim stays lit." src="https://github.com/user-attachments/assets/b1d81c87-e4e9-4531-8ff3-6a0fcaa873c7" />
</picture>

## Why

A pressed arrow alone can't tell you whether the agent is holding still or has just dragged something across the screen. A line all the way back to the start would cover the work. The trail follows at most the last 128 points of travel, and each mark lasts at most 700 ms. Reduced motion on Mac and Windows keeps just the rim.

The change is on by default when the agent cursor is visible. The arrow lands on the press point before it traces a gesture, even if it was still gliding there. Releasing one of two buttons keeps the rim lit. If the gesture expires, the cursor lets go too. None of this delays the drop to finish an animation.

Related: #22964.

## Testing

Replayed a long drag, pause, quick drop, reversal and reduced motion through the Mac view offscreen and the Windows/X11 bitmap renderer. Across 796 frame pairs at 1× and 2×, the tip matched and no premultiplied channel differed by more than one level. In a composited Xvfb display, the rim outlasted the trail during a hold, the overlay hid for capture and the system pointer didn't move.

```sh
cargo nextest run --locked -p omp-natives --lib -E 'test(desktop::cursor::) | test(desktop::gesture::)'
```

Windows was cross-compiled, not run. No live Mac input. Ran focused checks rather than the full `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
