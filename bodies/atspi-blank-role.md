## What

On Linux, `find({ role: "button" })` found nothing in Godot with its accessibility on, or in apps built with Slint, because every element came back with a blank role, so I now take the role from the number the app reports when it gives no name.

| Godot 4.8 project manager, 32 elements | `main` | this PR |
|---|---|---|
| Elements with a blank role | 32 | 0 |
| `find({ role: "button" })` | 0 | 20 |
| Find the "About Godot" button and press it | not found | opens the dialog |

Godot shares its elements only while a screen reader is on, or when started with `--accessibility always` on a desktop with accessibility enabled. Without that, omp can't read its window, before or after this change. Slint needs only accessibility enabled.

`ax()` before and after:

```diff
--  "About Godot" [ref=e2]
+- button "About Godot" [ref=e2]
```

## Why

- **Cause.** These apps use AccessKit for accessibility. It does not implement `GetRoleName`, and leaves `GetLocalizedRoleName` empty unless the app describes the element itself. omp took the empty string as the role. AccessKit does answer `GetRole`, a number that `atspi` can name.
- **Order kept.** A name still wins when there is one, so an element an app describes as "color picker" keeps that role.
- **Cost.** One more call for each element without a role name, or two if the app answers with an empty one.

egui uses AccessKit too, so it should have the same fault; it was not run.

## Testing

Scripts run through omp's own `computer` tool, with no model, on private X servers. Godot: the table above, the same in 3 of 3 runs on each build.

A Slint 1.19 window with 10 elements goes from 10 blank roles to 0. Its button, checkbox, slider and combo box are found by role, and pressing Save works. Its text field reads as `textarea`, because Slint reports it as multi-line.

Unchanged: 15 alternating reads each of Chrome, a GTK 3 and a GTK 4.14 window gave the same `ax()` text and `find()` rows on both builds.

`an_accesskit_element_is_found_by_its_role` covers a missing role name and a described one, and fails on `main`'s code. `cargo test -p omp-natives --lib desktop::linux::ax`: 53 passed.

`bun run check` stops at a clippy error already on `main`, `suboptimal_flops` in `crates/natives/src/pdf/markdown.rs`, which this PR does not touch. Its TypeScript and settings checks pass.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
