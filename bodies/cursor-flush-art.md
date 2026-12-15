## What

I went with a little bit of cyan at the bottom of the arrow so you can tell it's the agent's cursor without coloring the whole thing blue.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (min-width: 1244px)" srcset="https://github.com/user-attachments/assets/6f85a5b0-29c3-4abc-b82e-4a92d4940c16">
  <source media="(prefers-reduced-motion: reduce)" width="440" srcset="https://github.com/user-attachments/assets/c1e81d30-35a1-44c5-9172-fc83c9a63600">
  <source media="(min-width: 1244px)" srcset="https://github.com/user-attachments/assets/cb47e7f3-e024-4a00-ba9d-961abc7f0783">
  <source width="440" srcset="https://github.com/user-attachments/assets/3f8951cf-1a59-4845-a69c-1305a8692087">
  <img width="780" alt="The blue agent cursor on main and the white arrow with a cyan heel in this PR click Reset and drag the same slider." src="https://github.com/user-attachments/assets/cb47e7f3-e024-4a00-ba9d-961abc7f0783" />
</picture>

The white arrow has a dark outline in place of the old white rim and macOS shadow. The cyan rises when the button goes down and stays up through a drag. The click ripple has a dark outline and doesn't spread as far.

## Why

On main the arrow shrinks on press, but once it's sitting still you have to remember how big it was to tell if the button is down. The extra color gives you another cue without adding anything next to the pointer.

The choice is whether to use this look for the existing agent cursor. The two drawings to keep in sync are `CursorView` on macOS and `sprite::render` on Windows and X11. This doesn't change the hotspot, motion timing or input routing.

Related: #22964 (drag position) and #22965 (X11 annotations).

## Testing

The loop shows both macOS views offscreen over a drawn test panel, enlarged about 2× at desktop width. They share one motion timeline: a click, then a step-by-step slider gesture.

I also rendered the macOS view and the Windows/X11 bitmap code at 1× through 2× in quarter steps. In both, the cyan reached the flat edge, grew on press and receded on release. With reduced motion, the press still showed without a ripple.

All three sprite tests passed on macOS and Linux. The new color check failed against main's blue arrow. To run just those tests from the repo root:

```sh
(
  cd crates/natives/src/desktop/cursor || exit
  out=$(mktemp -d) || exit
  trap 'rm -f "$out/tests"; rmdir "$out"' EXIT
  printf 'mod motion; mod sprite;\n' |
    rustc --edition=2024 --test - -o "$out/tests" &&
    "$out/tests" sprite::
)
```

I used focused checks instead of the full `bun check`. No live desktop input was sent.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
