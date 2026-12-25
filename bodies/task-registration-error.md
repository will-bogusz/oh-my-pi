## What

I made `task` report an error when none of its agents could start, because it was telling the agent the call had worked.

When the background job limit refuses every agent in a `task` call, the call now comes back as an error. On `main` it was marked successful even though nothing had started. Run as a shell command, it now exits 1 with that text on stderr.

## Why

The text already said `Failed to start background task job…`, but the result had no error flag, so the transcript and anything checking the call's status saw a success. Calls refused before launch, such as for an unknown agent, already return through `createTaskModeError`. This path built the same result by hand and left the flag out, so it now uses that helper.

A batch where some agents did start, or where one ran inline, stays a success and still names the ones that failed.

## Testing

Filled a one-job limit and called `task` with one agent. `main` and this branch return the same text and start nothing; only this branch marks it as an error.

`bun test packages/coding-agent/test/task/task-blocking-split.test.ts`: the new case fails with the fix reverted, and the existing partly scheduled batch now also checks that it is not an error.

Ran focused checks rather than the full workspace `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
