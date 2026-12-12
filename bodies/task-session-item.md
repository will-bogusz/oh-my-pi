## What

I would say that this PR is about matching saved child transcripts to individual items inside one task batch and that the live hook has that number but the transcript loses it.

A child's `session_init` now keeps `parentTaskIndex` next to `parentToolCallId`. Together they identify the same item as `before_subagent_spawn`'s `parentToolCallId` and `itemIndex`, including item zero.

## Why

The parent's `task` result maps agent IDs to positions once it's written. If the parent stops mid-call, or you're reading just the child file, the call ID gets you back to the batch but not the assignment. Two workers can have the same task, role and model. The index identifies the assignment, not a unique attempt.

The index is optional. A reader of an older file must distinguish missing from zero. This is transcript metadata only, not an admission or recovery API. Related: #21078.

## Testing

Ran `omp -p` from both checkouts with Haiku 5.5 and had it dispatch two scouts in one call with the same assignment. On main both child files had the same parent ID and no index. On this branch the two `session_init` entries shared their parent ID and had indices 0 and 1.

`bun test packages/coding-agent/test/task/persisted-revive.test.ts -t 'distinguishes saved siblings'` failed on main with the new test and passed here. The six focused task test files passed (205 tests). Scoped lint and format passed for the TypeScript changes. Direct formatting of `docs/session.md` also flags unrelated existing examples on main. Full `bun check` not run; changelog attribution follows PR numbering.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
