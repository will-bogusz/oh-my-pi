## What

I made macOS screenshots faster in #15291 by listing only the windows on screen, but another project found that on macOS 26.7.3 that list can give the wrong size for a window hanging past a screen edge, so I made the capture helper check the size and go back to the full list when it doesn't match.

**Measured in trycua/cua, not reproduced in omp.** cua's public CI shows the wrong size on macOS 26.7.3. omp makes nearly the same query, with two differences: it keeps desktop windows in the list, and it sets `ignoreGlobalClipSingleWindow` and `scalesToFit` for the capture. If omp is affected, it gets an image of the wrong size, reported as the whole window, and coordinate clicks miss with no error.

| Window past a screen edge | main | this PR |
|---|---|---|
| macOS 26.1, run | whole window | the same image |
| On-screen list gives the wrong size, simulated | whole window shrunk into a smaller image, reported as full size | whole window, for one extra window list (about 54 ms with about 240 windows) |
| Both lists give the wrong size, simulated | the same wrong image | `CaptureFailed` |

## Why

omp reads a click's position off the screenshot, so the image has to match the window it is reported for. The helper takes the image size from ScreenCaptureKit (`SCContentFilter.contentRect`) and the reported bounds from the window's frame, and nothing compared the two.

cua had made the same change to its window list, and its tests on GitHub's macOS 26.7.3 runners started failing on that commit:

| cua commit, same runner image | native tests |
|---|---|
| [`cc34d0a35f`](https://github.com/trycua/cua/actions/runs/51841791945/job/160279056602), full list | pass |
| [`ea41115b71`](https://github.com/trycua/cua/actions/runs/51846180658/job/160293697069), on-screen list | fail: "capture is 700x737, but its WindowServer bounds are 700.00x892.00" |

That window hung 155 pt below the display. cua fixed it in [`d5bb961585`](https://github.com/trycua/cua/commit/d5bb961585a82a2fbbfd8831f283defa45ea838d).

**Why compare sizes rather than positions:** using the full list for every window past an edge would slow those captures on systems without the fault.

**Risk:** if the two sizes legitimately differ on some macOS version, a capture that works today would return `CaptureFailed`. A window resizing past an edge on 26.7.3 might also hit it, and that error is not retried automatically.

## Testing

**Not run: macOS 26.7.3, 14, 15 or 27.**

- **macOS 26.1:** the check only matters for a window that is not wholly inside one display. The one open here was a menu bar item reaching 2 pt past the right edge. `main` and this PR returned the same image for it in all 50 captures each, at about 100 ms each.
- **Simulated fault:** a library loaded into both helpers shortened the size of windows from the on-screen list. For a 1480×945 pt window on a 2x display, `main` shrank the whole window into 2960×1580 px and this PR returned 2960×1890 px.
- The helper compiles for arm64 and x86_64 with `-Wall -Wextra` and no warnings. No Rust changed.
- `bun check` is not ticked: its TypeScript half passes, and its Rust half stops on `main`'s own clippy error at `crates/natives/src/pdf/markdown.rs:219` (022f05f52c).

No unit test: the check needs Screen Recording permission and a real window, which the Rust tests don't have.

**Review first:** the size check in `CaptureNext` (`helper.m`). `index` lets a batch resume at the window that needed the full list; omp never puts a window in a batch today.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
