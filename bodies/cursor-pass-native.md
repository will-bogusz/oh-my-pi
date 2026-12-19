## What

Rework of omp cursors and styling re-imagine. No shadow actually feels better. I think the pixels do enough of it on its own.

The blue desktop cursor becomes a pixel arrow with a cream tip and an orange-to-pink fill. Pressing moves the color up toward the tip. It stays there through a drag, then recedes on release.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/2f96e379-6500-4aea-862b-942b9c4884a8">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/0ab4165a-fe65-471b-bbc7-a68398e899c8">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/190837f7-77ef-4f31-ad61-7a3e7a897d92">
  <source width="440" srcset="https://github.com/user-attachments/assets/39f8171b-83b5-4166-935e-9195d32450cb">
  <img width="780" alt="The current and proposed Mac cursors click Reset and drag the same slider." src="https://github.com/user-attachments/assets/190837f7-77ef-4f31-ad61-7a3e7a897d92" />
</picture>

## Why

If you look over halfway through a drag, the smaller arrow on main only tells you the button is down if you remember its usual size. The raised fill gives you a second cue, even with click rings off under Reduce Motion.

This replaces the cyan heel proposed in #23064. The pixel arrow is the default on macOS, Windows and X11. The outline replaces the Mac drop shadow. The Mac helper runs separately, so it and the Windows/X11 bitmap renderer draw the same five poses independently. Changes to the drawing have to stay in sync.

The Wayland overlay proposed in #23239 uses the same bitmap renderer. Related: #22964, #23298.

## Testing

An offscreen harness replayed one motion sequence through both versions of the macOS view on a drawn panel. The tip stayed in place and the color stayed up through the slider drag. The Mac and Windows/X11 arrow pixels matched at 100% through 200% in 25% steps. Ring edges round differently at fractional scales. Drawing two rings at 2× on the Mac took 56 µs per frame versus 47 µs on main (medians of nine batches).

All 11 motion and sprite tests passed locally, including a check that the tail reaches its scaled position at 125%. To repeat from the repo root:

```sh
(
  cd crates/natives/src/desktop/cursor || exit
  out=$(mktemp -d) || exit
  trap 'rm -f "$out/tests"; rmdir "$out"' EXIT
  printf 'mod motion; mod sprite;\n' | rustc --edition=2024 -A dead_code --test - -o "$out/tests" && "$out/tests"
)
```

Focused checks only, not the full `bun check`. No live desktop input was sent.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
