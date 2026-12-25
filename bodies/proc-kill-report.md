## What

I made killing a background job get reported once, because the agent was told the job was cancelled, then that it was still running, then that it had finished.

Killing an `&` job or a subagent now tells the agent once what happened to it.

When a shell command leaves a process running with `&`, omp tracks it as a background job that the agent can stop by writing to `proc://<id>/kill`. On `main` the reply to that kill contradicts itself, and a second message later tells the agent to resume work on the job it just killed.

| Agent kills | `main` | This PR |
|---|---|---|
| a running `&` job | listed under `Cancelled (1)` and `Still Running (1)`, then a later "Background job … has completed. Resume your work" message | `Cancelled (1)` with its last output, no later message |
| an `&` job that ignores SIGTERM | the same | the same single report, about 1 s later, once SIGKILL has ended it |
| an `&` job that outlives SIGKILL | the same | `Cancelled (0)` and `Still Running (1)`; its end is still delivered when it comes |
| a subagent whose run ends while it is being killed | "already completed", then a later "has completed" message | `Cancelled (1)`, no later message |
| a job that had already finished | `Cancelled (1)`, "already completed" | `Cancelled (0)`, "already completed", with its result |

## Why

A kill of an `&` job returned as soon as the signal was sent, before the process had ended. The result was written too early to know the outcome, so it printed both, and the real end arrived as a normal completion.

The kill now waits for the job to end. That is a wait on the exit itself, not a delay: a few milliseconds for a process that honours SIGTERM. The shell already sends SIGKILL after one second, so the wait has a natural end; a 2 s ceiling covers a process that outlives both signals. Marking the job as reported without waiting was the alternative, but then a process that ignores SIGTERM would be called cancelled while it still holds its port.

Pressing Esc during that wait leaves the job's end to be delivered as usual. Named services and other agents' jobs are unchanged.

**Not covered:** a command that omp moved to the background itself. Its kill was already reported once, but as on `main` it says cancelled when the signal is sent, up to a second before SIGKILL ends a process that ignores SIGTERM. The native shell returns from that run before its processes are gone, so waiting for them needs a change there.

**Review first:** `executeCancel` in `src/async/job-control.ts`. It watches the jobs while the kill runs, the same way `wait` does, so a job that ends in that window is in the report and not also delivered. `stillRunning` moved there from `wait.ts` and replaces two copies of the same check. `read proc://` uses it too, so a killed job reads as running until its process is gone.

## Testing

I ran the real `bash`, `wait` and `write` tools on `main` and on this branch with an `&` job that exits on SIGTERM, one that ignores it, one already finished, one killed twice in a row and twice in parallel, and one killed while a `wait` watched it. Every kill of a running job that no `wait` was watching produced a later completion message on `main`, and none did on this branch. On this branch I also ran a SIGTERM cleanup handler, a kill while the same shell was busy, and Esc in the middle of a kill, which delivered the job's end once.

The subagent row uses a real agent session with a stand-in for its job. The row for a job that outlives SIGKILL is tested only with a stand-in job, since no ordinary process does that.

`bun test test/bash-job-lifecycle.test.ts test/tools/proc-service.test.ts` in `packages/coding-agent` passes; with the source change reverted, four of those tests fail.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
