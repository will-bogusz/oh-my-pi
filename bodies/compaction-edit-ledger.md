## What

Mined from session history, related to changed files appearing as read only or going missing. In our handoff a file read and then changed with `@@:open` went from `(Read)` to `(RW)`. A second file edited without a preceding read now appears as `(Write)`.

## Why

An edit can name every file inside the patch rather than in a path argument. Reading the request alone misses these files and parsing the patch would include rejected edits. The edit result supplies the display path instead. Compaction, branch summaries and local handoffs use it for applied changes, including partial batches.

Review the edit result in `toPerFileResult` and the consumer in `extractFileOpsFromMessage`. Moves track the source path. Old results without this metadata aren't backfilled.

## Testing

Read one file, edited it, then applied a two-file patch with one rejected edit and compacted the session. Main lost both writes. The saved handoff now lists just the two changed files. Also exercised a move, an empty-file deletion, an internal URL and a sandbox file recovered by tag.

`bun test packages/agent/test/{branch-summarization,compaction-file-ops}.test.ts packages/coding-agent/test/{agent-session-handoff,edit-internal-url-targets,edit-magic,edit-tool-details}.test.ts` (133 passed).

Ran focused checks rather than the full workspace `bun check`. Changelog attribution follows PR creation.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
