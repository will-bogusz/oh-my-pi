## What

I had my omp sessions mined for ways an edit can go wrong, and `edit` was accepting changes to lines the agent had never been shown, so I made it refuse those.

Reading three 28 KB files in one call shows the start of the first and the end of the last. On `main`, `edit` then accepts a change to any of the 437 lines in between that the agent never saw. Now it refuses those and still accepts the 403 shown.

| Call, default settings | Hidden lines `edit` accepted before | Now |
|---|---|---|
| `read a.ts;b.ts;c.ts` | 437 of 437 | 0 |
| `read a.ts:raw;b.ts:raw;c.ts:raw` | 422 of 422 | 0 |
| `read big.ts:1-500,600-1200` | 703 of 802 | 0 |
| `ast_grep` with long matches | 37 of 47 | 0 |

`grep` caps itself below the default limit, so it only had this with a lower `tools.artifactSpillThreshold` or with Spotlight on. It now follows the same rule.

## Why

The edit guard exists so an agent cannot rewrite a line it only guessed at. `read`, `grep` and `ast_grep` told the guard which lines they had built, and the tool wrapper shortened the result afterwards, moving the middle to a saved artifact.

The tools now say which line of their text each row is on, and the wrapper counts rows after the spill and Spotlight run. The spill reports exactly which lines it left whole, so rows are never identified by their text there. The same text can appear twice, such as a file at HEAD beside the working copy.

Until its rows are counted, a file has no line marked as seen, so an aborted read leaves nothing editable. A line read in full earlier stays editable.

**Limits:**

- Spotlight reports no line positions for `grep` and `ast_grep`, so those are matched by text. A repeated row, or one beside a row Spotlight rewrote to match another file's hidden row, can count as hidden and need one more read.
- `ast_grep` prints only the matched code. A line it shows in part still counts as seen, as on `main`.
- If a multi-line secret is redacted in a shortened result, none of its lines count and it takes a narrower read.
- What an extension `tool_result` handler cuts still counts as seen, as on `main`.

Review first: `creditOutputRows` and the end of `wrappedExecute` in `tools/output-meta.ts`, then `recordOutputRows` in `edit/store.ts`. The rest replaces each tool's own bookkeeping.

Related: #20054 adds the same credit for numbered `bash` output, #16455 numbers the lines a write hands back.

## Testing

- Ran the real `read`, `grep`, `ast_grep` and `edit` tools through the tool wrapper on `main` and on this branch. The table is that run.
- Read 81 of this repo's source files three at a time, numbered and raw, and compared by position with the saved full text. All 47,466 shown lines stayed editable and none of the 48,968 hidden ones did (12 files of the numbered run could not be aligned and are left out).
- With Spotlight on, a shortened `read` had 97 of 97 hidden lines accepted on `main`, and `grep` 46 of 106. Both are 0 now. Over 100 shortened greps of this repo, all 2,008 rows shown whole stayed editable.
- Seven of the nine new test cases fail on `main`. The other two, an aborted read and identical files read whole, keep what already worked: `bun test test/read-edit-seen-lines.test.ts test/spotlight/wire.test.ts` in `packages/coding-agent`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
