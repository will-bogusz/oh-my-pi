## What

We found background job exit codes and other details were disappearing after snapcompact, even with room left. This fix is intended to keep job results and matching service output under the same size limit as other tools to keep relevant context coverage.

Across 12 replayed sessions, the archive retained 132 of 142 passages needed to answer follow-up questions, up from 124. All eight recovered passages came from background jobs.

## Why

A build could report its exit code, then the next compaction would drop it even if the archive had room. OMP delivers these reports as developer notices, which SnapCompact skips. For a service that keeps running, a `notify` match may be the only output the agent gets.

Rather than copying every developer notice, SnapCompact treats just these reports as tool output when building the archive. Long reports keep the beginning and end, with the usual 2,000-character limit. Live delivery doesn't change.

## Testing

On `main`, compacting a session dropped a one-line lint result. The same test now finds the lint result, the service's port and both ends of a build log, including exit code 17. The long middle, an excluded result and an unrelated reminder stay out.

`bun test packages/coding-agent/test/agent-session-snapcompact-budget.test.ts -t 'archives delivered'`

512 tests passed across 15 files with the 19.8.2 native addon. TypeScript lint and formatting passed. The standalone formatter also flags `docs/compaction.md` on `main`. Full `bun check` not run. The replay measured whether the passages survived, not whether a model answered correctly.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
