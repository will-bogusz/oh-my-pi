## What

In my sessions, agents kept calling `log()` in Eval to read a value and got `(no output)` back, so they had to run the cell again; now the result carries the cell's `log()` lines.

`log(message)` sits next to `print` in the Eval prelude, but its text went only to the user's status display. The result now lists the cell's `log()` lines under `log():`, after the printed text and before an exit-code notice. The user's status lines and the cell card's output are unchanged, and Python and JavaScript both route `log()` through the same status event.

The lines come from the cell's status log, which `main` already caps at 200 events. The block keeps the newest lines that fit the inline output budget the printed text left and says how many it left out; printed text that fills the budget leaves none, as on `main`. A cell that never calls `log()` returns the same text as on `main`.

Rejected: replacing `(no output)` with a note saying where the lines went. In a Haiku pilot the model still re-ran every such cell with `print`, at the same cell count as `main`.

## Why

In a month of my sessions, 70 of 235 Haiku Eval cells called `log()`. 28 came back as `(no output)`, and in the rest the logged text never reached the model. Other models call it rarely (12 of about 13,600 cells), but code a user pastes in, or a model copies from the prelude list, hits the same wall.

## Testing

Model A/B against `origin/main`: fresh headless `omp -p` runs, each in an empty directory with an agent directory holding only credentials and models, using omp's own browser against a local fixture. Seven tasks: sign in and search a store in the browser, two data tasks (JS and Python), two that run a snippet a teammate sent (JS and Python, each ending in `log(...)`), and one that asks for progress logging.

| Haiku 5.5, 4 runs per task per side | `main` | This PR |
|---|---|---|
| Cells that called `log()` and got `(no output)` | 8 | 0 |
| Cells to finish the two snippet tasks (8 runs) | 17 | 8 |
| Cells to finish the progress-logging task (4 runs) | 10 | 10 |
| Passed (28 runs) | 28 | 27 |

Every snippet pair took fewer cells here: seven by one, one by two. The miss is a Python data run that grouped endpoints by method too, with no `log()` call. The four tasks without `log()` calls took 61 cells on `main` and 49 here, 10 of the 12 in sign-in: run-to-run variation. Codex was at capacity for most of the GPT-6.1 Sol leg, so it has fewer valid runs: the snippet tasks took 2 cells with a `(no output)` in 6 of 6 runs on `main` and 1 cell in 8 of 8 here (4 full pairs), and the data tasks took 2 cells in all 7 runs on both sides.

Regression tests in `eval-display-text.test.ts`, through `EvalTool.execute`: the log lines reach the result with and without printed text and after a cancel, the count of lines past the status cap, the budget left after printed text, and a phase-only cell still answering `(no output)`. The first three fail with the source change reverted. Live, a real JS and Python cell of `log("hello")` returns `(no output)` on `main` and the line here.

`bun check` passes on Linux. Of the affected test files, three tests fail here and with the source change reverted alike (an `out://` reply, a compact-source preview, a wall-clock timeout).

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
