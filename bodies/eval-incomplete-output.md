## What

I made `sh()` say when it lost the end of a command's output, because a script couldn't tell a partial result from a complete one.

When the shell loses the end of a command's output, `sh()` in an eval cell now starts its result with the same notice `bash` shows:

```text
[output incomplete: the shell stopped delivering output before the command finished, later output was lost; exit code 0 is still the command's own]
```

## Why

omp stops forwarding a command's output if its own process does not accept a chunk for 30 seconds. The command still finishes and exits 0. `bash` has reported that since #18250, but `sh()` returns the streamed chunks rather than the executor's final text, and only the final text carried the notice. A script got part of the output, exit code 0 and nothing to tell it apart from a complete run.

The notice goes first, as in `bash`, so the loss is visible and a strict parser such as `json.loads` fails instead of accepting a short result.

## Testing

I ran a Python cell whose `sh()` prints ten rows, and held omp's main thread for 33 seconds partway through, with nothing mocked. On main the cell got 9 rows and no notice. On this branch it got the same 9 rows under the notice.

The existing incomplete-output test in `bash-executor.test.ts` now also checks that `sh()` returns what `bash` does, and fails without the fix:

```sh
bun test packages/coding-agent/test/bash-executor.test.ts -t "stopped early"
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
