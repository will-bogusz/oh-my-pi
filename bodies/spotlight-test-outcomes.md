## What

I use Spotlight to shorten tool output, and it was hiding compiler errors and test counts in long logs, so I made it keep them.

When Spotlight shortens a long test log, it now treats `tsc` errors and Bun's pass and fail counts as results to keep, not as ordinary output.

One command running `bun test`, `tsc --noEmit` and `bun test` twice more, 167 lines, two tests failing:

| Shown to the model | main | this PR |
|---|---|---|
| Lines | 37 | 48 |
| `bad.ts(1,7): error TS2322` | hidden | shown |
| Fail counts of the three runs | `0` | `0`, `2`, `0` |
| `Ran N tests` lines | 3 | 3 |

## Why

The test-log step keeps failures and summaries by pattern. It knew `Error` and `2 failed`, but `tsc` writes a lowercase `error TS2322:` and Bun writes `2 fail`. So the model saw that a run finished without seeing how many tests failed. The last lines of a log are always kept, so this shows up when one command runs several checks.

Both formats are now in the existing patterns (`FAIL_LINE` and `SUMMARY_LINE` in `test-runs.ts`). The Bun pattern must match the whole line, so ordinary text such as "1 skip ahead" is still folded. Nothing changes with Spotlight off.

**Cost:** the shortened log grows with the number of errors, about 750 to 9,000 characters for 100 of them. Past roughly 100 to 150 errors the general size cut still shortens the list, as on main.

## Testing

The table is output from real `bun test` and `tsc` runs put through the shaper on main and on this branch, without ranking scores. The new test in `shape.test.ts` fails without the fix:

```sh
bun test packages/coding-agent/test/spotlight/shape.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
