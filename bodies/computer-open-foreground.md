## What

Agents opening links into an app I had open kept pulling it in front of me, because it activates itself when it shows its window, and nothing `apps.open` returned told them it had.

On macOS, `computer.apps.open` without `activate` or `reveal` now reads which app the window server has in front when the open starts and again when it returns. When the opened app is in front then and was not before, the result carries the earlier front app as `inFrontOf` (`{ id, name, path, running, pid }`), and the run output gets one note, for example:

> Note: apps.open opened \`1Password\` without activate, but \`1Password\` was in front when the open returned, where \`Tern\` had been when it started.

| Open without `activate` or `reveal` | `main` | this PR |
|---|---|---|
| the opened app came in front of the user's | returned like any background open | `inFrontOf` is the user's app; the note names both |
| it stayed behind, or was in front already | returned like any background open | same |
| with `activate: true` or `reveal: true` | front not read | same |

The guide tells a script opening several items to stop at the first result with `inFrontOf` unless the user asked for that app in front.

## Why

A background open only asks Launch Services not to activate the app, as `open -g` does. An app can still activate itself in response: Electron's `BrowserWindow.show()` calls `activateIgnoringOtherApps` on macOS for a normal window (`shell/browser/native_window_mac.mm`). The guide said "an app may still activate itself", but an agent opening links in a loop had nothing to stop on.

The check adds no wait: it reads the front at the end of the window wait `apps.open` already does (up to 3 s), so an app that activates only after that is not seen. It reads `skylight::front_pid`, as the focus guard does, not `NSWorkspace.frontmostApplication`, which goes stale in a process without an AppKit run loop, and names the app in the same native call. The note lives in `prompts/tools/computer-open-in-front.md`, both names through `sanitizeText`.

Not in this PR: handing the front back when an opened app takes it, as the relay does for browser input (`macOSFrontApp().keepInFront`); that changes what `apps.open` does, so it is a separate decision.

Reading order: `noting_front` and `front_application` in `crates/natives/src/desktop/macos/applications.rs`, their callers, then `apps.open` in `packages/coding-agent/src/tools/computer/worker.ts`.

## Testing

- `a_background_open_notes_the_app_it_came_in_front_of` (Rust): noted when the opened app came forward; not when it stayed behind or was in front already; no front read with `activate`.
- `apps.open of an app that comes forward by itself` (`computer.test.ts`) drives `desktop.apps.open` through the worker: with `inFrontOf` in the native result the script gets it and the output one note naming both apps; without it, no note. It fails with the `worker.ts` change reverted.
- Model A/B with no desktop: fresh `omp -p` runs given the rendered guide and asked for the one cell that opens six item links and stops if the app comes in front of the user.

  | runs an arm: Haiku 8, GPT-6.1 Sol 4 | `main` | this PR |
  |---|---|---|
  | the cell stops on `inFrontOf` | Haiku 0, Sol 0 | Haiku 8, Sol 4 |
  | the cell stops on `computer.focusedWindow()`, stale in omp's process (separate fix) | Haiku 8, Sol 4 | Haiku 0, Sol 0 |

- Not run live: no macOS VM here, and the only Mac was in use. In a VM: a stand-in app calling `NSApp.activate` when it opens a URL, `computer.apps.open("standin://x")` from `main` and this branch, `lsappinfo front` before and after.

---

- [x] `bun check` passes (`check:ts`; Rust via `scripts/rust-check` clippy and rustfmt on macOS, Linux and Windows)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
