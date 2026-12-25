## What

I made `bash` report a service that dies during startup as an error, because the agent was getting a success back for something that wasn't running.

A named `bash` service that exits with an error before passing its `ready` check now comes back as a failed call. On `main` the same launch was marked successful.

| Service launched with a `ready` check | `main` | this PR |
|---|---|---|
| exits 7 before it is ready | success | error |
| becomes ready | success | same |
| still starting when the check times out | success, `not ready: timed out` | same |
| exits 0 before it is ready | success, `exited` | same |

## Why

The same command without a name already fails when it exits 7. As a service, the text said `failed` but the call had no error flag, so it showed as a success in the transcript.

The last two rows are left alone on purpose. A service that is still starting may yet come up, and a clean exit can be a launcher that did its job. A service that became ready and died later also isn't a failed launch.

## Testing

Launched each row against a private daemon on `main` and on this branch. Only the first changed, and its startup log is still in the result.

`bun test packages/coding-agent/test/tools/proc-service.test.ts`: the "failed before readiness" row fails with the fix reverted. The rows for a later failure and a clean exit hold on both.

Ran focused checks rather than the full workspace `bun check`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
