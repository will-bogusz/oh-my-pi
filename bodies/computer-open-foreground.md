## What

Agents opening links into an app I had open kept pulling it in front of me, because it activates itself when it shows its window, and nothing `apps.open` returned told them it had.

On macOS, `computer.apps.open` without `activate` or `reveal` now reads which app the window server has in front when the open starts and again when it returns. When the opened app is in front then and was not before, the result carries the earlier front app as `inFrontOf` (`{ id, name, path, running, pid }`), and the run output gets one note, here from the live check:

> Note: apps.open opened \`OmpStandin\` without activate, but \`OmpStandin\` was in front when the open returned, where \`Tern\` had been when it started.

| Open without `activate` or `reveal` | `main` | this PR |
|---|---|---|
| the opened app came in front of the user's | returned like any background open | `inFrontOf` is the user's app; the note names both |
| it stayed behind, or was in front already | returned like any background open | same |
| with `activate: true` or `reveal: true` | front not read | same |

The guide tells a script opening several items to stop at the first result with `inFrontOf` unless the user asked for that app in front.

## Why

A background open only asks Launch Services not to activate the app, as `open -g` does. An app can still activate itself: Electron's `BrowserWindow.show()` calls `activateIgnoringOtherApps` on macOS for a normal window. The guide said "an app may still activate itself", but an agent opening links in a loop had nothing to stop on.

The check adds no wait: it reads the front at the end of the window wait `apps.open` already does (up to 3 s), so an app activating only after that is not seen. It reads `skylight::front_pid`, as the focus guard does, not the stale `NSWorkspace.frontmostApplication`, and names the app in the same native call. The note lives in `prompts/tools/computer-open-in-front.md`, names through `sanitizeText`.

Not in this PR: handing the front back, as the relay does for browser input (`macOSFrontApp().keepInFront`); that changes what `apps.open` does.

Reading order: `noting_front` and `front_application` in `crates/natives/src/desktop/macos/applications.rs`, then `apps.open` in `worker.ts`.

## Testing

- Live on macOS: a stand-in app that, like an Electron window, activates itself before showing its window for an `ompstandin://` URL, opened by `desktop.apps.open("ompstandin://x")` through the computer worker on each arm's built addon, with `lsappinfo front` before and after.

  | 3 opens an arm, the previous stand-in gone 5 s before each | `main` | this PR |
  |---|---|---|
  | stand-in in front when the call returned (at 1.4 to 2.0 s) | 3 | 3 |
  | result has `inFrontOf` (Tern, the app in front before) and the note | 0 | 3 |
  | control, a stand-in that shows its window without activating (1 an arm) | no `inFrontOf` | no `inFrontOf` |

  With `activate: true` the stand-in came forward and no `inFrontOf` was set. A first run opening about 2 s after quitting the previous stand-in saw no stand-in window in 3 of 6 opens, so nothing came forward or was reported (the URL apparently reached the quitting instance); with the 5 s gap all 6 came forward within the call.
- `a_background_open_notes_the_app_it_came_in_front_of` (Rust) covers came forward, stayed behind, already in front, and `activate`.
- `apps.open of an app that comes forward by itself` (`computer.test.ts`) checks the note and returned app through the worker; it fails with the `worker.ts` change reverted.
- Model A/B with no desktop: fresh `omp -p` runs given the rendered guide and asked for the one cell that opens six item links and stops if the app comes in front of the user.

  | runs an arm: Haiku 8, GPT-6.1 Sol 4 | `main` | this PR |
  |---|---|---|
  | the cell stops on `inFrontOf` | Haiku 0, Sol 0 | Haiku 8, Sol 4 |
  | the cell stops on `computer.focusedWindow()`, stale in omp's process (#21919) | Haiku 8, Sol 4 | Haiku 0, Sol 0 |

---

- [x] `bun check` passes (`check:ts`; Rust via `scripts/rust-check` clippy and rustfmt on macOS, Linux and Windows)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
