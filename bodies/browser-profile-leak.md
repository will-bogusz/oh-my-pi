## What

I made omp remove the temporary Chromium profile it created when the process ends before the browser is closed, because removal ran only on the close path, which some exits never reach.

Closing the terminal while `/login perplexity` had its browser sign-in window open left the folder every time: 3 of 3 runs before, 0 of 3 now.

| How it ends, with the browser still open | Folders left on `main` | Now |
|---|---|---|
| omp: terminal closed during browser sign-in | 3 of 3 | 0 of 3 |
| omp: SIGINT from outside during browser sign-in | 3 of 3 | 0 of 3 |
| SDK program: `process.exit()` with a tab open | 5 of 5 | 0 of 30 |
| SDK program: SIGINT with a tab open | 5 of 5 | 0 of 5 |
| Either: SIGKILL | all | all (see Not covered) |

Each folder is 2 to 4 MB after one page.

**Not affected:** tabs opened by the omp CLI itself. Those use the project's shared browser and its kept profile, and left no temporary profile folder in any ending tried, SIGKILL included.

## Why

omp makes its own profile folder in two places: the browser sign-in window, and the process-local headless browser that SDK programs and `bun test` get because they cannot start the omp daemon. Puppeteer kills Chromium when the process exits, but since #7058 omp owns the folder, and nothing removed it on exit.

- `createOwnedProfile` in `launch.ts` now makes the folder for both and registers an exit-only `postmortem` cleanup. It kills that browser if it still runs, then removes that one folder.
- `closeLaunchedBrowser` removes the folder itself instead of leaving a second call to each caller. 13 test files forgot that call and left 15 folders per run of the browser suite.

**Not covered:** SIGKILL and power loss, where no handler runs, and rarely an exit while Chrome is still launching: omp has no process to kill yet, so Chrome can write the folder back (once in about 120 such exits; `main` left it in 30 of 30). I left out a sweep at the next launch: it would delete folders by name in a shared temp folder to recover a few megabytes from an ending the CLI's own tabs never leave behind.

**Cost:** about 10 ms more at exit when a browser is still open. Launch time did not change measurably (median 111 ms before, 113 ms after, 50 launches each, p90 129 and 128). On Windows a locked folder can hold the exit for up to 2 seconds per folder before omp gives up and logs it.

Related: #17274 moves omp's temp folders under one directory and edits both `mkdtemp` lines this replaces.

## Testing

- `browser-launch.test.ts`: a process that exits with its browser open leaves no folder, and closing a browser removes its folder. Both fail with `src/` reverted.
- `browser-session.test.ts`: a process that exits during a browser sign-in leaves no folder. It fails with `browser-session.ts` reverted.
- All 116 browser, stealth and sign-in test files, each run alone with its own temp folder: leftovers 15 before, 0 now, with the same passes and failures as `main` apart from the new tests (three of these files already fail on `main` on that machine).
- Two processes launched together: when one exits, the other's folder stays and its browser still loads a page. A foreign `omp-chrome-profile-*` folder, a symlink with that prefix and a profile passed with `--user-data-dir` all stayed.
- Linux with Chrome 159 for every row; the SDK rows also on macOS with Chrome for Testing 159. Windows was not run.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
