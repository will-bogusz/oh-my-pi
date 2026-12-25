## What

I made killing a background job get reported once, because the agent was told the job was cancelled, then that it was still running, then that it had finished.

A process left running with `&` becomes a background job, which the agent stops by writing to `proc://<id>/kill`. This is what it then reads:

On `main`, the reply and then a second message:

```
## Cancelled (1)

- Cancelled background job echo-serving-2.

## Still Running (1)

- `echo-serving-2` [bash] — ( echo serving on 8080; sleep 300 ) — up 1.2s; no deadline; last output 1.2s ago
```
```
Background job echo-serving-2 has completed.
Resume your work using the result below.
```

With this PR, one reply and nothing later:

```
## Cancelled (1)

- Cancelled background job echo-serving-2.
Label: ( echo serving on 8080; sleep 300 )
Error: cancelled
serving on 8080
Output: proc://echo-serving-2/streams/0
```

A killed subagent whose run ends during the kill had the same fault: "already completed", then a later completion message. It now reads as cancelled, once. The `write` result keeps its fields and status values.

Supersedes #24403

## Why

The kill replied as soon as the signal was sent, before it could know the outcome, and printed both.

**The kill of an `&` job now waits for its processes to end, for at most 2 s.** That takes milliseconds, or about 1 s when the process ignores SIGTERM and the shell's SIGKILL lands. On `main` the reply came within 4 ms, but the other kills there already wait: up to 5 s for a named service, and until its session has shut down for a subagent.

- **Outlives SIGKILL:** listed under `Still Running` alone, and its end is delivered when it comes, as on `main`.
- **Exited, but its output is still being saved after 2 s:** cancelled, with a pointer to the output.
- **Esc during the kill:** a job that ended meanwhile is delivered as usual, not lost.

**Not covered:** the reply for a command omp moved to the background itself now lists it once too, but still does not wait for its process to end. A job handed over by a worker-thread subagent has no exit check: if saving its output stalls past 2 s, it reads as running and its end arrives later.

**Review first:** `executeCancel` in `src/async/job-control.ts`, then the `op === "cancel"` part of `buildJobResult`. `stillRunning` moved there from `wait.ts` and replaces two copies of the same check.

## Testing

Ran the real tools on `main` and on this branch with an `&` job that exits on SIGTERM, one that ignores it, one killed twice in a row and twice at once, and one killed while a `wait` watched it. On `main` every unwatched kill led to a later completion message; here none did.

The three blocking findings from #24403 reproduce there and not here. The job that outlives SIGKILL is a stand-in.

`bun test test/bash-job-lifecycle.test.ts test/tools/proc-service.test.ts test/job-control-agent-kill.test.ts` in `packages/coding-agent` passes. With the source change reverted, five tests fail.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
