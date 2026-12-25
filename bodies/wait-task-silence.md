## What

I made `wait` stop saying a subagent has produced no output while it's working, because that reads like it's stuck.

When `wait` runs out of time, it no longer says a working subagent has produced no output.

What the waiting agent reads on `main`, for a subagent that made progress during the wait:

```
- `Review` [task] — Review — 1.0s · 2 req · stage: checking parser
no output since launch
```

With this PR the second line is gone. A shell job that really has printed nothing still gets it.

## Why

That line comes from reading a job's output streams. Subagent, extension and `judge_batch` jobs have none, so they always looked silent, even right under a progress line saying otherwise. Jobs without a stream are now skipped where the output is collected.

## Testing

Ran one `wait` over a subagent that moves to its next stage mid-wait and a shell that prints nothing. On `main` both are reported as silent; here only the shell is, and once it prints, its line shows up as before. A running `judge_batch` job lost the false line too.

`bun test packages/coding-agent/test/wait-output-source.test.ts`: the new case fails with the fix reverted.

Ran focused checks rather than the full workspace `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
