## What

On Linux, walking up from an element with `el.parent()` until there is no parent cut the `computer` tool off from every app for the rest of the session, so I made the desktop, the top of that chain, have no parent.

| After climbing `parent()` from a button to the top | `main` | this PR |
|---|---|---|
| Last `parent()` | throws `Broken pipe` | `null` |
| Every later `ax()`, `find()` and element action, in any window | throws `Broken pipe` | works |

> **AT-SPI context.** Linux apps expose their elements over a private D-Bus, the accessibility bus. omp keeps one connection to it per session and never reopens it.

## Why

- **Cause.** The desktop answers `Parent` with a null reference: a null path and an empty bus name. The `atspi` crate recognizes that in a method reply but not in a property, so `is_null()` was false and omp sent its next question to the empty name. The bus disconnects a client that does that.
- **Shape.** The three places that read a parent (`el.parent()`, finding an element's window, placing an element) now share `parent_of`, which returns no parent for a null reference. GTK 3 sends one with the app's own bus name, for an element outside the app's tree; `el.parent()` returned a made-up element there and now returns `null`.
- **Upkeep.** `atspi` fixed the decoding in [its PR 383](https://github.com/odilia-app/atspi/pull/383), not yet released: the newest `atspi-common` is the 0.14.0 omp uses. After that update `parent_of` can go.
- **On X11 it goes one step earlier.** Reaching the desktop is enough there, because reading its position looks up its parent too.
- **Not in this PR:** reopening a connection lost some other way.

## Testing

A script run through omp's own `computer` tool, with no model, climbs from a button until `parent()` is `null`; a second one then calls `find()`. Private X servers:

| Window | `main` | this PR |
|---|---|---|
| zenity (GTK 3), 3 runs | both throw `Broken pipe`, 3 of 3 | both work, 3 of 3 |
| Chrome 159 | both throw `Broken pipe` | both work |
| `parent()` of a GTK 3 widget outside its app's tree | an element with role `unknown` | `null` |

Calculator on Debian 12 (GTK 4.8) loses the connection on `main` and keeps it here, through the native calls under the tool.

On `main`, a message trace shows the desktop's null parent as the last reply before the bus reports omp gone.

Unchanged: 15 alternating reads each of Chrome, a GTK 3 and a GTK 4.14 window gave the same `ax()` text and `find()` rows on both builds.

`an_element_with_a_null_parent_has_none` covers both null references, and each case fails on `main`'s code. `cargo test -p omp-natives --lib desktop::linux::ax`: 53 passed. Not run: Wayland, where the same code runs.

`bun run check` stops at a clippy error already on `main`, `suboptimal_flops` in `crates/natives/src/pdf/markdown.rs`, which this PR does not touch. Its TypeScript and settings checks pass.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
