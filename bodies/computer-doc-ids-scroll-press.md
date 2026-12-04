## What

We mined a month of my agents' computer-tool sessions and found a 102 s poll that could never match its window: it compared the string id with a number, and the guide never says window ids are strings, so this writes that in.

The `computer` guide, `docs/tools/computer.md` and `docs/computer-use.md` now say that a `windows()` record's `id` is a string (`"39452"`, not `39452`). It is one clause on the line that already describes those records.

| Haiku 5.5, 12 runs an arm | `main` | this PR |
|---|---|---|
| poll for window 41873 compares `w.id` with a number (never matches) | 11/12 | 0/12 |

## Why

`DesktopWindow.id` is a `String` on every backend (numeric text on macOS, X11 and Windows, a composite AT-SPI id on Wayland), and `computer.window()` accepts a number too, so an id an error listed as `39452 "Use your passkey"` reads like a number. In the mined session an agent polled `windows()` for `w.id === 39452` for 102 s, printing `undefined` each time, until the run was stopped; later cells compared `String(x.id)`.

Left out after measuring: a note on which way a positive `scroll` `dy` goes. In the same A/B every scroll cell both models wrote used a positive `dy` to move down, 20 of 20 on `main`, and `docs/computer-use.md` already states it.

## Testing

- Model A/B, without touching the desktop: each run is a fresh `omp -p --no-tools` (stock agent dir, no rules or skills) given the rendered `computer.md` of `main` or this branch and asked for the one eval cell that polls `computer.windows()` until the window an earlier error listed as `41873` is gone (an id in neither guide, so the guide's `"39452"` example cannot be copied). Scored from the code: a strict comparison of `w.id` with the number fails. Haiku 5.5 (low thinking) went from 11/12 such comparisons to 0/12. An earlier 10-run leg on GPT-6.1 Sol, asking about `39452`, found it already compared `String(w.id)` or `"39452"` on both arms.
- Live on macOS, on a TextEdit window opened for the check: `computer.windows({ app: "TextEdit" })` returned `id: "72447"` (`typeof` string); `w.id === 72447` matched 0 records, `w.id === "72447"` matched 1, and `computer.window(72447)` resolved the window.

---

- [ ] `bun check` passes (not run: the diff is markdown only)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
